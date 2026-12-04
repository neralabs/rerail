//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
pub(super) unsafe fn idd31dcd3c3de035b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v56: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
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
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v224: R<4>;
	let mut v228: u64;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v287: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v312: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v467: u32;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v356: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v490: R<4>;
	let mut v491: R<2>;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v379: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v387: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v500: u32;
	let mut v501: u64;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v509: R<4>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v521: R<2>;
	let mut v527: R<2>;
	let mut v533: R<2>;
	let mut v539: R<2>;
	let mut v541: R<4>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v559: R<4>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v411: u32;
	let mut v412: R<4>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v389: R<2>;
	let mut v391: u32;
	let mut v393: R<4>;
	let mut v398: R<4>;
	let mut v399: i32;
	let mut v403: R<2>;
	let mut v428: bool;
	let mut v424: R<2>;
	let mut v568: R<2>;
	let mut v570: R<4>;
	let mut v575: R<2>;
	let mut v581: R<2>;
	let mut v598: R<2>;
	let mut v602: R<2>;
	let mut v603: R<4>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v419: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v586: u32;
	let mut v587: u64;
	let mut v588: R<4>;
	let mut v590: R<2>;
	let mut v608: bool;
	let mut v448: u32;
	let mut v449: R<4>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v430: R<2>;
	let mut v433: R<4>;
	let mut v596: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v456: R<2>;
	let mut v619: u32;
	let mut v620: R<4>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v627: R<2>;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v642: R<2>;
	let mut v644: R<4>;
	let mut v649: R<4>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v656: u32;
	let mut v657: u64;
	let mut v658: R<4>;
	let mut v659: R<4>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v682: u32;
	let mut v683: u64;
	let mut v684: u32;
	let mut v685: u64;
	let mut v687: u32;
	v13 = k;
	v56 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 49664);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = if56df3674ff24be6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
				v175 = i1817820ea2160707(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b17: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), v198, splat(v171 as u32));
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = fla(cx.fp as u64 + 23552, 48);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = fla(cx.fp as u64 + 25088, 48);
						v214 = splat(if ((v208 == v208)) { u32::MAX } else { 0 });
						v215 = bic_r(v187, v214);
						v217 = splat(if ((v211 == v211)) { u32::MAX } else { 0 });
						v218 = bic_r(v187, v217);
						v219 = orr_r(v215, v218);
						v220 = any(&v219);
						if v220 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, splat64(v208 as u64), splat64(v211 as u64), 5u32, v173, 2u32);
							v224 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v187, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
							v228 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v228 as u64); 8], &v187, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v187, 48);
						v233 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v235 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v238 = add_r(add_r(splat(v235 as u32), mul_r(splat(128u32 as u32), v233)), splat(8u32 as u32));
						v241 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v238), 1);
						v242 = cne_r(v241, splat(0u32 as u32));
						v243 = ia766c9e9a1cbab0e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
						v245 = cne_r(v243, splat(4294967295u32 as u32));
						v246 = and_r(v187, v245);
						v247 = any(&v246);
						if v247 {
							v249 = i1ff5efbbad1c2eed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v246, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v171, v173);
							v251 = ceq_r(v249, splat(4294967295u32 as u32));
							v252 = and_r(v246, v251);
							v253 = orr_r(v186, v252);
							v254 = bic_r(v246, v253);
							v255 = any(&v254);
							if v255 {
								'b28: {
									v262 = mul_r(splat(4u32 as u32), v249);
									v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(2u32 as u32))));
									v268 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v265), 1);
									v269 = cat_w(v268, R([vdupq_n_u32(0); 2]));
									v272 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(1u32 as u32))));
									v275 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v272), 1);
									v278 = add64(v269, sx64(v275));
									v279 = cne_r(v200, splat(268435455u32 as u32));
									v282 = and_r(v279, cne_r(v200, splat(268435454u32 as u32)));
									v283 = and_r(v254, v282);
									v284 = any(&v283);
									if v284 {
										v287 = add_r(splat(5u32 as u32), v175);
										v291 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v283, v287), 4);
										v292 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v283, v76, v291);
										(v310, v311) = (v283, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v312 = any(&v310);
												if v312 {
													v320 = clt_r(v311, v204);
													v321 = and_r(v310, v320);
													v322 = any(&v321);
													if v322 {
														v325 = (words2(v311)[first(&v321)] as u32);
														v326 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v325);
														i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, v292, v200, v311, v326);
														v328 = bic_r(v321, v253);
														v329 = any(&v328);
														if v329 {
															v333 = bsl_r(v328, add_r(v311, splat(1u32 as u32)), v311);
															(v310, v311) = (v328, v333);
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
												v314 = bic_r(v283, v253);
												v315 = v242;
												v316 = and_r(v314, v315);
												v317 = any(&v316);
												if v317 {
													v336 = i9d25e8e5cfb9b1c3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, splat64(v76 as u64), splat64(v137 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, v292, v200, v204, v336);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v341 = eq64(v269, splat64((0i64 as i64) as u64));
											v342 = bic_r(v314, v341);
											v344 = bsl_r(v342, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v346 = lda_u64(add64(v292, splat64(600u64 as u64)), v314);
											v351 = add64(v292, add64(v346, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v352 = v344;
											sta_u32(v351, v314, v352);
											i148855b411981120(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v314, v292, v200, v352);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v297 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(3u32 as u32))));
								v300 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v297), 1);
								v301 = eq64(v269, v278);
								v304 = orr_r(v301, ceq_r(v300, splat(268435455u32 as u32)));
								v305 = and_r(v254, v304);
								v306 = orr_r(v253, v305);
								v307 = bic_r(v254, v306);
								v308 = any(&v307);
								if v308 {
									'b48: {
										v356 = ia766c9e9a1cbab0e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v307, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
										v360 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v356), splat(4u32 as u32))));
										v363 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v307, v360), 1);
										v365 = add_r(splat(5u32 as u32), and_r(v363, splat(7)));
										v369 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v307, v365), 4);
										v370 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v369);
										v372 = lt64s(splat64((0i64 as i64) as u64), v269);
										v373 = and_r(v307, v372);
										v374 = any(&v373);
										if v374 {
											(v385, v386) = (v373, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v387 = any(&v385);
													if v387 {
														v406 = clt_r(v386, v204);
														v407 = and_r(v385, v406);
														v408 = any(&v407);
														if v408 {
															v411 = (words2(v386)[first(&v407)] as u32);
															v412 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v407, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v411);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v407, v370, v300, v386, v412);
															v414 = bic_r(v407, v306);
															v415 = any(&v414);
															if v415 {
																v419 = bsl_r(v414, add_r(v386, splat(1u32 as u32)), v386);
																(v385, v386) = (v414, v419);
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
												v389 = bic_r(v373, v306);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v389, v370, v300, v204, v269);
												v391 = ((-1i64 as i32) as u32);
												v393 = lda_u64(add64(v370, splat64(600u64 as u64)), v389);
												v398 = add64(v370, add64(v393, cat_w(mul_r(splat(4u32 as u32), v300), R([vdupq_n_u32(0); 2]))));
												v399 = (v391 as i32);
												sta_u32(v398, v389, splat(v399 as u32));
												i148855b411981120(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v389, v370, v300, splat(v399 as u32));
												v403 = bsl_r(v389, add_r(v300, splat(1u32 as u32)), v300);
												v379 = v403;
												break 'b48;
											}
										} else {
											v379 = v300;
											break 'b48;
										}
									}
									'b63: {
										v381 = lt64s(splat64((0i64 as i64) as u64), v278);
										v382 = and_r(v307, v381);
										v383 = any(&v382);
										if v383 {
											(v426, v427) = (v382, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v428 = any(&v426);
													if v428 {
														v443 = clt_r(v427, v204);
														v444 = and_r(v426, v443);
														v445 = any(&v444);
														if v445 {
															v448 = (words2(v427)[first(&v444)] as u32);
															v449 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v444, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v448);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v444, v370, v379, v427, v449);
															v451 = bic_r(v444, v306);
															v452 = any(&v451);
															if v452 {
																v456 = bsl_r(v451, add_r(v427, splat(1u32 as u32)), v427);
																(v426, v427) = (v451, v456);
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
												v430 = bic_r(v382, v306);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v430, v370, v379, v204, v278);
												v433 = lda_u64(add64(v370, splat64(600u64 as u64)), v430);
												sta_u32(add64(v370, add64(v433, cat_w(mul_r(splat(4u32 as u32), v379), R([vdupq_n_u32(0); 2])))), v430, splat((1i64 as i32) as u32));
												i148855b411981120(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v430, v370, v379, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v424 = orr_r(v306, v307);
									v258 = v424;
									break 'b22;
								} else {
									v258 = v306;
									break 'b22;
								}
							} else {
								v258 = v253;
								break 'b22;
							}
						} else {
							v258 = v186;
							break 'b22;
						}
					}
					v259 = bic_r(v187, v258);
					v260 = any(&v259);
					if v260 {
						v460 = ceq_r(v200, splat(268435455u32 as u32));
						v461 = and_r(v259, v460);
						v462 = orr_r(v258, v461);
						v463 = bic_r(v259, v462);
						v464 = any(&v463);
						if v464 {
							'b42: {
								v467 = (((v153 as u64)) as *const u32).read_unaligned();
								v471 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v467 as u32), v104), splat(2u32 as u32))));
								v474 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v463, v471), 1);
								v476 = v474;
								v477 = i6d30cfdcc7677d7f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v463, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
								v478 = i588b714ad7366d8e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v463, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v199, v477, v171, v173);
								v479 = v242;
								v480 = and_r(v463, v479);
								v481 = fla(cx.fp as u64 + 23584, 48);
								v482 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v484 = and_r(v242, cne_r(v482, splat(0u32 as u32)));
								v485 = v484;
								v486 = and_r(v463, v485);
								v487 = any(&v486);
								if v487 {
									v490 = fla(cx.fp as u64 + 27648, 128);
									v491 = i966a57ea0f329ccd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v486, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v490);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v494 = v476;
								v496 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v494.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v497 = and_r(v463, v496);
								v498 = any(&v497);
								if v498 {
									'b64: {
										v500 = (((v206 as u64)) as *const u32).read_unaligned();
										v501 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v497, v76, v500);
										v502 = fla(cx.fp as u64 + 32768, 176);
										cpy(at((cx.fp as u64 + 32768), iota(0), 176), [(v76 as u64); 8], &v497, 176);
										v504 = mul_r(splat(8u32 as u32), v174);
										v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(2u32 as u32))));
										v509 = add64(splat64(v146 as u64), cat_w(v507, R([vdupq_n_u32(0); 2])));
										v510 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v497, v507), 1);
										v511 = i22b46bcbd4c282c1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v497, v502, splat64(v152 as u64), v478, v204, v510);
										v512 = mul_r(splat(8u32 as u32), v200);
										v515 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(0u32 as u32))));
										{ let i = words2(v515); stj_u32(v497, v174, |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v521 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(1u32 as u32))));
										{ let i = words2(v521); stj_u32(v497, v511, |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v527 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(2u32 as u32))));
										{ let i = words2(v527); stj_u32(v497, splat(0u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v533 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(3u32 as u32))));
										{ let i = words2(v533); stj_u32(v497, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v539 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(4u32 as u32))));
										v541 = add64(splat64(v501 as u64), cat_w(v539, R([vdupq_n_u32(0); 2])));
										v542 = and_r(v497, v485);
										v543 = bic_r(v497, v485);
										v544 = any(&v542);
										if v544 {
											v551 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v542, v507), 1);
											v554 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(1u32 as u32))));
											v557 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v542, v554), 1);
											v559 = i5c76404f53f9ad08(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v542, v76, v551, v511, sub_r(v557, splat(1u32 as u32)));
											v560 = lo::<2, 4>(v559);
											v563 = v560;
											break 'b64;
										} else {
											v563 = splat(v56 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words2(v539); stj_u32(v497, bsl_r(v543, splat(0u32 as u32), v563), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v568 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(5u32 as u32))));
										v570 = add64(splat64(v501 as u64), cat_w(v568, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v568); stj_u32(v497, bsl_r(v543, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v575 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(6u32 as u32))));
										{ let i = words2(v575); stj_u32(v497, splat(0u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v581 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(7u32 as u32))));
										{ let i = words2(v581); stj_u32(v497, splat(0u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v544 {
											v586 = (((v209 as u64)) as *const u32).read_unaligned();
											v587 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v542, v76, v586);
											v588 = fla(cx.fp as u64 + 27648, 128);
											v590 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											ic5aea62531a8da3c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v542, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v587 as u64), v175, v588, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v590, add_r(v200, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v596 = orr_r(v462, v497);
									v547 = v596;
									break 'b58;
								} else {
									v547 = v462;
									break 'b58;
								}
							}
							v548 = bic_r(v463, v547);
							v549 = any(&v548);
							if v549 {
								v598 = add_r(splat(5u32 as u32), v175);
								v602 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v548, v598), 4);
								v603 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v548, v76, v602);
								(v606, v607) = (v548, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v608 = any(&v606);
										if v608 {
											v614 = clt_r(v607, v204);
											v615 = and_r(v606, v614);
											v616 = any(&v615);
											if v616 {
												v619 = (words2(v607)[first(&v615)] as u32);
												v620 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v615, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v619);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v615, v603, v200, v607, v620);
												v622 = bic_r(v615, v547);
												v623 = any(&v622);
												if v623 {
													v627 = bsl_r(v622, add_r(v607, splat(1u32 as u32)), v607);
													(v606, v607) = (v622, v627);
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
										v610 = and_r(v548, v479);
										v611 = any(&v610);
										if v611 {
											v633 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v478), splat(2u32 as u32))));
											v636 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v610, v633), 1);
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v610, v603, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v636), R([vdupq_n_u32(0); 2])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v642 = v494;
										v644 = lda_u64(add64(v603, splat64(600u64 as u64)), v548);
										v649 = add64(v603, add64(v644, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v650 = v642;
										sta_u32(v649, v548, v650);
										i148855b411981120(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v548, v603, v200, v650);
										v653 = and_r(v548, v485);
										v654 = any(&v653);
										if v654 {
											v656 = (((v209 as u64)) as *const u32).read_unaligned();
											v657 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v653, v76, v656);
											v658 = fla(cx.fp as u64 + 27648, 128);
											v659 = fla(cx.fp as u64 + 32768, 176);
											cpy(at((cx.fp as u64 + 32768), iota(0), 176), [(v76 as u64); 8], &v653, 176);
											v664 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
											v667 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v653, v664), 1);
											v668 = i22b46bcbd4c282c1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v653, v659, splat64(v152 as u64), v478, v204, v667);
											v669 = cne_r(v668, splat(4294967295u32 as u32));
											v670 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											ic5aea62531a8da3c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v653, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v657 as u64), v175, v658, v204, v669, orr_r(v670, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v678 = and_r(v484, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v494.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v679 = and_r(v548, v678);
									v680 = any(&v679);
									if v680 {
										v682 = (((v209 as u64)) as *const u32).read_unaligned();
										v683 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v76, v682);
										v684 = (((v206 as u64)) as *const u32).read_unaligned();
										v685 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v76, v684);
										v687 = (((v685.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										ieea7f061766ec529(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v683 as u64), splat(v687 as u32), v175, v603, v200);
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

/// `fx_checked_here`, called.
pub(super) unsafe fn iddecc2e009ed8001(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `wv_value`, called.
pub(super) unsafe fn ide0fb90390dc45e5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v1)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = and_r(a5, splat(255u32 as u32));
			v33 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = ceq_r(v33, splat(255u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = ceq_r(v33, splat(6u32 as u32));
					v49 = orr_r(v46, ceq_r(v31, splat(255u32 as u32)));
					v50 = bic_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v54 = add_r(splat(4u32 as u32), v31);
						v56 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v63 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v56, a4), v54))), R([vdupq_n_u32(0); 2]))), v50);
						v64 = bsl_r(v50, v63, splat(0u32 as u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = splat(0u32 as u32);
						break 'b8;
					}
				}
				v68 = iecb301a4002b050e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a1, a2, v33, v67, v35);
				v69 = bsl_w(v39, v68, a2);
				v44 = v69;
				break 'b5;
			} else {
				v44 = a2;
				break 'b5;
			}
		} else {
			v42 = i83c6f8d65e0f6fbb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, v24, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `change_rows_clear_items_inner`, called.
pub(super) unsafe fn ide1c95dc72949be2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = id9b1263b4f76a046(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn ide2b1867b31ace73(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v4, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v4, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v52 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
				v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
				v58 = clt_r(v56, v54);
				v59 = bic_r(v47, v58);
				v60 = bsl_r(v59, splat(0u32 as u32), v54);
				v61 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v62 = fla(cx.fp as u64 + 25600, 216);
				v63 = (l64(v11)[first(&v47)] as u64);
				v65 = eq64(v11, splat64(v63 as u64));
				v66 = bic_r(v47, v65);
				v67 = any(&v66);
				if v67 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v73 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v77 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v80 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v81 = fla(cx.fp as u64 + 32512, 216);
				if v67 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v84 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v88 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			v92 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v93 = add_r(v80, v92);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v95 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(4u64 as u64)), v47);
			v98 = mul_r(v93, v97);
			v100 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v102 = clt_r(v100, v98);
			v103 = bic_r(v47, v102);
			v106 = bsl_r(v47, add_r(v60, bsl_r(v103, splat(0u32 as u32), v98)), splat(0u32 as u32));
			v70 = v106;
			break 'b8;
		} else {
			v70 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v70;
}

