//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `intern_scan_inner`, called.
pub(super) unsafe fn i1e4471df4a30f9b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a5, a3, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a5, a3, v86);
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
			i381b56435ef655e6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v94, v97);
			v152 = fla((cx.fp as u64).wrapping_add(59392), 176);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(59392), &v12, 176);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26624), &v12, 176);
			v155 = (cx.fp as u64).wrapping_add(32256);
			v157 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v157);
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
			v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v174);
			v177 = (((v94.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v177);
			v179 = fla((cx.fp as u64).wrapping_add(21016), 176);
			v180 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = lda_u32(add64(v180, splat64(332u64 as u64)), v12);
			v185 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v186 = fla((cx.fp as u64).wrapping_add(34304), 24);
			v187 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v188 = sub_r(v182, splat(1u32 as u32));
			v189 = fla((cx.fp as u64).wrapping_add(35072), 24);
			v190 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v12) as u64 * 176)) as *const u64).read_unaligned();
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v190, v188);
			v192 = fla((cx.fp as u64).wrapping_add(49152), 24);
			cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(49152), &v12, 24);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35072), &v12, 24);
			v195 = ib1eb386ffc6afad2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v186);
			v196 = i59a9b8b573961733(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, splat64(v155 as u64), v186, v195);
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
								v262 = i9cc15ecc6b90dfb2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v149, v175, v200, v203, v247, v244, a30, a31, a27);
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
									i00ba93297d80fef4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v286, v149, v175, v178, v200, v274);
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
									v320 = ib1eb386ffc6afad2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v315, v319);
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
									v327 = i59a9b8b573961733(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v315, splat64(v155 as u64), v326, v324);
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
													i00ba93297d80fef4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v392, v149, v175, v178, v200, splat(v395 as u32));
													v398 = fla((cx.fp as u64).wrapping_add(54272), 32);
													cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(54272), &v392, 32);
													v400 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v401 = if474db75ffc7253d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v392, v396, v400);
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
										v414 = i4773ab774a6cd578(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v360, v413);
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
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v420, a30, a31, a27);
									v423 = fla((cx.fp as u64).wrapping_add(49664), 8);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49664), &v258, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v258, 8);
									v426 = fla((cx.fp as u64).wrapping_add(42752), 8);
									v427 = fla((cx.fp as u64).wrapping_add(43008), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v418, a30, a31, a27);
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
													v564 = i57b1956a00cd4f86(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v508, v562, v489, v563);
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
									v499 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, bsl_r(v497, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v500 = fla((cx.fp as u64).wrapping_add(44800), 4);
									v502 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, bsl_r(v497, splat(0u32 as u32), v418), a30, a31, a27);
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
										i2cf10de048dd8b84(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v505, v155, v601, v602, v499, v603, v604, v606);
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
												v631 = i59a9b8b573961733(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v622, splat64(v155 as u64), v630, v324);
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

