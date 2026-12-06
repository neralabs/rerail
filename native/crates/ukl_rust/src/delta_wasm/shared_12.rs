//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `intern_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2edb711254d58f81(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v12: R<2>;
	let mut v56: bool;
	let mut v57: u32;
	let mut v69: u64;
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
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<2>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v145: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v240: u64;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v146: R<2>;
	let mut v253: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v262: u64;
	let mut v264: u32;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v293: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v661: u64;
	let mut v662: u32;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v346: R<4>;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v356: R<2>;
	let mut v373: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v378: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v385: u32;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v418: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v421: R<4>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v432: R<4>;
	let mut v433: R<2>;
	let mut v437: R<2>;
	let mut v439: R<4>;
	let mut v440: R<2>;
	let mut v444: R<2>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v395: u32;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v482: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v511: bool;
	let mut v497: R<2>;
	let mut v499: u32;
	let mut v500: R<4>;
	let mut v502: u32;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v410: u32;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v513: R<2>;
	let mut v601: u32;
	let mut v602: u32;
	let mut v603: u32;
	let mut v604: u32;
	let mut v605: R<2>;
	let mut v606: u32;
	let mut v576: R<2>;
	let mut v577: u32;
	let mut v578: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: u32;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v532: R<4>;
	let mut v533: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<4>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v553: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v579: bool;
	let mut v617: R<4>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v627: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v646: R<2>;
	let mut v588: R<2>;
	let mut v590: R<4>;
	let mut v591: R<2>;
	let mut v592: u32;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v654: R<2>;
	let mut v657: R<4>;
	let mut v658: R<2>;
	let mut v598: u32;
	v12 = k;
	v56 = false;
	v57 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64).wrapping_add(8704);
	v81 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a5, a3, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v108 = ceq_r(a30, splat(0u32 as u32));
			v109 = and_r(v12, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words2(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v149 = fla((cx.fp as u64).wrapping_add(20992), 176);
			v150 = fla((cx.fp as u64).wrapping_add(26624), 176);
			iff3c5d90e538f0dc(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v94, v97);
			v152 = fla((cx.fp as u64).wrapping_add(59392), 176);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(59392), &v12, 176);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26624), &v12, 176);
			v155 = (cx.fp as u64).wrapping_add(32256);
			v157 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v158 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v157);
			v159 = (cx.fp as u64).wrapping_add(46848);
			core::ptr::write_bytes((v159 as u64) as *mut u8, 0, 16);
			(((v159 as u64)) as *mut u64).write_unaligned(v158);
			v162 = (cx.fp as u64).wrapping_add(46856);
			v164 = (((v158.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v162 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (cx.fp as u64).wrapping_add(47616);
			core::ptr::copy((v159 as u64) as *const u8, (v166 as u64) as *mut u8, 16);
			v168 = (cx.fp as u64).wrapping_add(32768);
			core::ptr::copy((v166 as u64) as *const u8, (v168 as u64) as *mut u8, 16);
			core::ptr::copy((v168 as u64) as *const u8, (v155 as u64) as *mut u8, 16);
			v172 = (((v168.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v175 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v174);
			v177 = (((v94.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v178 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v177);
			v179 = fla((cx.fp as u64).wrapping_add(21016), 176);
			v180 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = lda_u32(add64(v180, splat64(332u64 as u64)), v12);
			v185 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v186 = fla((cx.fp as u64).wrapping_add(34304), 24);
			v187 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v188 = sub_r(v182, splat(1u32 as u32));
			v189 = fla((cx.fp as u64).wrapping_add(35072), 24);
			v190 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v12) as u64 * 176)) as *const u64).read_unaligned();
			i6d6f735215adb952(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v190, v188);
			v192 = fla((cx.fp as u64).wrapping_add(49152), 24);
			cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(49152), &v12, 24);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35072), &v12, 24);
			v195 = i72196d0451723a25(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v186);
			v196 = i25fe8454d7812719(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, splat64(v155 as u64), v186, v195);
			v198 = ceq_r(v196, splat(4294967295u32 as u32));
			v199 = bic_r(v12, v198);
			v200 = bsl_r(v199, splat(0u32 as u32), v182);
			v201 = add_r(v200, splat(2u32 as u32));
			v203 = add_r(v201, mul_r(splat(2u32 as u32), v185));
			v204 = fla((cx.fp as u64).wrapping_add(46592), 16);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v206 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v207 = fla((cx.fp as u64).wrapping_add(46600), 16);
			v208 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v212 = lda_u32(add64(v206, cat_w(add_r(v208, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v214 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v215 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v219 = lda_u32(add64(v214, cat_w(add_r(v215, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v221 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v222 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v226 = lda_u32(add64(v221, cat_w(add_r(v222, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v228 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v229 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v233 = lda_u32(add64(v228, cat_w(add_r(v229, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			v236 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v233, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v240 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v244 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v246, v247, v248, v249, v250, v251, v252) = (v12, 0u32, splat(if v56 { u32::MAX } else { 0 }), splat(if v56 { u32::MAX } else { 0 }), splat(v57 as u32), splat(v57 as u32), splat(v57 as u32));
			'l14: loop {
				'b19: {
					v253 = any(&v246);
					if v253 {
						v257 = clt_r(splat(v247 as u32), v203);
						v258 = and_r(v246, v257);
						v259 = any(&v258);
						if v259 {
							'b24: {
								v262 = i4c08ebd3951dfa34(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v149, v175, v200, v203, v247, v244, a30, a31, a27);
								v264 = (v262.wrapping_shr(32u64 as u32) as u32);
								v267 = clt_r(a30, splat(((v262 as u32)) as u32));
								v268 = and_r(v258, v267);
								v269 = bic_r(v258, v267);
								v271 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v273 = ld_u32(base_on(&v268, 0u64.wrapping_add((v244 as u64))), ix_on(v268, a30), 4);
								v274 = bsl_r(v269, splat(4294967295u32 as u32), v273);
								v275 = fla((cx.fp as u64).wrapping_add(38680), 32);
								{ let i = words2(iota(0)); stj_u8(v258, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38680)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v277 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v248);
								v278 = fla((cx.fp as u64).wrapping_add(38681), 32);
								{ let i = words2(iota(0)); stj_u8(v258, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38681)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v280 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v249);
								v281 = fla((cx.fp as u64).wrapping_add(38684), 32);
								{ let i = words2(iota(0)); stj_u32(v258, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38684)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v283 = bsl_r(v258, splat(4294967295u32 as u32), v250);
								v285 = cne_r(v274, splat(4294967295u32 as u32));
								v286 = and_r(v258, v285);
								v287 = any(&v286);
								if v287 {
									v290 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v291 = fla((cx.fp as u64).wrapping_add(39680), 32);
									id008e4ae3a109830(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v286, v149, v175, v178, v200, v274);
									v293 = fla((cx.fp as u64).wrapping_add(54272), 32);
									cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(54272), &v286, 32);
									cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(39680), &v286, 32);
									v297 = ld_u32(((cx.fp as u64).wrapping_add(39680).wrapping_add(8u64)) as *const u8, iota(0), 32);
									v299 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v301 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v303 = ld_u32(((cx.fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v304 = bsl_r(v286, v297, v251);
									v305 = bsl_r(v286, v299, v277);
									v306 = bsl_r(v286, v301, v280);
									v307 = bsl_r(v286, v303, v283);
									(v310, v311, v312, v313) = (v305, v306, v304, v307);
									break 'b24;
								} else {
									(v310, v311, v312, v313) = (v277, v280, v251, v283);
									break 'b24;
								}
							}
							'b27: {
								v314 = v310;
								v315 = and_r(v258, v314);
								v316 = bic_r(v258, v314);
								v317 = any(&v315);
								if v317 {
									v319 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v320 = i72196d0451723a25(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v315, v319);
									v323 = v320;
									break 'b27;
								} else {
									v323 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v324 = bsl_w(v316, splat64(0u64 as u64), v323);
								if v317 {
									v326 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v327 = i25fe8454d7812719(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v315, splat64(v155 as u64), v326, v324);
									v330 = v327;
									break 'b30;
								} else {
									v330 = splat(v57 as u32);
									break 'b30;
								}
							}
							v331 = bsl_r(v316, splat(4294967295u32 as u32), v330);
							v332 = and_r(v310, v311);
							v333 = ceq_r(v331, splat(4294967295u32 as u32));
							v334 = and_r(v332, v333);
							v335 = mul_r(splat(2u32 as u32), a30);
							v338 = add64(splat64(a28 as u64), mul64(cat_w(v335, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v339 = v334;
							v340 = bic_r(v258, v339);
							{ let i = words2(v335); stj_u32(v258, bsl_r(v340, splat(4294967295u32 as u32), v274), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v343 = add_r(v335, splat(1u32 as u32));
							v346 = add64(splat64(a28 as u64), mul64(cat_w(v343, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v347 = lo::<2, 4>(v324);
							{ let i = words2(v343); stj_u32(v258, v347, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v351, v352, v353) = (v258, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v354 = any(&v351);
									if v354 {
										v365 = and_r(v334, clt_r(splat(v352 as u32), a30));
										v368 = and_r(v365, ceq_r(v353, splat(4294967295u32 as u32)));
										v369 = and_r(v351, v368);
										v370 = any(&v369);
										if v370 {
											'b41: {
												v373 = 2u32.wrapping_mul(v352);
												v376 = a28.wrapping_add((((v373 as u64)).wrapping_mul(4u64)));
												v377 = (((v376 as u64)) as *const u32).read_unaligned();
												v378 = (v377 != 4294967295u32);
												if v378 {
													v385 = (((a28.wrapping_add((((v373.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v387 = bsl_r(v369, ceq_r(splat(v385 as u32), v347), splat(if v378 { u32::MAX } else { 0 }));
													v390 = v387;
													break 'b41;
												} else {
													v390 = splat(if v378 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v391 = v390;
												v392 = and_r(v369, v391);
												v393 = any(&v392);
												if v393 {
													v395 = (((v376 as u64)) as *const u32).read_unaligned();
													v396 = fla((cx.fp as u64).wrapping_add(41984), 32);
													id008e4ae3a109830(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v392, v149, v175, v178, v200, splat(v395 as u32));
													v398 = fla((cx.fp as u64).wrapping_add(54272), 32);
													cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(54272), &v392, 32);
													v400 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v401 = ib19b35af79938f85(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v392, v396, v400);
													v402 = bsl_r(v392, v401, v390);
													v405 = v402;
													break 'b47;
												} else {
													v405 = v390;
													break 'b47;
												}
											}
											v406 = v405;
											v407 = and_r(v369, v406);
											v408 = bsl_r(v407, splat(v352 as u32), v353);
											if v370 {
												v410 = v352.wrapping_add(1u32);
												(v351, v352, v353) = (v369, v410, v408);
												continue 'l31;
											} else {
												v356 = v408;
												break 'b36;
											}
										} else {
											v356 = v353;
											break 'b36;
										}
									} else {
										v356 = v353;
										break 'b36;
									}
								}
								'b42: {
									v358 = and_r(v334, ceq_r(v356, splat(4294967295u32 as u32)));
									v359 = v358;
									v360 = and_r(v258, v359);
									v361 = bic_r(v258, v359);
									v362 = any(&v360);
									if v362 {
										v413 = fla((cx.fp as u64).wrapping_add(38656), 32);
										v414 = if8aefaadbf3ba4db(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v360, v413);
										v417 = v414;
										break 'b42;
									} else {
										v417 = splat(v57 as u32);
										break 'b42;
									}
								}
								'b49: {
									v418 = bsl_r(v361, splat(0u32 as u32), v417);
									v419 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v420 = bsl_r(v361, splat(0u32 as u32), splat(1u32 as u32));
									v421 = fla((cx.fp as u64).wrapping_add(42496), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v420, a30, a31, a27);
									v423 = fla((cx.fp as u64).wrapping_add(49664), 8);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49664), &v258, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v258, 8);
									v426 = fla((cx.fp as u64).wrapping_add(42752), 8);
									v427 = fla((cx.fp as u64).wrapping_add(43008), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v418, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(43008), (cx.fp as u64).wrapping_add(49664), &v258, 8);
									cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(43008), &v258, 8);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v258, 16);
									v432 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v433 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v437 = lda_u32(add64(v432, cat_w(add_r(v433, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v258);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v258, 16);
									v439 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v440 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v444 = lda_u32(add64(v439, cat_w(add_r(v440, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v258);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v258, 16);
									v446 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v447 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v451 = lda_u32(add64(v446, cat_w(add_r(v447, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v258);
									v452 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v455 = and_r(v358, clt_r(add_r(v437, v452), v219));
									v456 = v455;
									v457 = and_r(v258, v456);
									v458 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v462 = and_r(v455, cle_r(add_r(add_r(v444, v458), v418), v226));
									v463 = v462;
									v464 = and_r(v258, v463);
									v465 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v469 = and_r(v462, clt_r(add_r(v451, v465), v236));
									v470 = and_r(v258, v469);
									v471 = any(&v470);
									if v471 {
										cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v470, 16);
										v474 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
										v475 = add_r(v474, splat(88u32 as u32));
										v478 = and_r(v475, splat(((!0u32)) as u32));
										v479 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
										v482 = lda_u32(add64(v479, cat_w(v475, R([vdupq_n_u32(0); 2]))), v470);
										v486 = add_r(add_r(v478, mul_r(v482, splat((1i64 as i32) as u32))), v444);
										v487 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v488 = add_r(v486, v487);
										v489 = fla((cx.fp as u64).wrapping_add(44800), 4);
										{ let i = words2(iota(0)); stj_u32(v470, v312, |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v508, v509, v510) = (v470, v252, v488);
										'l48: loop {
											'b58: {
												v511 = any(&v508);
												if v511 {
													v562 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v563 = fla((cx.fp as u64).wrapping_add(45056), 4);
													v564 = i499b887ce277fa2f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v508, v562, v489, v563);
													v565 = bsl_r(v508, v564, v509);
													v566 = cne_r(v564, splat(0u32 as u32));
													v569 = and_r(v566, cne_r(v565, splat(4294967295u32 as u32)));
													v570 = and_r(v508, v569);
													v571 = any(&v570);
													if v571 {
														(v576, v577, v578) = (v570, 0u32, v510);
														'l60: loop {
															v579 = any(&v576);
															if v579 {
																v582 = clt_r(splat(v577 as u32), v565);
																v583 = and_r(v576, v582);
																v584 = any(&v583);
																if v584 {
																	v588 = bsl_r(v583, add_r(v578, splat(1u32 as u32)), v578);
																	v590 = add64(splat64(v172 as u64), cat_w(v578, R([vdupq_n_u32(0); 2])));
																	v591 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(4 * r))));
																	v592 = 8u32.wrapping_mul(v577);
																	{ let i = words2(v578); stj_u8(v583, and_r(R(core::array::from_fn(|r| vshlq_u32(v591.0[r], vdupq_n_s32(-(((v592 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v584 {
																		v598 = v577.wrapping_add(1u32);
																		(v576, v577, v578) = (v583, v598, v588);
																		continue 'l60;
																	} else {
																		(v508, v509, v510) = (v570, v565, v588);
																		continue 'l48;
																	}
																} else {
																	(v508, v509, v510) = (v570, v565, v578);
																	continue 'l48;
																}
															} else {
																(v508, v509, v510) = (v570, v565, v578);
																continue 'l48;
															}
														}
													} else {
														v513 = v565;
														break 'b58;
													}
												} else {
													v513 = v509;
													break 'b58;
												}
											}
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v470, 16);
											v515 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v516 = add_r(v515, splat(64u32 as u32));
											v517 = (!7u32);
											v519 = and_r(v516, splat(v517 as u32));
											v520 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v523 = lda_u32(add64(v520, cat_w(v516, R([vdupq_n_u32(0); 2]))), v470);
											v526 = add_r(v519, mul_r(v523, splat((8i64 as i32) as u32)));
											v527 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v530 = add_r(v526, mul_r(splat(8u32 as u32), add_r(v437, v527)));
											v532 = add64(splat64(v172 as u64), cat_w(v530, R([vdupq_n_u32(0); 2])));
											v533 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words2(v530); stj_u64(v470, cat_w(add_r(add_r(v444, v533), v418), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v470, 16);
											v539 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v540 = add_r(v539, splat(72u32 as u32));
											v542 = and_r(v540, splat(v517 as u32));
											v543 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v546 = lda_u32(add64(v543, cat_w(v540, R([vdupq_n_u32(0); 2]))), v470);
											v549 = add_r(v542, mul_r(v546, splat((8i64 as i32) as u32)));
											v550 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v553 = add_r(v549, mul_r(splat(8u32 as u32), add_r(v437, v550)));
											{ let i = words2(v553); stj_u64(v470, v324, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v557 = add_r(v212, v437);
											v558 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v560 = bsl_r(v470, add_r(v557, v558), splat(4294967295u32 as u32));
											(v493, v494) = (v560, v513);
											break 'b49;
										}
									} else {
										(v493, v494) = (splat(4294967295u32 as u32), v252);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v258, v493, |j| ((0u64.wrapping_add((v240 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v497 = bic_r(v258, v469);
									v499 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, bsl_r(v497, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v500 = fla((cx.fp as u64).wrapping_add(44800), 4);
									v502 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, bsl_r(v497, splat(0u32 as u32), v418), a30, a31, a27);
									{ let i = words2(iota(0)); stj_u32(v258, splat(v502 as u32), |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v505 = and_r(v258, v108);
									v506 = any(&v505);
									if v506 {
										v601 = (words2(v212)[first(&v505) & 7] as u32);
										v602 = (words2(v437)[first(&v505) & 7] as u32);
										v603 = (words2(v451)[first(&v505) & 7] as u32);
										v604 = (words2(v444)[first(&v505) & 7] as u32);
										v605 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44800)) as *const u32).add(4 * r))));
										v606 = (((cx.fp as u64).wrapping_add(44800).wrapping_add(first(&v505) as u64 * 4)) as *const u32).read_unaligned();
										iccf1639fcf720177(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v505, v155, v601, v602, v499, v603, v604, v606);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v613 = and_r(v310, cne_r(v313, splat(4294967295u32 as u32)));
									v614 = and_r(v258, v613);
									v615 = any(&v614);
									if v615 {
										'b70: {
											v617 = fla((cx.fp as u64).wrapping_add(45056), 4);
											{ let i = words2(iota(0)); stj_u32(v614, v331, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v621 = and_r(ceq_r(v311, R([vdupq_n_u32(0); 2])), v333);
											v622 = and_r(v614, v621);
											v623 = bic_r(v614, v621);
											v624 = any(&v622);
											if v624 {
												v630 = fla((cx.fp as u64).wrapping_add(38656), 32);
												v631 = i25fe8454d7812719(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v622, splat64(v155 as u64), v630, v324);
												v632 = cne_r(v631, splat(4294967295u32 as u32));
												v633 = v632;
												v634 = and_r(v622, v633);
												v635 = add_r(v212, v437);
												v636 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v640 = and_r(v632, clt_r(v631, add_r(v635, v636)));
												v641 = bic_r(v622, v640);
												{ let i = words2(iota(0)); stj_u32(v622, bsl_r(v641, splat(0u32 as u32), v631), |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v646 = v631;
												break 'b70;
											} else {
												v646 = v494;
												break 'b70;
											}
										}
										v647 = and_r(v623, v359);
										v648 = bic_r(v623, v359);
										{ let i = words2(iota(0)); stj_u32(v647, v493, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v650 = and_r(v648, v339);
										v654 = ld_u32(base_on(&v650, 0u64.wrapping_add((v240 as u64))), ix_on(v650, v356), 4);
										{ let i = words2(iota(0)); stj_u32(v650, v654, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v657 = add64(splat64(v175 as u64), cat_w(v313, R([vdupq_n_u32(0); 2])));
										v658 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(4 * r))));
										{ let i = words2(v313); stj_u32(v614, v658, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v627 = v646;
										break 'b67;
									} else {
										v627 = v494;
										break 'b67;
									}
								}
								(v246, v247, v248, v249, v250, v251, v252) = (v258, v264, v310, v311, v313, v312, v627);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v110 {
					v661 = v105.wrapping_add(380u64);
					v662 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v109) as u64 * 176)) as *const u32).read_unaligned();
					(((v661 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v662)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `one_level`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ef2aa9614ae2301(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v68: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v63: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v103: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v96: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v206: bool;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v208: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v259: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v256: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v18 = add64(a0, splat64(184u64 as u64));
	v19 = lda_u64(v18, v3);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v3);
	v22 = sub_r(v21, splat(1u32 as u32));
	v23 = lda_u64(a1, v3);
	v24 = add64(a1, splat64(36u64 as u64));
	v25 = lda_u32(v24, v3);
	v30 = lda_u32(add64(v23, cat_w(add_r(v25, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(a2, splat(1u32 as u32));
	v32 = lda_u64(v18, v3);
	v33 = i25394bc484386bd4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v32, v22);
	(v35, v36) = (v3, a2);
	'l1: loop {
		'b6: {
			v37 = any(&v35);
			if v37 {
				'b7: {
					v39 = cgt_r(v36, splat(0u32 as u32));
					v40 = v39;
					v41 = and_r(v35, v40);
					v42 = any(&v41);
					if v42 {
						v45 = lda_u64(a1, v41);
						v46 = lda_u32(v24, v41);
						v52 = lda_u32(add64(v45, cat_w(add_r(v46, mul_r(splat(4u32 as u32), sub_r(v36, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v41);
						v53 = ib6bb452468a2709f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v41, a0, v33, v22, v52, v30);
						v54 = bsl_r(v41, v53, v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				v58 = v57;
				v59 = and_r(v35, v58);
				v60 = any(&v59);
				if v60 {
					v63 = bsl_r(v59, sub_r(v36, splat(1u32 as u32)), v36);
					(v35, v36) = (v59, v63);
					continue 'l1;
				} else {
					(v66, v67) = (v3, v31);
					break 'b6;
				}
			} else {
				(v66, v67) = (v3, v31);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v68 = any(&v66);
				if v68 {
					'b15: {
						v70 = lda_u64(a1, v66);
						v72 = lda_u32(add64(v70, splat64(0u64 as u64)), v66);
						v73 = clt_r(v67, v72);
						v74 = v73;
						v75 = and_r(v66, v74);
						v76 = any(&v75);
						if v76 {
							v79 = lda_u64(a1, v75);
							v80 = lda_u32(v24, v75);
							v85 = lda_u32(add64(v79, cat_w(add_r(v80, mul_r(splat(4u32 as u32), v67)), R([vdupq_n_u32(0); 2]))), v75);
							v86 = ib6bb452468a2709f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v75, a0, v33, v22, v85, v30);
							v87 = bsl_r(v75, v86, v73);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v73;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v66, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v67, splat(1u32 as u32)), v67);
						(v66, v67) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v36, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v36, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v67);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v119 = lda_u64(a1, v118);
							v121 = lda_u32(add64(a1, splat64(40u64 as u64)), v118);
							v126 = lda_u32(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v100)), R([vdupq_n_u32(0); 2]))), v118);
							v129 = and_r(v116, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v112, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v101);
							v132 = orr_r(v102, v130);
							v133 = bic_r(v112, v132);
							v134 = any(&v133);
							if v134 {
								v137 = add_r(v100, splat(1u32 as u32));
								(v99, v100, v101, v102) = (v133, v137, v131, v132);
								continue 'l14;
							} else {
								(v105, v106) = (v132, v131);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b29: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						'b30: {
							v140 = fla((cx.fp as u64).wrapping_add(10496), 368);
							v141 = add64(a0, splat64(208u64 as u64));
							v142 = lda_u32(v141, v107);
							v144 = lda_u64(add64(a0, splat64(176u64 as u64)), v107);
							v145 = fla((cx.fp as u64).wrapping_add(42752), 368);
							v146 = fla((cx.fp as u64).wrapping_add(54528), 368);
							v147 = (l64(a0)[first(&v107) & 7] as u64);
							v149 = eq64(a0, splat64(v147 as u64));
							v150 = bic_r(v107, v149);
							v151 = any(&v150);
							if v151 {
								i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v107, a0, v142);
								v157 = fla((cx.fp as u64).wrapping_add(96256), 368);
								cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v107, 368);
								break 'b30;
							} else {
								i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v107, v147, v142);
								v161 = fla((cx.fp as u64).wrapping_add(96256), 368);
								cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v107, 368);
								break 'b30;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(54528), &v107, 368);
						v165 = fla((cx.fp as u64).wrapping_add(43056), 368);
						{ let i = words2(iota(0)); stj_u32(v107, v22, |j| (((cx.fp as u64).wrapping_add(43056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v167 = fla((cx.fp as u64).wrapping_add(42928), 368);
						{ let i = words2(iota(0)); stj_u64(v107, v144, |j| (((cx.fp as u64).wrapping_add(42928)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v169 = fla((cx.fp as u64).wrapping_add(43048), 368);
						{ let i = words2(iota(0)); stj_u32(v107, v30, |j| (((cx.fp as u64).wrapping_add(43048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v171 = fla((cx.fp as u64).wrapping_add(43032), 368);
						{ let i = words2(iota(0)); stj_u64(v107, v33, |j| (((cx.fp as u64).wrapping_add(43032)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v173 = fla((cx.fp as u64).wrapping_add(43040), 368);
						{ let i = words2(iota(0)); stj_u64(v107, v33, |j| (((cx.fp as u64).wrapping_add(43040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v175 = fla((cx.fp as u64).wrapping_add(66560), 368);
						cpyb((cx.fp as u64).wrapping_add(66560), (cx.fp as u64).wrapping_add(42752), &v107, 368);
						v177 = fla((cx.fp as u64).wrapping_add(22272), 368);
						cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(66560), &v107, 368);
						cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(22272), &v107, 368);
						v180 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v107, v140);
						(v182, v183, v184, v185) = (v107, v180, v105, v106);
						'l31: loop {
							'b36: {
								v186 = any(&v182);
								if v186 {
									v194 = cne_r(v183, splat(4294967295u32 as u32));
									v195 = and_r(v182, v194);
									v196 = any(&v195);
									if v196 {
										v199 = lda_u32(v141, v195);
										v200 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v195, a0, v199, v183, v22);
										(v203, v204, v205) = (v195, v36, splat(if false { u32::MAX } else { 0 }));
										'l37: loop {
											'b42: {
												v206 = any(&v203);
												if v206 {
													v218 = clt_r(v204, v67);
													v221 = and_r(v218, ceq_r(v205, R([vdupq_n_u32(0); 2])));
													v222 = and_r(v203, v221);
													v223 = any(&v222);
													if v223 {
														'b47: {
															v226 = lda_u64(a1, v222);
															v228 = lda_u32(add64(a1, splat64(40u64 as u64)), v222);
															v229 = mul_r(splat(4u32 as u32), v204);
															v233 = lda_u32(add64(v226, cat_w(add_r(v228, v229), R([vdupq_n_u32(0); 2]))), v222);
															v234 = cne_r(v233, splat(1u32 as u32));
															v235 = v234;
															v236 = and_r(v222, v235);
															v237 = any(&v236);
															if v237 {
																v240 = lda_u64(a1, v236);
																v241 = lda_u32(v24, v236);
																v245 = lda_u32(add64(v240, cat_w(add_r(v241, v229), R([vdupq_n_u32(0); 2]))), v236);
																v246 = if17cb062fad3ab0a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v236, a0, v245, v22);
																v248 = bsl_r(v236, eq64(v246, v200), v234);
																v251 = v248;
																break 'b47;
															} else {
																v251 = v234;
																break 'b47;
															}
														}
														v252 = bsl_r(v222, v251, v205);
														v253 = bic_r(v222, v184);
														v254 = any(&v253);
														if v254 {
															v256 = add_r(v204, splat(1u32 as u32));
															(v203, v204, v205) = (v253, v256, v252);
															continue 'l37;
														} else {
															v208 = v252;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												} else {
													v208 = v205;
													break 'b42;
												}
											}
											v209 = bic_r(v195, v184);
											v211 = ceq_r(v208, R([vdupq_n_u32(0); 2]));
											v212 = and_r(v209, v211);
											v213 = bsl_r(v212, splat(if false { u32::MAX } else { 0 }), v185);
											v214 = orr_r(v184, v212);
											v215 = bic_r(v195, v214);
											v216 = any(&v215);
											if v216 {
												v259 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v215, v140);
												(v182, v183, v184, v185) = (v215, v259, v214, v213);
												continue 'l31;
											} else {
												(v188, v189) = (v214, v213);
												break 'b36;
											}
										}
									} else {
										(v188, v189) = (v184, v185);
										break 'b36;
									}
								} else {
									(v188, v189) = (v184, v185);
									break 'b36;
								}
							}
							v190 = bic_r(v107, v188);
							v191 = bsl_r(v190, splat(if true { u32::MAX } else { 0 }), v189);
							v154 = v191;
							break 'b29;
						}
					} else {
						v154 = v106;
						break 'b29;
					}
				}
				return v154;
			}
		}
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f18a76b96e5e779(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i98737cefbaf254cf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7243aa0dd10c9b78(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `phase_encwords`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f260721ef8c01d6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14592), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15616), 32);
			v83 = (l64(v21)[first(&v2) & 7] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				i56e3d84f1c6f726d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i6a0f5c0f82cd93f0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16640), 32);
					v128 = (l64(v21)[first(&v124) & 7] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						i3bbb605e3a3a805a(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						ia1fb18ac5e87c7ca(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 2]))), v2);
		v149 = lo::<2, 4>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v155 = i84a72b9a0876bc3f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f2dde74903810e1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i0d44c202ff2ec7f0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = id4596546f123f588(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 2u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(536870912u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f2e97a126e09f4d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `wv_adder`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f4dd418370a44fe(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v55: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, 0u32, splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(splat(v25 as u32), v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ff92641cc42540f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `probe_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3009caa4533308c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<4>;
	'b4: {
		v3 = k;
		v17 = 0u64;
		v18 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
			'l3: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = fla((cx.fp as u64).wrapping_add(6912), 80);
							v48 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v49 = (l64(a0)[first(&v43) & 7] as u64);
							v51 = eq64(a0, splat64(v49 as u64));
							v52 = bic_r(v43, v51);
							v53 = any(&v52);
							if v53 {
								i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v43, a0, v32);
								v57 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							} else {
								i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v43, v49, v32);
								v61 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							}
						}
						'b14: {
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v43, 80);
							v66 = ld_u64(((cx.fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
							v68 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v70 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v72 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v74 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
							v75 = bsl_w(v43, v66, v33);
							v76 = bsl_r(v43, v68, v34);
							v77 = bsl_r(v43, v70, v35);
							v78 = bsl_r(v43, v72, v36);
							v79 = bsl_r(v43, v74, v37);
							v81 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
							v82 = v79;
							v83 = and_r(v43, v82);
							v84 = bic_r(v43, v82);
							v85 = cgt_r(a3, splat(0u32 as u32));
							v86 = v85;
							v87 = and_r(v83, v86);
							v92 = lda_u64(add64(v75, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v87);
							v95 = and_r(and_r(v85, ne64(v92, splat64(0u64 as u64))), splat(1));
							v96 = any(&v84);
							if v96 {
								v98 = i409e18fdd79b925a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v84, v47, a2, a3);
								v100 = bsl_r(v84, and_r(v98, splat(1)), v95);
								v103 = v100;
								break 'b14;
							} else {
								v103 = v95;
								break 'b14;
							}
						}
						v105 = cne_r(v103, R([vdupq_n_u32(0); 2]));
						v106 = bic_r(v43, v105);
						v111 = bsl_w(v43, add64(v38, bsl_w(v106, cat_w(sub_r(v77, v76), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v38);
						(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v78, v75, v76, v77, v78, v79, v111);
						continue 'l3;
					} else {
						v29 = v38;
						break 'b4;
					}
				} else {
					v29 = v38;
					break 'b4;
				}
			}
		} else {
			v27 = i08235f04b1fcdab6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `own_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i306586942c560146(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v24: R<4>;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: u32;
	let mut v44: R<4>;
	v3 = k;
	v13 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = fla((cx.fp as u64).wrapping_add(7168), 248);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(7176), 248);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(7184), 248);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v3, splat(((v26 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(7188), 248);
	v30 = fla((cx.fp as u64).wrapping_add(15104), 64);
	ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, splat(v13 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
	v35 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words2(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(7192), 248);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if ((v39 != 0u32)) { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), [(a0 as u64); 8], &v3, 216);
	v44 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3066c8d1c17e1c2f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `rel_create`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i309dc7e81f24dae9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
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
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				{ let i = words2(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words2(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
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
				{ let i = words2(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words2(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i8e1b34ae76dd5331(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			iea5a21932b0b1a78(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i12fd8080b015acc9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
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

/// `chains_names_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i30c6d054b2b5a638(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31538c793a1336ef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v34: u32;
	let mut v31: u32;
	let mut v32: u32;
	'b5: {
		v1 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			'b6: {
				v19 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
				v21 = (v19.wrapping_shr(32u64 as u32) as u32);
				v23 = i34dfa6362e029765(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, v21, ((v19 as u32)), 0u32, 1u32, a3);
				if ((v23 < 1u32)) {
					v31 = 1u32;
					break 'b6;
				} else {
					v31 = v23;
					break 'b6;
				}
			}
			v32 = i121fdb7be61f6581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v31);
			v34 = v32;
			break 'b5;
		} else {
			v26 = i2e02b9bbbc8d9ff5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v27 = i121fdb7be61f6581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v26);
			v34 = v27;
			break 'b5;
		}
	}
	return v34;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i315987a89fa50570(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = if2d1f7700a1a9fc2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i6b3dd00495345690(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i50ff2b5b950ca891(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words2(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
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
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v55 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v56 = i88d8731d7af0c849(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `rx_feed`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3171a6c4310bdb0a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) {
	let mut v10: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v173: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v201: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v220: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v244: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v268: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v303: bool;
	'b3: {
		v10 = k;
		v33 = add64(a0, splat64(40u64 as u64));
		v34 = lda_u32(v33, v10);
		v36 = ceq_r(v34, splat(0u32 as u32));
		v37 = and_r(v10, v36);
		v38 = bic_r(v10, v36);
		v39 = any(&v37);
		if v39 {
			i07d95fe58695c361(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v37, a0, a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v44 = any(&v38);
	if v44 {
		'b8: {
			v47 = ceq_r(v34, splat(1u32 as u32));
			v48 = and_r(v38, v47);
			v49 = bic_r(v38, v47);
			v50 = any(&v48);
			if v50 {
				v53 = add64(a0, splat64(56u64 as u64));
				v54 = cge_r(a1, splat(48u32 as u32));
				v57 = and_r(and_r(v54, cle_r(a1, splat(57u32 as u32))), splat(1));
				v58 = lda_u32(v53, v48);
				sta_u32(v53, v48, orr_r(v58, v57));
				sta_u32(v33, v48, splat(0u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v64 = any(&v49);
		if v64 {
			'b13: {
				v66 = ceq_r(v34, splat(2u32 as u32));
				v69 = and_r(v66, ceq_r(a1, splat(63u32 as u32)));
				v70 = and_r(v49, v69);
				v71 = bic_r(v49, v69);
				v72 = any(&v70);
				if v72 {
					sta_u32(v33, v70, splat(3u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v78 = any(&v71);
			if v78 {
				'b18: {
					v80 = ceq_r(v34, splat(3u32 as u32));
					v83 = and_r(v80, ceq_r(a1, splat(80u32 as u32)));
					v84 = and_r(v71, v83);
					v85 = bic_r(v71, v83);
					v86 = any(&v84);
					if v86 {
						sta_u32(v33, v84, splat(4u32 as u32));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v92 = any(&v85);
				if v92 {
					'b23: {
						v94 = ceq_r(v34, splat(4u32 as u32));
						v95 = orr_r(v80, v94);
						v98 = and_r(v95, ceq_r(a1, splat(60u32 as u32)));
						v99 = and_r(v85, v98);
						v100 = bic_r(v85, v98);
						v101 = any(&v99);
						if v101 {
							sta_u32(v33, v99, splat(5u32 as u32));
							break 'b23;
						} else {
							break 'b23;
						}
					}
					v107 = any(&v100);
					if v107 {
						'b28: {
							v111 = orr_r(orr_r(v66, v80), v94);
							v112 = and_r(v100, v111);
							v113 = bic_r(v100, v111);
							v114 = any(&v112);
							if v114 {
								i07d95fe58695c361(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v112, a0, a1);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						v120 = any(&v113);
						if v120 {
							'b33: {
								v122 = ceq_r(v34, splat(5u32 as u32));
								v123 = ceq_r(a1, splat(61u32 as u32));
								v125 = orr_r(v123, ceq_r(a1, splat(33u32 as u32)));
								v126 = ceq_r(a1, splat(62u32 as u32));
								v129 = and_r(v122, orr_r(v125, v126));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v132 = any(&v130);
								if v132 {
									sta_u32(v33, v130, splat(0u32 as u32));
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v138 = any(&v131);
							if v138 {
								'b40: {
									v140 = v122;
									v141 = and_r(v131, v140);
									v142 = bic_r(v131, v140);
									v143 = any(&v141);
									if v143 {
										'b41: {
											sta_u32(v33, v141, splat(6u32 as u32));
											v147 = fla((cx.fp as u64).wrapping_add(4352), 40);
											cpy(at((cx.fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v141, 24);
											v149 = fla((cx.fp as u64).wrapping_add(4376), 40);
											v151 = lda_u32(add64(a2, splat64(8u64 as u64)), v141);
											{ let i = words2(iota(0)); stj_u32(v141, v151, |j| (((cx.fp as u64).wrapping_add(4376)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v153 = fla((cx.fp as u64).wrapping_add(4380), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4380)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v155 = fla((cx.fp as u64).wrapping_add(4384), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4384)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v157 = fla((cx.fp as u64).wrapping_add(4388), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4388)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v159 = fla((cx.fp as u64).wrapping_add(5632), 40);
											cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4352), &v141, 40);
											v161 = fla((cx.fp as u64).wrapping_add(1536), 40);
											cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v141, 40);
											cpy(l64(a0), at((cx.fp as u64).wrapping_add(1536), iota(0), 40), &v141, 40);
											v164 = add64(a0, splat64(60u64 as u64));
											sta_u32(v164, v141, splat(1u32 as u32));
											v166 = lda_u32(v164, v141);
											v167 = cne_r(v166, splat(0u32 as u32));
											v168 = v167;
											v169 = and_r(v141, v168);
											v170 = any(&v169);
											if v170 {
												v175 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v169, a0);
												v178 = bsl_r(v169, ceq_r(v175, a1), v167);
												v181 = v178;
												break 'b41;
											} else {
												v181 = v167;
												break 'b41;
											}
										}
										sta_u32(v164, v141, and_r(v181, splat(1)));
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v173 = any(&v142);
								if v173 {
									'b48: {
										v185 = ceq_r(v34, splat(6u32 as u32));
										v187 = and_r(v185, v126);
										v188 = and_r(v142, v187);
										v189 = bic_r(v142, v187);
										v190 = any(&v188);
										if v190 {
											'b49: {
												v194 = lda_u32(add64(a0, splat64(60u64 as u64)), v188);
												v195 = cne_r(v194, splat(0u32 as u32));
												v196 = v195;
												v197 = and_r(v188, v196);
												v198 = any(&v197);
												if v198 {
													v203 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v197, a0);
													v205 = bsl_r(v197, ceq_r(v203, splat((-1i64 as i32) as u32)), v195);
													v208 = v205;
													break 'b49;
												} else {
													v208 = v195;
													break 'b49;
												}
											}
											'b56: {
												v209 = v208;
												v210 = and_r(v188, v209);
												v211 = add64(a0, splat64(52u64 as u64));
												v212 = lda_u32(v211, v210);
												v215 = and_r(v208, ceq_r(v212, splat(4294967295u32 as u32)));
												v216 = and_r(v188, v215);
												v217 = any(&v216);
												if v217 {
													v220 = lda_u32(add64(a0, splat64(48u64 as u64)), v216);
													sta_u32(v211, v216, v220);
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v224 = add64(a0, splat64(48u64 as u64));
											v225 = lda_u32(v224, v188);
											sta_u32(v224, v188, add_r(v225, splat(1u32 as u32)));
											sta_u32(v33, v188, splat(0u32 as u32));
											break 'b48;
										} else {
											break 'b48;
										}
									}
									v201 = any(&v189);
									if v201 {
										'b59: {
											v230 = v185;
											v231 = and_r(v189, v230);
											v232 = bic_r(v189, v230);
											v233 = any(&v231);
											if v233 {
												'b60: {
													v236 = add64(a0, splat64(60u64 as u64));
													v237 = lda_u32(v236, v231);
													v238 = cne_r(v237, splat(0u32 as u32));
													v239 = v238;
													v240 = and_r(v231, v239);
													v241 = any(&v240);
													if v241 {
														v246 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, a0);
														v249 = bsl_r(v240, ceq_r(v246, a1), v238);
														v252 = v249;
														break 'b60;
													} else {
														v252 = v238;
														break 'b60;
													}
												}
												sta_u32(v236, v231, and_r(v252, splat(1)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v244 = any(&v232);
										if v244 {
											'b65: {
												v256 = ceq_r(v34, splat(7u32 as u32));
												v259 = and_r(v256, ceq_r(a1, splat(94u32 as u32)));
												v260 = and_r(v232, v259);
												v261 = bic_r(v232, v259);
												v262 = any(&v260);
												if v262 {
													sta_u32(v33, v260, splat(8u32 as u32));
													break 'b65;
												} else {
													break 'b65;
												}
											}
											v268 = any(&v261);
											if v268 {
												'b70: {
													v271 = orr_r(v256, ceq_r(v34, splat(8u32 as u32)));
													v274 = and_r(v271, ceq_r(a1, splat(93u32 as u32)));
													v275 = and_r(v261, v274);
													v276 = bic_r(v261, v274);
													v277 = any(&v275);
													if v277 {
														sta_u32(v33, v275, splat(9u32 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v283 = any(&v276);
												if v283 {
													'b75: {
														v286 = ceq_r(v34, splat(10u32 as u32));
														v287 = and_r(v276, v286);
														v288 = bic_r(v276, v286);
														v289 = any(&v287);
														if v289 {
															v292 = add64(a0, splat64(56u64 as u64));
															v293 = cge_r(a1, splat(48u32 as u32));
															v296 = and_r(and_r(v293, cle_r(a1, splat(57u32 as u32))), splat(1));
															v297 = lda_u32(v292, v287);
															sta_u32(v292, v287, orr_r(v297, v296));
															sta_u32(v33, v287, splat(9u32 as u32));
															break 'b75;
														} else {
															break 'b75;
														}
													}
													v303 = any(&v288);
													if v303 {
														i38a59dffc467ee08(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v288, a0, a1);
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
		return ;
	}
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3181bce9599a9230(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3197ebd1058b841f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b7: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i3e4e459e95137c2d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 < v22)) {
				v35 = v17;
				break 'b7;
			} else {
				v35 = v22;
				break 'b7;
			}
		} else {
			v25 = i772d453434a18546(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v30 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 < v30)) {
				v35 = v25;
				break 'b7;
			} else {
				v35 = v30;
				break 'b7;
			}
		}
	}
	return v35;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31aa70cc8c014511(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = idd35c0d974ecc5dc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i7e37d714eba3dd51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i8ce294c2d4db2b58(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i8cde38733617405d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `rl_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31b05b456dad48e1(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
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

/// `layer_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31b08881b6f0db7c(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v6: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i803aa747e981cb81(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