/// `phase_encsum`, called.
pub(super) unsafe fn ide3ea1dd048da79d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	v0 = k;
	v8 = (l64(a0)[first(&v0)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v0, v10);
	v12 = any(&v11);
	if v12 {
		v14 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
		v15 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
		v16 = add64(a0, splat64(344u64 as u64));
		v17 = lda_u32(v16, v0);
		v18 = bsl_r(v0, { let w0 = words2(v15); let w1 = words2(v17); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v19 = lda_u32(v16, v0);
		v20 = bsl_r(v0, { let w0 = words2(v15); let w1 = words2(v19); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v21 = add64(a0, splat64(248u64 as u64));
		v23 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
		v24 = i119f29d0e2905030(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v0, v21, v23, v20);
		v26 = cge_r(v14, v24);
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v33 = fla(cx.fp as u64 + 12544, 32);
				v34 = (l64(v21)[first(&v28)] as u64);
				v36 = eq64(v21, splat64(v34 as u64));
				v37 = bic_r(v28, v36);
				v38 = any(&v37);
				if v38 {
					idfd494c3d0492fde(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, v21, v20, v14, v18);
					v42 = fla(cx.fp as u64 + 19456, 32);
					cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v28, 32);
					break 'b7;
				} else {
					ifb796ac78ab0e6c0(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, v34, v20, v14, v18);
					v46 = fla(cx.fp as u64 + 19456, 32);
					cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v28, 32);
					break 'b7;
				}
			}
			v49 = fla(cx.fp as u64 + 14336, 104);
			cpy(at((cx.fp as u64 + 14336), iota(0), 104), l64(v21), &v28, 104);
			v51 = fla(cx.fp as u64 + 14376, 104);
			v52 = ld_u32(((cx.fp as u64 + 14376)) as *const u8, iota(0), 104);
			v53 = fla(cx.fp as u64 + 14432, 104);
			v54 = ld_u32(((cx.fp as u64 + 14432)) as *const u8, iota(0), 104);
			i48659306cc8d114d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, a0, v33, add_r(v52, mul_r(add_r(mul_r(add_r(mul_r(v20, v54), v18), splat(6u32 as u32)), v14), splat(128u32 as u32))));
			return ;
		} else {
			return ;
		}
	} else {
		ib3d1bbc09559bae6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
		return ;
	}
}