/// `consolidate_enckeys`'s chunk of every lane.
pub(super) unsafe fn i1e44b819dcabf9fa(cx: Cx) {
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
	i798a5d81507dac0e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_net_of`, called.
pub(super) unsafe fn i1e4c9ea4e8714516(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: i32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v21: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v23: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v50: u32;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v79: bool;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v81: R<2>;
	let mut v115: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v105: u32;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0i32;
	(v18, v19, v20) = (v4, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v37 = lda_u32(add64(a1, splat64(56u64 as u64)), v18);
				v39 = clt_r(splat(v19 as u32), v37);
				v40 = and_r(v18, v39);
				v41 = any(&v40);
				if v41 {
					v44 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v40, a1, a2, splat(v19 as u32));
					v46 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v40, 0u64, 0u32, v20, v44);
					v47 = bsl_w(v40, v46, v20);
					if v41 {
						v50 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v40, v50, v47);
						continue 'l1;
					} else {
						v23 = v47;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		v24 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, 24301u64);
		v25 = lda_u64(a0, v4);
		v27 = lda_u64(add64(v25, splat64(616u64 as u64)), v4);
		v29 = add64(v25, v27);
		v30 = lda_u64(a0, v4);
		v32 = lda_u32(add64(v30, splat64(632u64 as u64)), v4);
		v34 = and_r((lo::<2, 4>(v24)), v32);
		(v53, v54, v55, v56) = (v4, v34, splat(v16 as u32), v10);
		'l9: loop {
			'b13: {
				v60 = { let a = l64(add64(v29, mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v53); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v62 = ceq_r(v60, splat(0u32 as u32));
				v63 = and_r(v53, v62);
				v64 = bsl_r(v63, splat((0i64 as i32) as u32), v55);
				v65 = orr_r(v56, v63);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					(v76, v77, v78) = (v66, 0u32, splat(if true { u32::MAX } else { 0 }));
					'l12: loop {
						'b20: {
							v79 = any(&v76);
							if v79 {
								v87 = lda_u32(add64(a1, splat64(56u64 as u64)), v76);
								v90 = and_r(clt_r(splat(v77 as u32), v87), v78);
								v91 = and_r(v76, v90);
								v92 = any(&v91);
								if v92 {
									v95 = lda_u64(a0, v91);
									v97 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v91, v95, sub_r(v60, splat(1u32 as u32)), splat(v77 as u32));
									v98 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v91, a1, a2, splat(v77 as u32));
									v100 = bsl_r(v91, eq64(v97, v98), v78);
									v101 = bic_r(v91, v65);
									v102 = any(&v101);
									if v102 {
										v105 = v77.wrapping_add(1u32);
										(v76, v77, v78) = (v101, v105, v100);
										continue 'l12;
									} else {
										v81 = v100;
										break 'b20;
									}
								} else {
									v81 = v78;
									break 'b20;
								}
							} else {
								v81 = v78;
								break 'b20;
							}
						}
						v82 = v81;
						v83 = and_r(v66, v82);
						v84 = any(&v83);
						if v84 {
							v108 = lda_u64(a0, v83);
							v109 = ic3c4cb46b5a0693f(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v108, v54);
							v110 = bsl_r(v83, v109, v64);
							v111 = orr_r(v65, v83);
							(v71, v72) = (v111, v110);
							break 'b13;
						} else {
							(v71, v72) = (v65, v64);
							break 'b13;
						}
					}
				} else {
					(v71, v72) = (v65, v64);
					break 'b13;
				}
			}
			v73 = bic_r(v53, v71);
			v74 = any(&v73);
			if v74 {
				v115 = and_r(add_r(v54, splat(1u32 as u32)), v32);
				if v74 {
					(v53, v54, v55, v56) = (v73, v115, v72, v71);
					continue 'l9;
				} else {
					return v72;
				}
			} else {
				return v72;
			}
		}
	}
}

/// `extra_col`, called.
pub(super) unsafe fn i1e573cde3711dd89(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: u8;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

/// `sk_vput`, called.
pub(super) unsafe fn i1e58a7a20921dce2(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `change_rows_change_inner`, called.
pub(super) unsafe fn i1e793ac6ddc74569(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			i4eb414ea1583b802(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, false, v123, v126, 0u64, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `semi_change_clear_items`'s chunk of every lane.
pub(super) unsafe fn i1ecb3e68e92610ca(cx: Cx) {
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
	if87e87e6b907aa75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe fn i1ef4280922aede18(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (cx.fp as u64).wrapping_add(7424);
		v15 = (cx.fp as u64).wrapping_add(14336);
		iaa1062a0ffeed513(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v17 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		v21 = (((v15.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(21248);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v24);
		v26 = (cx.fp as u64).wrapping_add(23296);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v25, v21);
		v28 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v34);
		v36 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (cx.fp as u64).wrapping_add(28928);
		i7c4f28e1d926af4a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v35, v14, v40);
		v43 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `runs_index`, called.
pub(super) unsafe fn i1f15a5c79e97ee4e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: i32) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<2>;
	let mut v164: u32;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v301: R<4>;
	let mut v302: u64;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v231: R<2>;
	let mut v237: R<2>;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v257: u64;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = i948aacc1f5080aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = iebd1136bc6127476(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v144 = and_r((lo::<2, 4>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words2(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), a1, splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<2, 4>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<2, 4>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<2, 4>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words2(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words2(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words2(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words2(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 8]; let xs = words2(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<2, 4>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words2(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_relation`, called.
pub(super) unsafe fn i1f9708a8fe4b0241(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v13 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			sta_u32(a3, v16, a1);
			(v22, v23) = (v16, 3u32);
			break 'b3;
		} else {
			(v22, v23) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v24 = bic_r(v0, v22);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u64(add64(a0, splat64(16u64 as u64)), v24);
			v33 = lda_u32(add64(v28, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v13)), R([vdupq_n_u32(0); 2]))), v24);
			sta_u64(a2, v24, cat_w(v33, R([vdupq_n_u32(0); 2])));
			v36 = bsl_r(v24, splat(4294967295u32 as u32), splat(v23 as u32));
			v39 = v36;
			break 'b6;
		} else {
			v39 = splat(v23 as u32);
			break 'b6;
		}
	}
	return v39;
}

/// `rl_cell`, called.
pub(super) unsafe fn i1fc3511a38c5a3d9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v68: R<4>;
	let mut v70: u64;
	let mut v71: R<4>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v109: R<4>;
	let mut v112: u32;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				v31 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					'b9: {
						v41 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, a3, a4);
						v42 = fla((cx.fp as u64).wrapping_add(15616), 80);
						v43 = (l64(a0)[first(&v34) & 7] as u64);
						v45 = eq64(a0, splat64(v43 as u64));
						v46 = bic_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, v41);
							v56 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						} else {
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v43, v41);
							v60 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						}
					}
					v63 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v42, a4, v31);
					(v50, v51) = (v34, v63);
					break 'b8;
				} else {
					(v50, v51) = (v8, splat64(v10 as u64));
					break 'b8;
				}
			}
			v52 = bic_r(v1, v50);
			v53 = any(&v52);
			if v53 {
				'b15: {
					if v53 {
						v67 = 0u32;
						'l14: loop {
							'b20: {
								v68 = fla((cx.fp as u64).wrapping_add(7168), 32);
								v70 = ((v67 as u64)).wrapping_mul(8u64);
								v71 = add64(v68, splat64(v70 as u64));
								v72 = 11u32.wrapping_add(v67);
								v73 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, a3, a4);
								v74 = fla((cx.fp as u64).wrapping_add(15616), 80);
								v75 = (l64(a0)[first(&v52) & 7] as u64);
								v77 = eq64(a0, splat64(v75 as u64));
								v78 = bic_r(v52, v77);
								v79 = any(&v78);
								if v79 {
									i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, v73);
									v102 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								} else {
									i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v75, v73);
									v106 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								}
							}
							v109 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v74, a4, splat(v72 as u32));
							{ let i = words2(iota(0)); stj_u64(v52, v109, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v70 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v53 {
								v112 = v67.wrapping_add(1u32);
								if v53 {
									if ((v112 < 4u32)) {
										v67 = v112;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				v87 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
				v88 = fla((cx.fp as u64).wrapping_add(7168), 32);
				v89 = fla((cx.fp as u64).wrapping_add(8192), 12);
				v90 = i33fff4f3ef9ac5f7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a0, v87, v88, v89);
				v92 = ceq_r(v90, R([vdupq_n_u32(0); 2]));
				v93 = and_r(v52, v92);
				v94 = bsl_w(v93, splat64((0i64 as i64) as u64), v51);
				v95 = orr_r(v50, v93);
				v96 = bic_r(v52, v95);
				v97 = any(&v96);
				if v97 {
					v120 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v121 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v96, a0, v120);
					v122 = fla((cx.fp as u64).wrapping_add(8196), 12);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v127 = lda_u32(add64(v121, cat_w(add_r(v123, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
					v129 = bsl_w(v96, cat_w(v127, R([vdupq_n_u32(0); 2])), v94);
					v39 = v129;
					break 'b5;
				} else {
					v39 = v94;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = ic6c665e446bdd0ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_end`, called.
pub(super) unsafe fn i1fe7dfe3db8f3c4c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a3), splat(0u32 as u32))));
		v32 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v33), 1);
		v37 = ceq_r(v36, splat(6u32 as u32));
		v41 = ceq_r(orr_r(v37, ceq_r(v36, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v33), 1);
			v48 = ceq_r(v46, splat(8u32 as u32));
			v49 = and_r(v43, v48);
			v50 = bsl_r(v49, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v51 = orr_r(v42, v49);
			v52 = bic_r(v43, v51);
			v53 = any(&v52);
			if v53 {
				'b8: {
					v58 = a0.wrapping_add(488u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = mul_r(splat(4u32 as u32), v32);
					v61 = add_r(splat(v59 as u32), v60);
					v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v61), 1);
					v65 = add_r(v64, splat(20u32 as u32));
					v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v65), 1);
					v70 = ceq_r(v68, splat(0u32 as u32));
					v71 = and_r(v52, v70);
					v72 = bic_r(v52, v70);
					v73 = any(&v71);
					if v73 {
						v76 = (((v58 as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(v76 as u32), v60);
						v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v77), 1);
						v81 = add_r(v80, splat(44u32 as u32));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v81), 1);
						v87 = v84;
						break 'b8;
					} else {
						v87 = splat(v15 as u32);
						break 'b8;
					}
				}
				'b13: {
					v88 = any(&v72);
					if v88 {
						'b14: {
							v90 = add_r(v33, splat(4u32 as u32));
							v93 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v90), 1);
							v94 = i94f392ebb2d5cdb1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a1, v93);
							v95 = bsl_r(v72, v94, splat(4294967295u32 as u32));
							v96 = ceq_r(v95, splat(4294967295u32 as u32));
							v97 = v96;
							v98 = bic_r(v72, v97);
							v99 = any(&v98);
							if v99 {
								v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
								v115 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v112), 1);
								v117 = bsl_r(v98, ceq_r(v115, splat(4294967295u32 as u32)), v96);
								v120 = v117;
								break 'b14;
							} else {
								v120 = v96;
								break 'b14;
							}
						}
						v121 = v120;
						v122 = and_r(v72, v121);
						v123 = bsl_r(v122, splat(4294967293u32 as u32), v50);
						v124 = orr_r(v51, v122);
						v125 = bic_r(v72, v124);
						v126 = any(&v125);
						if v126 {
							v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
							v134 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v131), 1);
							v135 = bsl_r(v125, v134, v87);
							(v102, v103, v104, v105) = (v124, v135, v123, v95);
							break 'b13;
						} else {
							(v102, v103, v104, v105) = (v124, v87, v123, v95);
							break 'b13;
						}
					} else {
						(v102, v103, v104, v105) = (v51, v87, v50, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v106 = bic_r(v52, v102);
				v107 = any(&v106);
				if v107 {
					v138 = ceq_r(v103, splat(4294967295u32 as u32));
					v139 = v138;
					v140 = bic_r(v106, v139);
					v144 = orr_r(v138, cne_r(R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v145 = and_r(v106, v144);
					v146 = bsl_r(v145, splat(4294967295u32 as u32), v104);
					v147 = orr_r(v102, v145);
					v148 = bic_r(v106, v147);
					v149 = any(&v148);
					if v149 {
						'b23: {
							v152 = cne_r(v105, splat(4294967295u32 as u32));
							v153 = v152;
							v154 = and_r(v148, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add_r(v33, splat(12u32 as u32));
								v161 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v158), 1);
								v164 = bsl_r(v154, cne_r(and_r(v161, splat(16777216u32 as u32)), splat(0u32 as u32)), v152);
								v167 = v164;
								break 'b23;
							} else {
								v167 = v152;
								break 'b23;
							}
						}
						'b28: {
							v168 = v167;
							v169 = and_r(v148, v168);
							v170 = any(&v169);
							if v170 {
								'b29: {
									v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v105), splat(7u32 as u32))));
									v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v169, v175), 1);
									v180 = ceq_r(v178, splat(4294967295u32 as u32));
									v181 = bic_r(v169, v180);
									v182 = any(&v181);
									if v182 {
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(4u32 as u32))));
										v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v193), 1);
										v197 = bsl_r(v181, v196, splat(4294967295u32 as u32));
										v200 = v197;
										break 'b29;
									} else {
										v200 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v201 = ceq_r(v200, splat(4294967295u32 as u32));
								v202 = v201;
								v203 = bic_r(v169, v202);
								v207 = orr_r(v201, cne_r(R(core::array::from_fn(|r| vshlq_u32(v200.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v208 = and_r(v169, v207);
								v209 = bsl_r(v208, splat(4294967292u32 as u32), v146);
								v210 = orr_r(v147, v208);
								(v185, v186) = (v210, v209);
								break 'b28;
							} else {
								(v185, v186) = (v147, v146);
								break 'b28;
							}
						}
						v187 = bic_r(v148, v185);
						v188 = any(&v187);
						if v188 {
							v213 = bsl_r(v187, and_r(v103, splat(7)), v186);
							v56 = v213;
							break 'b5;
						} else {
							v56 = v186;
							break 'b5;
						}
					} else {
						v56 = v146;
						break 'b5;
					}
				} else {
					v56 = v104;
					break 'b5;
				}
			} else {
				v56 = v50;
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `merge_ranks_items`'s chunk of every lane.
pub(super) unsafe fn i1fe8814d024213d8(cx: Cx) {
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
	i3c2246cdcb602047(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_run_bucket`, called.
pub(super) unsafe fn i1ff2ad7a9bcab3a1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v45: R<2>;
	let mut v50: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v110: bool;
	let mut v99: u32;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v112: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v129: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v170: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: u32;
	'b4: {
		v2 = k;
		v24 = lda_u64(add64(a0, splat64(216u64 as u64)), v2);
		v26 = lda_u32(add64(v24, splat64(360u64 as u64)), v2);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u64(add64(a0, splat64(224u64 as u64)), v30);
			v35 = add64(a0, splat64(176u64 as u64));
			v36 = lda_u64(v35, v30);
			v37 = icfc596e015fc57ce(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, v36, a1);
			v39 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v26));
			v42 = lda_u32(add64(v34, cat_w(v39, R([vdupq_n_u32(0); 2]))), v30);
			(v47, v48, v49) = (v30, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v50 = any(&v47);
					if v50 {
						v60 = clt_r(splat(v48 as u32), v42);
						v63 = and_r(v60, ceq_r(v49, splat(4294967295u32 as u32)));
						v64 = and_r(v47, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = add_r(v39, splat(4u32 as u32));
								v69 = 5u32.wrapping_mul(v48);
								v75 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v64);
								v76 = ceq_r(v75, a2);
								v77 = v76;
								v78 = and_r(v64, v77);
								v79 = any(&v78);
								if v79 {
									v87 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v78);
									v89 = bsl_r(v78, ceq_r(v87, v37), v76);
									v92 = v89;
									break 'b14;
								} else {
									v92 = v76;
									break 'b14;
								}
							}
							v93 = v92;
							v94 = and_r(v64, v93);
							v95 = bsl_r(v94, splat(v48 as u32), v49);
							v96 = bic_r(v64, v29);
							v97 = any(&v96);
							if v97 {
								v99 = v48.wrapping_add(1u32);
								(v47, v48, v49) = (v96, v99, v95);
								continue 'l3;
							} else {
								v52 = v95;
								break 'b9;
							}
						} else {
							v52 = v49;
							break 'b9;
						}
					} else {
						v52 = v49;
						break 'b9;
					}
				}
				v54 = ceq_r(v52, splat(4294967295u32 as u32));
				v55 = and_r(v30, v54);
				v56 = orr_r(v29, v55);
				v57 = bic_r(v30, v56);
				v58 = any(&v57);
				if v58 {
					v104 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v107, v108, v109) = (v57, 0u32, v104);
					'l15: loop {
						'b22: {
							v110 = any(&v107);
							if v110 {
								v142 = lda_u64(v35, v107);
								v146 = lda_u32(add64(v142, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
								v148 = clt_r(splat(v108 as u32), v146);
								v149 = and_r(v107, v148);
								v150 = any(&v149);
								if v150 {
									'b25: {
										v156 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v108 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v157 = and_r(v149, v156);
										v158 = any(&v157);
										if v158 {
											v165 = id44358025db71f84(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v157, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v108))) as u32)));
											v166 = v165;
											v170 = bsl_r(v157, mul_r(eor_r(v109, (lo::<2, 4>(v166))), splat(2246822519u32 as u32)), v109);
											v175 = bsl_r(v157, mul_r(eor_r(v170, (lo::<2, 4>(shr64(v166, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v109);
											v178 = v175;
											break 'b25;
										} else {
											v178 = v109;
											break 'b25;
										}
									}
									v179 = bic_r(v149, v56);
									v180 = any(&v179);
									if v180 {
										v182 = v108.wrapping_add(1u32);
										(v107, v108, v109) = (v179, v182, v178);
										continue 'l15;
									} else {
										v112 = v178;
										break 'b22;
									}
								} else {
									v112 = v109;
									break 'b22;
								}
							} else {
								v112 = v109;
								break 'b22;
							}
						}
						v114 = eor_r(v112, R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v115 = add_r(v39, splat(4u32 as u32));
						v116 = mul_r(splat(5u32 as u32), v52);
						v122 = lda_u32(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						sta_u32(a3, v57, v122);
						v129 = lda_u32(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v135 = lda_u32(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v140 = bsl_r(v57, add_r(v129, mul_r(splat(4u32 as u32), and_r(v114, sub_r(v135, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v45 = v140;
						break 'b4;
					}
				} else {
					v45 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v45 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v45;
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i1ffcb449ebb69a85(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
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
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `clif_f16_end`, called.
pub(super) unsafe fn i205cdcc222d62fb4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v9 = i7f04c770ba744cd1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v13 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = clt_r(v9, v14);
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, v14, v9);
	v19 = i7f04c770ba744cd1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v20 = i5118addbc69e4b24(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<2, 4>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = lda_u32(v13, v0);
	v29 = clt_r(v26, v27);
	v30 = bic_r(v0, v29);
	return bsl_r(v30, v27, v26);
}

/// `clif_f17_end`, called.
pub(super) unsafe fn i20e95d1f738f3691(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v54: R<2>;
	'b3: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i21121646bb96a5a3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
			v31 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
			v32 = lda_u32(v31, v1);
			v34 = clt_r(v27, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v27);
			v37 = i21121646bb96a5a3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
			v38 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, a3);
			v40 = lo::<2, 4>(shr64(v38, (32u64 as u32) % 64));
			v42 = i51f095b3b4dd7418(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, v40, (lo::<2, 4>(v38)), 2u32, 3u32, a3);
			v43 = add_r(v37, v42);
			v45 = clt_r(v43, v36);
			v46 = bic_r(v1, v45);
			v47 = bsl_r(v46, v43, v36);
			v48 = lda_u32(v31, v1);
			v50 = clt_r(v47, v48);
			v51 = bic_r(v1, v50);
			v52 = bsl_r(v51, v48, v47);
			v56 = v52;
			break 'b3;
		} else {
			v54 = i065ce165c89869d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, v20, a3);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `consolidate_encwords`'s chunk of every lane.
pub(super) unsafe fn i20ff6c45dd81b837(cx: Cx) {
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
	ic6d7129ac18f3127(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn i21121646bb96a5a3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	v1 = k;
	v10 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, splat(0u32 as u32), 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i51f095b3b4dd7418(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, splat(v18 as u32), 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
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

/// `merge_count_items`'s chunk of every lane.
pub(super) unsafe fn i219a2c662fba1929(cx: Cx) {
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
	id7749e5adafb06cb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