/// `fx_rounds_own`, called.
pub(super) unsafe fn ide3fa496e19242bc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = ia1fba282ddb0c832(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(32u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(28u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = ieadd1a37dcd540f4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn ide4513164aaec04b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v136: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v167: bool;
	let mut v199: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v249: R<4>;
	let mut v211: R<4>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v268: R<4>;
	let mut v250: bool;
	let mut v259: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v287: R<4>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<4>;
	let mut v331: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v343: R<4>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v366: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v382: R<4>;
	let mut v386: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v419: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v356: R<4>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v435: bool;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v445: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v455: R<2>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v481: R<4>;
	let mut v485: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v495: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<4>;
	let mut v510: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v522: R<4>;
	let mut v525: R<4>;
	let mut v530: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v545: R<4>;
	let mut v549: R<4>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v559: R<4>;
	let mut v562: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v33 = (l64(a0)[first(&v8)] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v8, v35);
		v37 = any(&v36);
		if v37 {
			v39 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v42 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v8);
			v46 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
			v51 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v55 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v46, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
			v59 = cne_r(and_r(ge64(v47, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v60 = bic_r(v8, v59);
			v61 = bsl_w(v60, v55, splat64(18446744073709551615u64 as u64));
			v65 = cne_r(and_r(ceq_r(v42, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
			v66 = and_r(v8, v65);
			v67 = bic_r(v8, v65);
			v68 = bsl_w(v66, v51, splat64(0u64 as u64));
			v69 = any(&v67);
			if v69 {
				'b8: {
					v75 = add_r(a1, splat(48u32 as u32));
					v78 = lda_u32(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v67);
					v80 = v78;
					v81 = (18446744073709551608u64 as u32);
					v82 = and_r(v75, splat(v81 as u32));
					v85 = bsl_r(v67, add_r(v82, mul_r(v80, splat(8u32 as u32))), splat(0u32 as u32));
					v89 = cne_r(and_r(ceq_r(v42, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v90 = and_r(v67, v89);
					v91 = bic_r(v67, v89);
					v92 = any(&v90);
					if v92 {
						v95 = mul64(v39, v47);
						v97 = lo::<2, 4>(shr64(v95, (6u64 as u32) % 64));
						v99 = and_r((lo::<2, 4>(v95)), splat(63u32 as u32));
						v101 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v104 = lda_u64(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v90);
						v108 = lda_u64(add64(a0, cat_w(add_r(v101, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
						v111 = shrv64(v104, and_r(lo::<2, 4>(cat_w(and_r(v99, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v112 = shl64(v108, (1u64 as u32) % 64);
						v120 = bsl_w(v90, add64(v51, and_r(orr_r(v111, shlv64(v112, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v99), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
						v123 = v120;
						break 'b8;
					} else {
						v123 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				'b13: {
					v124 = any(&v91);
					if v124 {
						'b16: {
							v129 = cne_r(and_r(ceq_r(v42, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v130 = and_r(v91, v129);
							v131 = bic_r(v91, v129);
							v132 = any(&v130);
							if v132 {
								'b17: {
									v141 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
									v145 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
									v146 = bsl_w(v130, v145, splat64(0u64 as u64));
									v149 = sar64(v141, ((16i64 as i64) as u32) % 64);
									v150 = and_r(v141, splat64(65535u64 as u64));
									v151 = mul64(v39, v149);
									v155 = bsl_w(v130, add64(v151, shr64(mul64(v39, v150), (16u64 as u32) % 64)), splat64(0u64 as u64));
									v157 = and_r(eq64(v47, splat64(0u64 as u64)), splat(1));
									v159 = bsl_w(v130, mul64(v39, v47), splat64(0u64 as u64));
									v161 = cne_r(v157, splat((0i64 as i32) as u32));
									v162 = bic_r(v130, v161);
									v163 = any(&v162);
									if v163 {
										v170 = lo::<2, 4>(shr64(v159, (6u64 as u32) % 64));
										v172 = and_r((lo::<2, 4>(v159)), splat(63u32 as u32));
										v174 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v177 = lda_u64(add64(a0, cat_w(v174, R([vdupq_n_u32(0); 2]))), v162);
										v181 = lda_u64(add64(a0, cat_w(add_r(v174, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
										v184 = shrv64(v177, and_r(lo::<2, 4>(cat_w(and_r(v172, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v185 = shl64(v181, (1u64 as u32) % 64);
										v192 = bsl_w(v162, and_r(orr_r(v184, shlv64(v185, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v172), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61), splat64(0u64 as u64));
										v195 = v192;
										break 'b17;
									} else {
										v195 = splat64(0u64 as u64);
										break 'b17;
									}
								}
								v199 = bsl_w(v130, add64(add64(add64(v51, v155), v146), v195), splat64(0u64 as u64));
								v166 = v199;
								break 'b16;
							} else {
								v166 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						'b22: {
							v167 = any(&v131);
							if v167 {
								'b25: {
									v204 = cne_r(and_r(ceq_r(v42, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
									v205 = and_r(v131, v204);
									v206 = bic_r(v131, v204);
									v207 = any(&v205);
									if v207 {
										'b27: {
											v216 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v218 = bsl_w(v205, cat_w(v216, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
											v223 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v218)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v227 = cne_r(and_r(ge64(v218, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v228 = bic_r(v205, v227);
											v230 = bsl_w(v205, bsl_w(v228, v223, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v234 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v235 = cat_w(v234, R([vdupq_n_u32(0); 2]));
											v236 = add_r(a1, splat(56u32 as u32));
											v239 = lda_u32(add64(a0, cat_w(v236, R([vdupq_n_u32(0); 2]))), v205);
											v241 = v239;
											v242 = and_r(v236, splat(v81 as u32));
											v245 = bsl_r(v205, add_r(v242, mul_r(v241, splat(8u32 as u32))), splat(0u32 as u32));
											v246 = bsl_w(v205, v235, splat64(0u64 as u64));
											if v207 {
												(v252, v253, v254, v255, v256, v257) = (v205, v246, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v12);
												'l26: loop {
													'b37: {
														v259 = bsl_w(v252, sub64(v253, v254), v255);
														v263 = cne_r(and_r(lt64(splat64(1u64 as u64), v259), splat(1)), splat((0i64 as i32) as u32));
														v264 = and_r(v252, v263);
														v265 = bic_r(v252, v263);
														v266 = any(&v264);
														if v266 {
															v273 = add64(v254, shr64(v259, (1u64 as u32) % 64));
															v274 = mul64(v273, v218);
															v276 = lo::<2, 4>(shr64(v274, (6u64 as u32) % 64));
															v278 = and_r((lo::<2, 4>(v274)), splat(63u32 as u32));
															v280 = add_r(v245, R(core::array::from_fn(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
															v283 = lda_u64(add64(a0, cat_w(v280, R([vdupq_n_u32(0); 2]))), v264);
															v287 = lda_u64(add64(a0, cat_w(add_r(v280, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
															v290 = shrv64(v283, and_r(lo::<2, 4>(cat_w(and_r(v278, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
															v291 = shl64(v287, (1u64 as u32) % 64);
															v301 = cne_r(and_r(ge64(v39, and_r(orr_r(v290, shlv64(v291, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v278), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v230)), splat(1)), splat((0i64 as i32) as u32));
															v302 = bic_r(v264, v301);
															v303 = bsl_w(v302, v254, v273);
															v304 = bsl_w(v302, v273, v253);
															v305 = bsl_w(v264, v303, v254);
															v306 = bsl_w(v264, v304, v253);
															(v309, v310) = (v305, v306);
															break 'b37;
														} else {
															(v309, v310) = (v254, v253);
															break 'b37;
														}
													}
													v311 = bsl_w(v265, v309, v256);
													v312 = orr_r(v257, v265);
													v313 = bic_r(v252, v312);
													v314 = any(&v313);
													if v314 {
														(v252, v253, v254, v255, v256, v257) = (v313, v310, v309, v259, v311, v312);
														continue 'l26;
													} else {
														v268 = v311;
														break 'b27;
													}
												}
											} else {
												v268 = splat64(0u64 as u64);
												break 'b27;
											}
										}
										if v207 {
											v318 = mul64(v268, v47);
											v320 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
											v322 = and_r((lo::<2, 4>(v318)), splat(63u32 as u32));
											v324 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v327 = lda_u64(add64(a0, cat_w(v324, R([vdupq_n_u32(0); 2]))), v205);
											v331 = lda_u64(add64(a0, cat_w(add_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v334 = shrv64(v327, and_r(lo::<2, 4>(cat_w(and_r(v322, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v335 = shl64(v331, (1u64 as u32) % 64);
											v343 = bsl_w(v205, add64(v51, and_r(orr_r(v334, shlv64(v335, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v322), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
											v249 = v343;
											break 'b25;
										} else {
											v249 = splat64(0u64 as u64);
											break 'b25;
										}
									} else {
										v249 = splat64(0u64 as u64);
										break 'b25;
									}
								}
								'b36: {
									v250 = any(&v206);
									if v250 {
										'b38: {
											v349 = cne_r(and_r(ceq_r(v42, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
											v350 = and_r(v206, v349);
											v351 = bic_r(v206, v349);
											v352 = any(&v350);
											if v352 {
												v361 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v362 = cat_w(v361, R([vdupq_n_u32(0); 2]));
												v366 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v361, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v370 = cne_r(and_r(ge64(v362, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v371 = bic_r(v350, v370);
												v372 = bsl_w(v371, v366, splat64(18446744073709551615u64 as u64));
												v373 = mul64(v39, v362);
												v375 = lo::<2, 4>(shr64(v373, (6u64 as u32) % 64));
												v377 = and_r((lo::<2, 4>(v373)), splat(63u32 as u32));
												v379 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v375.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v382 = lda_u64(add64(a0, cat_w(v379, R([vdupq_n_u32(0); 2]))), v350);
												v386 = lda_u64(add64(a0, cat_w(add_r(v379, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v389 = shrv64(v382, and_r(lo::<2, 4>(cat_w(and_r(v377, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v390 = shl64(v386, (1u64 as u32) % 64);
												v396 = and_r(orr_r(v389, shlv64(v390, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v377), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v372);
												v397 = add_r(a1, splat(56u32 as u32));
												v400 = lda_u32(add64(a0, cat_w(v397, R([vdupq_n_u32(0); 2]))), v350);
												v402 = v400;
												v403 = and_r(v397, splat(v81 as u32));
												v405 = add_r(v403, mul_r(v402, splat(8u32 as u32)));
												v406 = mul64(v396, v47);
												v408 = lo::<2, 4>(shr64(v406, (6u64 as u32) % 64));
												v410 = and_r((lo::<2, 4>(v406)), splat(63u32 as u32));
												v412 = add_r(v405, R(core::array::from_fn(|r| vshlq_u32(v408.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v415 = lda_u64(add64(a0, cat_w(v412, R([vdupq_n_u32(0); 2]))), v350);
												v419 = lda_u64(add64(a0, cat_w(add_r(v412, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v422 = shrv64(v415, and_r(lo::<2, 4>(cat_w(and_r(v410, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v423 = shl64(v419, (1u64 as u32) % 64);
												v431 = bsl_w(v350, add64(v51, and_r(orr_r(v422, shlv64(v423, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v410), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
												v434 = v431;
												break 'b38;
											} else {
												v434 = splat64(0u64 as u64);
												break 'b38;
											}
										}
										'b43: {
											v435 = any(&v351);
											if v435 {
												v440 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v441 = cat_w(v440, R([vdupq_n_u32(0); 2]));
												v445 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v440, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v449 = cne_r(and_r(ge64(v441, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v450 = bic_r(v351, v449);
												v451 = bsl_w(v450, v445, splat64(18446744073709551615u64 as u64));
												v455 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v456 = cat_w(v455, R([vdupq_n_u32(0); 2]));
												v457 = add_r(a1, splat(56u32 as u32));
												v460 = lda_u32(add64(a0, cat_w(v457, R([vdupq_n_u32(0); 2]))), v351);
												v462 = v460;
												v463 = and_r(v457, splat(v81 as u32));
												v465 = add_r(v463, mul_r(v462, splat(8u32 as u32)));
												v470 = shl64(add64(shr64(add64(mul64(v456, v47), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v471 = shr64(v39, (7u64 as u32) % 64);
												v472 = mul64(v471, v47);
												v474 = lo::<2, 4>(shr64(v472, (6u64 as u32) % 64));
												v476 = and_r((lo::<2, 4>(v472)), splat(63u32 as u32));
												v478 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v474.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v481 = lda_u64(add64(a0, cat_w(v478, R([vdupq_n_u32(0); 2]))), v351);
												v485 = lda_u64(add64(a0, cat_w(add_r(v478, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v488 = shrv64(v481, and_r(lo::<2, 4>(cat_w(and_r(v476, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v489 = shl64(v485, (1u64 as u32) % 64);
												v495 = and_r(orr_r(v488, shlv64(v489, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v476), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61);
												v497 = add64(v470, mul64(v471, v441));
												v499 = lo::<2, 4>(shr64(v497, (6u64 as u32) % 64));
												v501 = and_r((lo::<2, 4>(v497)), splat(63u32 as u32));
												v503 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v499.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v506 = lda_u64(add64(a0, cat_w(v503, R([vdupq_n_u32(0); 2]))), v351);
												v510 = lda_u64(add64(a0, cat_w(add_r(v503, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v513 = shrv64(v506, and_r(lo::<2, 4>(cat_w(and_r(v501, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v514 = shl64(v510, (1u64 as u32) % 64);
												v520 = and_r(orr_r(v513, shlv64(v514, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v501), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v451);
												v521 = and_r(v520, splat64(127u64 as u64));
												v522 = shr64(v520, (7u64 as u32) % 64);
												v525 = add64(v522, mul64(and_r(v39, splat64(127u64 as u64)), v521));
												v530 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v521)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v534 = cne_r(and_r(ge64(v521, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v535 = bic_r(v351, v534);
												v536 = bsl_w(v535, v530, splat64(18446744073709551615u64 as u64));
												v538 = lo::<2, 4>(shr64(v525, (6u64 as u32) % 64));
												v540 = and_r((lo::<2, 4>(v525)), splat(63u32 as u32));
												v542 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v538.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v545 = lda_u64(add64(a0, cat_w(v542, R([vdupq_n_u32(0); 2]))), v351);
												v549 = lda_u64(add64(a0, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v552 = shrv64(v545, and_r(lo::<2, 4>(cat_w(and_r(v540, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v553 = shl64(v549, (1u64 as u32) % 64);
												v559 = and_r(orr_r(v552, shlv64(v553, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v540), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v536);
												v562 = bsl_w(v351, add64(add64(v51, v495), v559), v434);
												v565 = v562;
												break 'b43;
											} else {
												v565 = v434;
												break 'b43;
											}
										}
										v566 = bsl_w(v206, v565, v249);
										v355 = v566;
										break 'b36;
									} else {
										v355 = v249;
										break 'b36;
									}
								}
								v356 = bsl_w(v131, v355, v166);
								v210 = v356;
								break 'b22;
							} else {
								v210 = v166;
								break 'b22;
							}
						}
						v211 = bsl_w(v91, v210, v123);
						v135 = v211;
						break 'b13;
					} else {
						v135 = v123;
						break 'b13;
					}
				}
				v136 = bsl_w(v67, v135, v68);
				v73 = v136;
				break 'b5;
			} else {
				v73 = v68;
				break 'b5;
			}
		} else {
			v71 = iad459fdf1b96b1f2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v33, a1, a2);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `consolidate_encwords_items`'s chunk of every lane.
pub(super) unsafe fn ide5507fc79d81c72(cx: Cx) {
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
	i6eecf04140abd719(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_row`, called.
pub(super) unsafe fn ide70ebd4d6529e8a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `keys_of`, called.
pub(super) unsafe fn ide87f680501247a0(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v34: R<2>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v72: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v77: bool;
	let mut v132: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v79: R<2>;
	let mut v121: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v172: bool;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v117: R<2>;
	let mut v167: R<2>;
	let mut v183: R<4>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v174: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v213: R<4>;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v229: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v224: R<2>;
	let mut v251: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v242: R<4>;
	let mut v260: R<4>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v279: R<2>;
	v4 = k;
	v19 = fla(cx.fp as u64 + 6912, 216);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(v30, v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
							v66 = add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
							v67 = (words2(v30)[first(&v57)] as u32);
							v68 = i8d13937e45f0f3db(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v57, v61, v67, v66);
							v69 = ceq_r(v68, v24);
							(v74, v75, v76) = (v57, splat(0u32 as u32), v69);
							'l11: loop {
								'b24: {
									v77 = any(&v74);
									if v77 {
										v99 = and_r(clt_r(v75, v68), v76);
										v100 = and_r(v74, v99);
										v101 = any(&v100);
										if v101 {
											v104 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
											v107 = add64(v62, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v111 = lda_u32(add64(v107, mul64(cat_w(v75, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v100);
											v113 = bsl_r(v100, ceq_r(v111, v75), v76);
											if v101 {
												v117 = bsl_r(v100, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v100, v117, v113);
												continue 'l11;
											} else {
												v79 = v113;
												break 'b24;
											}
										} else {
											v79 = v76;
											break 'b24;
										}
									} else {
										v79 = v76;
										break 'b24;
									}
								}
								v81 = bsl_r(v57, orr_r(v31, v79), v31);
								v82 = add64(v19, splat64(36u64 as u64));
								v83 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v82, mul64(cat_w(v83, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v88 = add64(v19, splat64(16u64 as u64));
								v89 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v57, add_r(v89, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v88, mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, v68);
								v72 = v81;
								break 'b12;
							}
						} else {
							v72 = v31;
							break 'b12;
						}
					}
					if v45 {
						v121 = bsl_r(v44, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31) = (v44, v121, v72);
						continue 'l1;
					} else {
						v34 = v72;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 2])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v130, v131) = (v39, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v132 = any(&v130);
						if v132 {
							v150 = clt_r(v131, v24);
							v151 = and_r(v130, v150);
							v152 = any(&v151);
							if v152 {
								v155 = add64(v19, splat64(56u64 as u64));
								v156 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v159 = add64(v155, mul64(cat_w(v156, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v159, mul64(cat_w(v131, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v151, v131);
								if v152 {
									v167 = bsl_r(v151, add_r(v131, splat(1u32 as u32)), v131);
									(v130, v131) = (v151, v167);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v134 = add64(v19, splat64(36u64 as u64));
					v135 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v134, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v140 = add64(v19, splat64(16u64 as u64));
					v141 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v39, add_r(v141, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v140, mul64(cat_w(v141, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v126 = fla(cx.fp as u64 + 6916, 216);
		v127 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u32(v4, v127, |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v170, v171) = (v4, splat(0u32 as u32));
		'l21: loop {
			'b36: {
				v172 = any(&v170);
				if v172 {
					v178 = clt_r(v171, v27);
					v179 = and_r(v170, v178);
					v180 = any(&v179);
					if v180 {
						'b40: {
							v183 = lda_u64(v21, v179);
							v188 = lda_u32(add64(v183, cat_w(add_r(splat(64u32 as u32), mul_r(v171, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v179);
							v191 = ceq_r(and_r(v188, splat(1u32 as u32)), splat(0u32 as u32));
							v192 = and_r(v179, v191);
							v193 = bic_r(v179, v192);
							v194 = any(&v193);
							if v194 {
								v197 = add64(v19, splat64(36u64 as u64));
								v198 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v197, mul64(cat_w(v198, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v193, v188);
								v203 = add64(v19, splat64(16u64 as u64));
								v204 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v207 = add64(v203, mul64(cat_w(v204, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								v208 = lda_u64(v21, v193);
								v209 = add64(v19, splat64(56u64 as u64));
								v210 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v213 = add64(v209, mul64(cat_w(v210, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								v214 = (words2(v171)[first(&v193)] as u32);
								v215 = i8d13937e45f0f3db(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v193, v208, v214, v213);
								sta_u32(v207, v193, v215);
								v217 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v193, add_r(v217, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v180 {
							v224 = bsl_r(v179, add_r(v171, splat(1u32 as u32)), v171);
							(v170, v171) = (v179, v224);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v174 = fla(cx.fp as u64 + 6924, 216);
			{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v227, v228) = (v4, splat(0u32 as u32));
			'l39: loop {
				'b47: {
					v229 = any(&v227);
					if v229 {
						v246 = clt_r(v228, v27);
						v247 = and_r(v227, v246);
						v248 = any(&v247);
						if v248 {
							'b50: {
								v251 = lda_u64(v21, v247);
								v253 = lda_u32(add64(v251, splat64(12u64 as u64)), v247);
								v254 = cne_r(v253, splat(0u32 as u32));
								v255 = v254;
								v256 = and_r(v247, v255);
								v257 = any(&v256);
								if v257 {
									v260 = lda_u64(v21, v256);
									v265 = lda_u32(add64(v260, cat_w(add_r(splat(64u32 as u32), mul_r(v228, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v256);
									v267 = bsl_r(v256, ceq_r(v265, splat(32u32 as u32)), v254);
									v270 = v267;
									break 'b50;
								} else {
									v270 = v254;
									break 'b50;
								}
							}
							v271 = v270;
							v272 = bic_r(v247, v271);
							v273 = bsl_r(v272, splat(0u32 as u32), splat(1u32 as u32));
							v274 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
							{ let i = words2(iota(0)); stj_u32(v247, add_r(v274, v273), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v248 {
								v279 = bsl_r(v247, add_r(v228, splat(1u32 as u32)), v228);
								(v227, v228) = (v247, v279);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v231 = fla(cx.fp as u64 + 6920, 216);
				v232 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
				v233 = lda_u64(v21, v4);
				v235 = lda_u32(add64(v233, splat64(12u64 as u64)), v4);
				v237 = ceq_r(v235, splat(3u32 as u32));
				v238 = bic_r(v4, v237);
				{ let i = words2(iota(0)); stj_u32(v4, add_r(v232, bsl_r(v238, splat(0u32 as u32), v24)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v242 = fla(cx.fp as u64 + 15872, 216);
				cpy(at((cx.fp as u64 + 15872), iota(0), 216), at((cx.fp as u64 + 6912), iota(0), 216), &v4, 216);
				return ;
			}
		}
	}
}

/// `phase_ixhash`, called.
pub(super) unsafe fn ide897143068e07be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64 + 3584);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v18 as u64) as *mut u8, 480); }
		v20 = (cx.fp as u64 + 3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(splat(v21 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 20224, 480);
			cpy(at((cx.fp as u64 + 20224), iota(0), 480), [(v18 as u64); 8], &v30, 480);
			v35 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, splat64(a0 as u64), v33, v22);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(splat(v50 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 2]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ld_u32((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = i4dd67855acb76804(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	{ let i = words2(v24); stj_u64(v1, v64, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `delta_tab`, called.
pub(super) unsafe fn ideb17078baaa5355(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	v0 = k;
	v24 = (cx.fp as u64 + 5632);
	(((v24 as u64)) as *mut u64).write_unaligned(a0);
	v26 = v24.wrapping_add(8u64);
	v27 = (cx.fp as u64 + 11264);
	i5afbc820de3b980c(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21);
	v29 = (cx.fp as u64 + 33280);
	{ let f = [(v29 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v27 as u64) as *mut u8, 168); }
	{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v26 as u64) as *mut u8, 168); }
	v32 = (cx.fp as u64 + 16896);
	{ let f = [(v24 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 176); }
	return ;
}

/// `intern_scan_items`'s chunk of every lane.
pub(super) unsafe fn idecd652e677a86c4(cx: Cx) {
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
	i43be1a49df526b05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_mask`, called.
#[inline]
pub(super) unsafe fn idee32e6508f82a50(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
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

/// `sk_sat_mul`, called.
pub(super) unsafe fn idf1897bb6670d604(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `enc_b`, called.
pub(super) unsafe fn idf2c4e8181212a3a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: bool) -> R<4> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v1 = k;
		v8 = (((a1 as u64)) as *const u32).read_unaligned();
		v10 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if a3 {
			v12 = (v8 == 0u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = a3;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v18 = i31c2c0ba3a7f0754(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, v10.wrapping_add(a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	return v21;
}

