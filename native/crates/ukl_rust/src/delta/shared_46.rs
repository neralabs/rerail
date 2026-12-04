//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn i64f55aff9bf5f344(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v56: i64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v105: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v135: u32;
	let mut v136: bool;
	let mut v150: R<2>;
	let mut v147: u32;
	let mut v148: bool;
	let mut v141: u32;
	let mut v142: bool;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v155: u32;
	let mut v157: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v167: u32;
	let mut v161: i32;
	let mut v163: R<2>;
	let mut v190: R<4>;
	let mut v194: R<4>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<4>;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<4>;
	let mut v225: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<4>;
	let mut v241: u64;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v382: R<4>;
	let mut v383: u32;
	let mut v384: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v351: R<4>;
	let mut v385: R<2>;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v402: u32;
	let mut v352: bool;
	let mut v406: bool;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v362: R<4>;
	let mut v413: R<4>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v476: R<4>;
	let mut v477: u32;
	let mut v478: R<4>;
	let mut v417: R<2>;
	let mut v420: R<4>;
	let mut v423: R<2>;
	let mut v426: R<4>;
	let mut v379: R<2>;
	let mut v479: R<2>;
	let mut v480: u32;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v486: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<4>;
	let mut v496: u32;
	let mut v434: u32;
	let mut v436: u64;
	let mut v438: u32;
	let mut v440: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v463: u64;
	let mut v506: R<4>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v445: u32;
	let mut v450: u32;
	let mut v452: u64;
	let mut v456: u32;
	let mut v458: u64;
	let mut v459: i64;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v513: R<2>;
	let mut v516: R<4>;
	let mut v519: R<2>;
	let mut v522: R<4>;
	let mut v468: u64;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v575: u32;
	let mut v580: R<4>;
	let mut v581: R<2>;
	let mut v530: u32;
	let mut v532: u64;
	let mut v534: u32;
	let mut v536: u64;
	let mut v469: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v559: u64;
	let mut v541: u32;
	let mut v546: u32;
	let mut v548: u64;
	let mut v552: u32;
	let mut v554: u64;
	let mut v555: i64;
	let mut v564: u64;
	let mut v565: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v45 = 0u32;
		v56 = 0i64;
		v59 = 0u64;
		v62 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v68 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v72 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v68 >= v72)) {
				return;
			} else {
				v77 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v82 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v77 >= v82)) {
					return;
				} else {
					v86 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v91 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v86 >= v91)) {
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
	v96 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v97 = iota(cx.lid0);
	v98 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v99 = (cx.fp as u64 + 16896);
	v100 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v102 = (cx.fp as u64 + 79872);
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v100 as u64) as *mut u8, 176); }
	{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v99 as u64) as *mut u8, 176); }
	v105 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v96);
	if ((v105 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v109 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v105);
			v113 = v12.wrapping_add((((v105.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v116 = v13.wrapping_add(((v105.wrapping_mul(v64) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = v15.wrapping_add(v122);
			v124 = v16.wrapping_add(v122);
			v125 = v96.wrapping_sub(v109);
			v127 = ceq_r(v97, splat(0u32 as u32));
			v128 = any(&v127);
			if v128 {
				'b17: {
					v130 = v43.wrapping_add(0u64);
					v135 = (((v123.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v136 = (v125 >= v135);
					if v136 {
						v150 = splat(if v136 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v147 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v148 = (v147 != 0u32);
							if v148 {
								v159 = splat(if v148 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v155 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v127, splat(if ((v155 != 0u32)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
								v159 = v157;
								break 'b24;
							}
						}
						v161 = (words2(and_r(v159, splat(1)))[first(&v127)] as i32);
						v163 = bsl_r(v127, splat(if ((v161 != 0)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v150 = v163;
						break 'b17;
					}
				}
				'b27: {
					v151 = (words2(v150)[first(&v127)] != 0);
					if v151 {
						v167 = 1u32;
						break 'b27;
					} else {
						v167 = 0u32;
						break 'b27;
					}
				}
				(((v130 as u64)) as *mut u32).write_unaligned(v167);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v141 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v142 = (v141 != 0u32);
		if v142 {
			return;
		} else {
			'b28: {
				v171 = fla(cx.fp as u64 + 29184, 208);
				v172 = fla(cx.fp as u64 + 35840, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v113, v116, false);
				v174 = fla(cx.fp as u64 + 82432, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 82432), iota(0), 208), &v10, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v10, 208);
				v177 = fla(cx.fp as u64 + 42496, 64);
				v178 = v113.wrapping_add(4u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v179);
				v181 = fla(cx.fp as u64 + 29388, 208);
				v182 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v183 = fla(cx.fp as u64 + 44544, 64);
				v185 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
				v186 = bic_r(v10, v185);
				v187 = any(&v186);
				if v187 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v180 as u64), v182);
					v190 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v10, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v180, v182);
					v194 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v10, 64);
				v198 = (((v178 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v198);
				v200 = fla(cx.fp as u64 + 46848, 104);
				v202 = (((v113.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v202);
				v204 = fla(cx.fp as u64 + 62976, 64);
				cpy(at((cx.fp as u64 + 62976), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v10, 64);
				v206 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v208 = lda_u32(add64(v206, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v209 = fla(cx.fp as u64 + 50176, 104);
				v211 = splat(if ((v203 == v203)) { u32::MAX } else { 0 });
				v212 = bic_r(v10, v211);
				v213 = (l64(v171)[first(&v10)] as u64);
				v215 = eq64(v171, splat64(v213 as u64));
				v216 = bic_r(v10, v215);
				v217 = orr_r(v212, v216);
				v218 = any(&v217);
				if v218 {
					ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v203 as u64), v171, v208);
					v221 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v10, 104);
					break 'b31;
				} else {
					ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v203, v213, v208);
					v225 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v10, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v10, 104);
				v229 = fla(cx.fp as u64 + 53504, 280);
				v231 = splat(if ((v199 == v199)) { u32::MAX } else { 0 });
				v232 = bic_r(v10, v231);
				v233 = orr_r(v216, v232);
				v234 = any(&v233);
				if v234 {
					i3418241173b1f436(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v171, splat64(v199 as u64));
					v237 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v10, 280);
					break 'b34;
				} else {
					ifedb31f3161a479b(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v213, v199);
					v241 = (cx.fp as u64 + 87040);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), [(v241 as u64); 8], &v10, 280);
					break 'b34;
				}
			}
			v244 = fla(cx.fp as u64 + 63232, 104);
			cpy(at((cx.fp as u64 + 63232), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v10, 104);
			v246 = fla(cx.fp as u64 + 66560, 280);
			cpy(at((cx.fp as u64 + 66560), iota(0), 280), at((cx.fp as u64 + 53504), iota(0), 280), &v10, 280);
			(v249, v250, v251) = (v10, splat(v125 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v252 = any(&v249);
					if v252 {
						v267 = add64(v246, splat64(12u64 as u64));
						v269 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v270 = add64(v267, v269);
						v271 = lda_u32(v270, v249);
						v273 = add64(add64(v246, splat64(24u64 as u64)), v269);
						v274 = lda_u32(v273, v249);
						v277 = cge_r(v250, mul_r(v271, v274));
						v278 = and_r(v249, v277);
						v279 = any(&v278);
						if v279 {
							v282 = lda_u32(v270, v278);
							v283 = lda_u32(v273, v278);
							v286 = bsl_r(v278, sub_r(v250, mul_r(v282, v283)), v250);
							v288 = bsl_r(v278, add_r(v251, splat(1u32 as u32)), v251);
							(v249, v250, v251) = (v278, v286, v288);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v254 = add64(v246, splat64(24u64 as u64));
					v256 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v257 = add64(v254, v256);
					v258 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v259 = { let w0 = words2(v250); let w1 = words2(v258); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v260 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v261 = { let w0 = words2(v250); let w1 = words2(v260); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v263 = ceq_r(v251, splat(0u32 as u32));
					v264 = bic_r(v10, v263);
					v265 = any(&v263);
					if v265 {
						v292 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v263, add64(v246, splat64(40u64 as u64)));
						v295 = v292;
						break 'b43;
					} else {
						v295 = splat(v45 as u32);
						break 'b43;
					}
				}
				'b46: {
					v296 = any(&v264);
					if v296 {
						v299 = lda_u32(add64(v246, v256), v264);
						v301 = add_r(add_r(v299, splat(40u32 as u32)), splat(0u32 as u32));
						v304 = ld_u32((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v264, v301), 1);
						v305 = bsl_r(v264, v304, v295);
						v308 = v305;
						break 'b46;
					} else {
						v308 = v295;
						break 'b46;
					}
				}
				v310 = mul_r(add_r(v261, splat(1u32 as u32)), splat(1024u32 as u32));
				v312 = clt_r(v310, v308);
				v313 = bic_r(v10, v312);
				v314 = bsl_r(v313, v308, v310);
				v315 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v317 = add_r(mul_r(v261, splat(1024u32 as u32)), v97);
				(v319, v320, v321, v322, v323, v324, v325) = (v10, v317, splat64(v56 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v56 as u64), splat64(v315 as u64), splat64(v56 as u64));
				'l47: loop {
					'b52: {
						v326 = any(&v319);
						if v326 {
							v336 = clt_r(v320, v314);
							v337 = and_r(v319, v336);
							v338 = any(&v337);
							if v338 {
								'b56: {
									v341 = and_r(v337, v263);
									v342 = bic_r(v337, v263);
									v343 = any(&v341);
									if v343 {
										v347 = i7c6238b9c4656a69(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v341, add64(v246, splat64(40u64 as u64)), v320, v259);
										v348 = bsl_w(v341, v347, v321);
										v351 = v348;
										break 'b56;
									} else {
										v351 = v321;
										break 'b56;
									}
								}
								'b63: {
									v352 = any(&v342);
									if v352 {
										v355 = lda_u32(add64(v246, v256), v342);
										v357 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v342, splat64(v199 as u64), add_r(v355, splat(40u32 as u32)), v320, v259);
										v359 = bsl_w(v342, v357, v351);
										v362 = v359;
										break 'b63;
									} else {
										v362 = v351;
										break 'b63;
									}
								}
								v364 = lt64s(v362, v322);
								v365 = and_r(v337, v364);
								v366 = bic_r(v337, v364);
								v368 = bsl_w(v366, v322, bsl_w(v365, v362, v323));
								v369 = bsl_w(v337, v368, v322);
								v371 = lt64s(v324, v362);
								v372 = and_r(v337, v371);
								v373 = bic_r(v337, v371);
								v375 = bsl_w(v373, v324, bsl_w(v372, v362, v325));
								v376 = bsl_w(v337, v375, v324);
								if v338 {
									v379 = bsl_r(v337, add_r(v320, splat(v98 as u32)), v320);
									(v319, v320, v321, v322, v323, v324, v325) = (v337, v379, v362, v369, v368, v376, v375);
									continue 'l47;
								} else {
									(v328, v329) = (v369, v376);
									break 'b52;
								}
							} else {
								(v328, v329) = (v322, v324);
								break 'b52;
							}
						} else {
							(v328, v329) = (v322, v324);
							break 'b52;
						}
					}
					v330 = v328;
					v331 = and_r(v97, splat(7));
					v332 = R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32(-3))));
					v333 = v98.checked_div(8u32).unwrap_or(0);
					(v382, v383, v384) = (v330, 1u32, splat64(v59 as u64));
					'l55: loop {
						v385 = lo::<2, 4>(v382);
						v386 = (v383 & 7u32);
						v387 = { let v = words2(v385); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v390 = { let v = words2((lo::<2, 4>(shr64(v382, (32u64 as u32) % 64)))); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v392 = shl64(cat_w(v390, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v394 = orr_r(v392, cat_w(v387, R([vdupq_n_u32(0); 2])));
						v395 = v382;
						v398 = lt64s(v395, v394);
						v399 = bic_r(v10, v398);
						v401 = bsl_w(v399, v394, bsl_w(v398, v382, v384));
						v402 = v383.wrapping_shl(1u32 as u32);
						if ((v402 < 8u32)) {
							(v382, v383, v384) = (v401, v402, v401);
							continue 'l55;
						} else {
							'b64: {
								v406 = (v333 <= 1u32);
								if v406 {
									v413 = v401;
									break 'b64;
								} else {
									'b70: {
										v410 = ceq_r(v331, splat(0u32 as u32));
										v411 = any(&v410);
										if v411 {
											v417 = mul_r(splat(2u32 as u32), v332);
											v420 = add64(splat64(v44 as u64), mul64(cat_w(v417, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v417); stj_u32(v410, (lo::<2, 4>(v401)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v423 = add_r(v417, splat(1u32 as u32));
											v426 = add64(splat64(v44 as u64), mul64(cat_w(v423, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v423); stj_u32(v410, (lo::<2, 4>(shr64(v401, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v434 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v436 = ((v434 as u64)).wrapping_shl(32u64 as u32);
										v438 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v440 = (v436 | ((v438 as u64)));
										if ((1u32 < v333)) {
											(v443, v444) = (v440, 1u32);
											'l77: loop {
												'b87: {
													v445 = 2u32.wrapping_mul(v444);
													v450 = (((v44.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v452 = ((v450 as u64)).wrapping_shl(32u64 as u32);
													v456 = (((v44.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v458 = (v452 | ((v456 as u64)));
													v459 = (v443 as i64);
													if ((v459 < ((v458 as i64)))) {
														v468 = v443;
														break 'b87;
													} else {
														v468 = v458;
														break 'b87;
													}
												}
												v469 = v444.wrapping_add(1u32);
												if ((v469 < v333)) {
													(v443, v444) = (v468, v469);
													continue 'l77;
												} else {
													v463 = v468;
													break 'b78;
												}
											}
										} else {
											v463 = v440;
											break 'b78;
										}
									}
									v413 = splat64(v463 as u64);
									break 'b64;
								}
							}
							v414 = v413;
							v415 = v329;
							(v476, v477, v478) = (v415, 1u32, splat64(v59 as u64));
							'l69: loop {
								v479 = lo::<2, 4>(v476);
								v480 = (v477 & 7u32);
								v481 = { let v = words2(v479); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v484 = { let v = words2((lo::<2, 4>(shr64(v476, (32u64 as u32) % 64)))); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v486 = shl64(cat_w(v484, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v488 = orr_r(v486, cat_w(v481, R([vdupq_n_u32(0); 2])));
								v489 = v476;
								v492 = lt64s(v489, v488);
								v493 = bic_r(v10, v492);
								v495 = bsl_w(v493, v476, bsl_w(v492, v488, v478));
								v496 = v477.wrapping_shl(1u32 as u32);
								if ((v496 < 8u32)) {
									(v476, v477, v478) = (v495, v496, v495);
									continue 'l69;
								} else {
									'b79: {
										if v406 {
											v506 = v495;
											break 'b79;
										} else {
											'b86: {
												v503 = ceq_r(v331, splat(0u32 as u32));
												v504 = any(&v503);
												if v504 {
													v513 = mul_r(splat(2u32 as u32), v332);
													v516 = add64(splat64(v44 as u64), mul64(cat_w(v513, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v513); stj_u32(v503, (lo::<2, 4>(v495)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v519 = add_r(v513, splat(1u32 as u32));
													v522 = add64(splat64(v44 as u64), mul64(cat_w(v519, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v519); stj_u32(v503, (lo::<2, 4>(shr64(v495, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v530 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v532 = ((v530 as u64)).wrapping_shl(32u64 as u32);
												v534 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v536 = (v532 | ((v534 as u64)));
												if ((1u32 < v333)) {
													(v539, v540) = (v536, 1u32);
													'l92: loop {
														'b96: {
															v541 = 2u32.wrapping_mul(v540);
															v546 = (((v44.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v548 = ((v546 as u64)).wrapping_shl(32u64 as u32);
															v552 = (((v44.wrapping_add((((v541 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v554 = (v548 | ((v552 as u64)));
															v555 = (v539 as i64);
															if ((v555 < ((v554 as i64)))) {
																v564 = v554;
																break 'b96;
															} else {
																v564 = v539;
																break 'b96;
															}
														}
														v565 = v540.wrapping_add(1u32);
														if ((v565 < v333)) {
															(v539, v540) = (v564, v565);
															continue 'l92;
														} else {
															v559 = v564;
															break 'b93;
														}
													}
												} else {
													v559 = v536;
													break 'b93;
												}
											}
											v506 = splat64(v559 as u64);
											break 'b79;
										}
									}
									v507 = v506;
									v509 = cne_r(v97, splat(0u32 as u32));
									v510 = bic_r(v10, v509);
									v511 = any(&v510);
									if v511 {
										v572 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v573 = fla(cx.fp as u64 + 63248, 104);
										v574 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v575 = 16u32.wrapping_mul(v125);
										sta_u64(add64(v572, cat_w(add_r(v574, splat(v575 as u32)), R([vdupq_n_u32(0); 2]))), v510, v414);
										v580 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v581 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v580, cat_w(add_r(add_r(v581, splat(v575 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v510, v507);
										return;
									} else {
										return;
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

/// `atom_is`, called.
pub(super) unsafe fn i650e56036094eb9e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v68: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v93: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v97: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a2)[first(&v2)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
				v29 = add_r(v28, splat(88u32 as u32));
				v32 = and_r(v29, splat(((!0u32)) as u32));
				v33 = lda_u64(a0, v2);
				v36 = lda_u32(add64(v33, cat_w(v29, R([vdupq_n_u32(0); 2]))), v2);
				v39 = add_r(v32, mul_r(v36, splat((1i64 as i32) as u32)));
				v41 = ceq_r(a1, splat(0u32 as u32));
				v42 = bic_r(v2, v41);
				v43 = any(&v42);
				if v43 {
					v50 = i46562e8ded361914(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v42, a0, sub_r(a1, splat(1u32 as u32)));
					v51 = bsl_r(v42, v50, splat(0u32 as u32));
					v54 = v51;
					break 'b6;
				} else {
					v54 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v55 = i46562e8ded361914(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
			v56 = fla(cx.fp as u64 + 2304, 4);
			v58 = lda_u32(add64(a2, splat64(8u64 as u64)), v2);
			{ let i = words2(iota(0)); stj_u32(v2, v58, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v61, v62, v63, v64, v65) = (v2, splat(v10 as u32), v54, splat(if v15 { u32::MAX } else { 0 }), v6);
			'l7: loop {
				'b12: {
					v66 = any(&v61);
					if v66 {
						v75 = fla(cx.fp as u64 + 2560, 4);
						v76 = ifdf8edc913ba02d7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a2, v56, v75);
						v77 = bsl_r(v61, v76, v62);
						v78 = cne_r(v76, splat(0u32 as u32));
						v81 = and_r(v78, cne_r(v77, splat(4294967295u32 as u32)));
						v82 = and_r(v61, v81);
						v83 = any(&v82);
						if v83 {
							(v88, v89, v90, v91, v92) = (v82, splat(0u32 as u32), v63, v64, v65);
							'l13: loop {
								'b18: {
									v93 = any(&v88);
									if v93 {
										v100 = clt_r(v89, v77);
										v101 = and_r(v88, v100);
										v102 = any(&v101);
										if v102 {
											v105 = cge_r(v90, v55);
											v106 = v105;
											v107 = bic_r(v101, v106);
											v108 = lda_u64(a0, v107);
											v112 = lda_u8(add64(v108, cat_w(add_r(v39, v90), R([vdupq_n_u32(0); 2]))), v107);
											v113 = v112;
											v114 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2560)) as *const u32).add(4 * r))));
											v120 = orr_r(v105, cne_r(v113, and_r(R(core::array::from_fn(|r| vshlq_u32(v114.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v89).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32))));
											v121 = and_r(v101, v120);
											v122 = bsl_r(v121, splat(if false { u32::MAX } else { 0 }), v91);
											v123 = orr_r(v92, v121);
											v124 = bic_r(v101, v123);
											v125 = any(&v124);
											if v125 {
												v129 = bsl_r(v124, add_r(v89, splat(1u32 as u32)), v89);
												v131 = bsl_r(v124, add_r(v90, splat(1u32 as u32)), v90);
												(v88, v89, v90, v91, v92) = (v124, v129, v131, v122, v123);
												continue 'l13;
											} else {
												(v95, v96) = (v123, v122);
												break 'b18;
											}
										} else {
											(v95, v96) = (v92, v91);
											break 'b18;
										}
									} else {
										(v95, v96) = (v92, v91);
										break 'b18;
									}
								}
								v97 = bic_r(v82, v95);
								(v61, v62, v63, v64, v65) = (v97, v77, v90, v96, v95);
								continue 'l7;
							}
						} else {
							v68 = v77;
							break 'b12;
						}
					} else {
						v68 = v62;
						break 'b12;
					}
				}
				v69 = bic_r(v2, v65);
				v70 = ceq_r(v68, splat(0u32 as u32));
				v73 = bsl_r(v69, and_r(v70, ceq_r(v63, v55)), v64);
				v47 = v73;
				break 'b5;
			}
		} else {
			v45 = ic8409d7afd3256a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, v20);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `src_get`, called.
pub(super) unsafe fn i652db88a58bc945d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v6: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v31: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b3: {
		v1 = k;
		v6 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v9, a1, a2);
			v31 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7680, 80);
				v17 = fla(cx.fp as u64 + 7168, 4);
				v18 = fla(cx.fp as u64 + 7424, 1);
				v19 = fla(cx.fp as u64 + 10240, 80);
				v20 = (l64(v17)[first(&v1)] as u64);
				v22 = eq64(v17, splat64(v20 as u64));
				v23 = bic_r(v1, v22);
				v24 = (l64(v18)[first(&v1)] as u64);
				v26 = eq64(v18, splat64(v24 as u64));
				v27 = bic_r(v1, v26);
				v28 = orr_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					idd281001645048e1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, splat64(a0 as u64), splat(a1 as u32), v17, v18);
					v34 = fla(cx.fp as u64 + 29184, 80);
					cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v1, 80);
					break 'b6;
				} else {
					i7fd60bae6b4ea9a7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, a1, v20, v24);
					v38 = fla(cx.fp as u64 + 29184, 80);
					cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v1, 80);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v1, 80);
				v42 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = bic_r(v1, v43);
				v46 = any(&v44);
				if v46 {
					v48 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
					v49 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, a0, v11, v48, a2);
					v52 = v49;
					break 'b9;
				} else {
					v52 = splat64(v6 as u64);
					break 'b9;
				}
			}
			v53 = any(&v45);
			if v53 {
				v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
				v56 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v45, v16, v55, splat(a2 as u32));
				v57 = bsl_w(v45, v56, v52);
				v31 = v57;
				break 'b3;
			} else {
				v31 = v52;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `wave_join_count_items_inner`, called.
pub(super) unsafe fn i654cb21b3ebf0914(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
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
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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

/// `wave_gate_pick_inner`, called.
pub(super) unsafe fn i655b29b704ef5478(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v120: u32;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v133: u64;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v151: R<2>;
	v7 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 40960);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v7, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v7, v99);
		v101 = bic_r(v7, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 48);
				v115 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v54, v115);
				v118 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v120 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v121 = fla(cx.fp as u64 + 21504, 48);
				v123 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v124 = bic_r(v101, v123);
				v125 = any(&v124);
				if v125 {
					i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, splat64(v116 as u64), splat64(0u64 as u64), 2u32, v118, v120);
					v129 = fla(cx.fp as u64 + 27136, 48);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 27136), iota(0), 48), &v101, 48);
					break 'b13;
				} else {
					i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, v116, 0u64, 2u32, v118, v120);
					v133 = (cx.fp as u64 + 27136);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v133 as u64); 8], &v101, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 21504), iota(0), 48), &v101, 48);
			v137 = if5100fc521565f3a(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v113, v82);
			v139 = ceq_r(v137, R([vdupq_n_u32(0); 2]));
			v140 = and_r(v101, v139);
			v141 = orr_r(v100, v140);
			v142 = bic_r(v101, v141);
			v143 = any(&v142);
			if v143 {
				v146 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v142, v54, v146);
				v149 = { let b = bits(&v142); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v147.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v149));
				{ let i = words2(v151); stj_u32(v142, v82, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_rows_put`, called.
pub(super) unsafe fn i6586bd1b54651b82(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v56: bool;
	let mut v66: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			'b8: {
				v21 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v25 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v27 = and_r(clt_r(a2, v21), splat(1));
				v34 = cne_r(and_r(and_r(v27, and_r(clt_r(splat(a3 as u32), v25), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
				v35 = and_r(v3, v34);
				v36 = bic_r(v3, v34);
				v37 = any(&v35);
				if v37 {
					'b9: {
						v43 = ia9f6d1a3993440b7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, a0, a1, a2, a3);
						v44 = bsl_r(v35, v43, splat(0u32 as u32));
						v45 = i75a3edfa48821c2b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, a0, a1, a3);
						v49 = cne_r(and_r(ceq_r(v45, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v50 = and_r(v35, v49);
						v51 = bic_r(v35, v49);
						v52 = any(&v50);
						if v52 {
							v58 = lo::<2, 4>(a4);
							v59 = cat_w(v44, R([vdupq_n_u32(0); 2]));
							ic25a25f3f5cba659(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v50, a0, v59, cat_w(v58, R([vdupq_n_u32(0); 2])));
							v62 = bsl_r(v50, splat(1u32 as u32), splat(0u32 as u32));
							v65 = v62;
							break 'b9;
						} else {
							v65 = splat(0u32 as u32);
							break 'b9;
						}
					}
					'b14: {
						v66 = any(&v51);
						if v66 {
							i6e7f31996fd3a8e0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v51, a0, cat_w(v44, R([vdupq_n_u32(0); 2])), a4);
							v70 = bsl_r(v51, splat(1u32 as u32), v65);
							v73 = v70;
							break 'b14;
						} else {
							v73 = v65;
							break 'b14;
						}
					}
					v74 = bsl_r(v35, v73, splat(0u32 as u32));
					v55 = v74;
					break 'b8;
				} else {
					v55 = splat(0u32 as u32);
					break 'b8;
				}
			}
			v56 = any(&v36);
			if v56 {
				v78 = i08bf3ee5a4cdef51(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v36, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), 1u32);
				v79 = bsl_r(v36, splat(0u32 as u32), v55);
				v41 = v79;
				break 'b5;
			} else {
				v41 = v55;
				break 'b5;
			}
		} else {
			v39 = i23dfe68ff4a6ff33(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3, a4);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `merge_segments_inner`, called.
pub(super) unsafe fn i65ae8c9e9868995d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 55296);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words2(v54)[first(&v58)] as u32);
				v64 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v124, v125, false);
					v127 = fla(cx.fp as u64 + 57856, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v119, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v119, 64);
				v153 = lda_u32(v131, v119);
				v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v153);
				i90b35f0b91e1ec13(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v122, v130, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i58b7b31fd9b4a9b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `replace_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i663110008f5affd3(cx: Cx) {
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
	iab3abd0e579f97a8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `one_level`, called.
pub(super) unsafe fn i66362894c49490cd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v73: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v67: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v106: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v99: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v150: R<2>;
	let mut v156: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v169: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v175: bool;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v177: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v15 = false;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a1 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v31 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v32 = v31.wrapping_sub(1u32);
	v34 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), a2));
	v37 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v3, v34), 1);
	v38 = add_r(a2, splat(1u32 as u32));
	v39 = i051497f9665e3d26(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v20, v32);
	(v41, v42) = (v3, a2);
	'l1: loop {
		'b6: {
			v43 = any(&v41);
			if v43 {
				'b7: {
					v45 = cgt_r(v42, splat(0u32 as u32));
					v46 = v45;
					v47 = and_r(v41, v46);
					v48 = any(&v47);
					if v48 {
						v53 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), sub_r(v42, splat(1u32 as u32))));
						v56 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v53), 1);
						v57 = iae509af30d0e179b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v47, a0, v39, v32, v56, v37);
						v58 = bsl_r(v47, v57, v45);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v45;
						break 'b7;
					}
				}
				v62 = v61;
				v63 = and_r(v41, v62);
				v64 = any(&v63);
				if v64 {
					v67 = bsl_r(v63, sub_r(v42, splat(1u32 as u32)), v42);
					(v41, v42) = (v63, v67);
					continue 'l1;
				} else {
					(v70, v71, v72) = (v3, v38, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v70, v71, v72) = (v3, v38, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v73 = any(&v70);
				if v73 {
					'b15: {
						v76 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v77 = bsl_r(v70, splat(v76 as u32), v72);
						v78 = clt_r(v71, v77);
						v79 = v78;
						v80 = and_r(v70, v79);
						v81 = any(&v80);
						if v81 {
							v85 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v71));
							v88 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v80, v85), 1);
							v89 = iae509af30d0e179b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v80, a0, v39, v32, v88, v37);
							v90 = bsl_r(v80, v89, v78);
							v93 = v90;
							break 'b15;
						} else {
							v93 = v78;
							break 'b15;
						}
					}
					v94 = v93;
					v95 = and_r(v70, v94);
					v96 = any(&v95);
					if v96 {
						v99 = bsl_r(v95, add_r(v71, splat(1u32 as u32)), v71);
						(v70, v71, v72) = (v95, v99, v77);
						continue 'l6;
					} else {
						(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v106 = any(&v102);
					if v106 {
						v114 = clt_r(v103, v71);
						v115 = and_r(v102, v114);
						v116 = any(&v115);
						if v116 {
							v119 = cne_r(v103, a2);
							v120 = v119;
							v121 = and_r(v115, v120);
							v123 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v103));
							v126 = ld_u32(base_on(&v121, 0u64.wrapping_add((v21 as u64))), ix_on(v121, v123), 1);
							v129 = and_r(v119, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v115, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v104);
							v132 = orr_r(v105, v130);
							v133 = bic_r(v115, v132);
							v134 = any(&v133);
							if v134 {
								v138 = bsl_r(v133, add_r(v103, splat(1u32 as u32)), v103);
								(v102, v103, v104, v105) = (v133, v138, v131, v132);
								continue 'l14;
							} else {
								(v108, v109) = (v132, v131);
								break 'b22;
							}
						} else {
							(v108, v109) = (v105, v104);
							break 'b22;
						}
					} else {
						(v108, v109) = (v105, v104);
						break 'b22;
					}
				}
				'b28: {
					v110 = bic_r(v3, v108);
					v111 = any(&v110);
					if v111 {
						v141 = fla(cx.fp as u64 + 10240, 352);
						v142 = fla(cx.fp as u64 + 21504, 352);
						i7c6b760bab5d6229(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, a0, v27, v29, v37, v39, v32);
						v144 = fla(cx.fp as u64 + 64000, 352);
						cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 64000), iota(0), 352), &v110, 352);
						cpy(at((cx.fp as u64 + 10240), iota(0), 352), at((cx.fp as u64 + 21504), iota(0), 352), &v110, 352);
						v147 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, v141);
						(v152, v153, v154, v155) = (v110, v147, v108, v109);
						'l27: loop {
							'b33: {
								v156 = any(&v152);
								if v156 {
									v164 = cne_r(v153, splat(4294967295u32 as u32));
									v165 = and_r(v152, v164);
									v166 = any(&v165);
									if v166 {
										v169 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v165, a0, v27, v153, v32);
										(v172, v173, v174) = (v165, v42, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v175 = any(&v172);
												if v175 {
													v187 = clt_r(v173, v71);
													v190 = and_r(v187, ceq_r(v174, R([vdupq_n_u32(0); 2])));
													v191 = and_r(v172, v190);
													v192 = any(&v191);
													if v192 {
														'b44: {
															v195 = mul_r(splat(4u32 as u32), v173);
															v196 = add_r(splat(v25 as u32), v195);
															v199 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v191, v196), 1);
															v200 = cne_r(v199, splat(1u32 as u32));
															v201 = v200;
															v202 = and_r(v191, v201);
															v203 = any(&v202);
															if v203 {
																v206 = add_r(splat(v23 as u32), v195);
																v209 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v202, v206), 1);
																v210 = i147cb616218c928f(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v202, a0, v209, v32);
																v212 = bsl_r(v202, eq64(v210, v169), v200);
																v215 = v212;
																break 'b44;
															} else {
																v215 = v200;
																break 'b44;
															}
														}
														v216 = bsl_r(v191, v215, v174);
														v217 = bic_r(v191, v154);
														v218 = any(&v217);
														if v218 {
															v221 = bsl_r(v217, add_r(v173, splat(1u32 as u32)), v173);
															(v172, v173, v174) = (v217, v221, v216);
															continue 'l34;
														} else {
															v177 = v216;
															break 'b39;
														}
													} else {
														v177 = v174;
														break 'b39;
													}
												} else {
													v177 = v174;
													break 'b39;
												}
											}
											v178 = bic_r(v165, v154);
											v180 = ceq_r(v177, R([vdupq_n_u32(0); 2]));
											v181 = and_r(v178, v180);
											v182 = bsl_r(v181, splat(if false { u32::MAX } else { 0 }), v155);
											v183 = orr_r(v154, v181);
											v184 = bic_r(v165, v183);
											v185 = any(&v184);
											if v185 {
												v224 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v184, v141);
												v225 = bsl_r(v184, v224, v153);
												(v152, v153, v154, v155) = (v184, v225, v183, v182);
												continue 'l27;
											} else {
												(v158, v159) = (v183, v182);
												break 'b33;
											}
										}
									} else {
										(v158, v159) = (v154, v155);
										break 'b33;
									}
								} else {
									(v158, v159) = (v154, v155);
									break 'b33;
								}
							}
							v160 = bic_r(v110, v158);
							v161 = bsl_r(v160, splat(if true { u32::MAX } else { 0 }), v159);
							v150 = v161;
							break 'b28;
						}
					} else {
						v150 = v109;
						break 'b28;
					}
				}
				return v150;
			}
		}
	}
}

/// `layer_kills_n`, called.
pub(super) unsafe fn i664a999e4de13eee(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i29b7045ec04d71fe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `wv_compare`, called.
pub(super) unsafe fn i666126ce3a9f4857(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_doc`, called.
pub(super) unsafe fn i66a3856a38b4b16c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a3);
		v16 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32))));
		v19 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
		v21 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v19)));
		v24 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32))));
		v27 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
		v30 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32))));
		v33 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v30), 1);
		v35 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v33)));
		v38 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32))));
		v41 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v38), 1);
		v44 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32))));
		v47 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v44), 1);
		v50 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32))));
		v53 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v50), 1);
		v55 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			i216f9b548e21fe5c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, splat64(a2 as u64));
			v74 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i520970b942a12144(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, a2);
			v78 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v81 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `src_rank`, called.
pub(super) unsafe fn i66ca1d2dedcf303c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = and_r(a2, splat(((!63u32)) as u32));
			v18 = add_r(v17, splat(64u32 as u32));
			v20 = clt_r(v18, a1);
			v21 = bic_r(v1, v20);
			v22 = bsl_r(v21, a1, v18);
			(v28, v29, v30, v31) = (v1, v17, splat(v7 as u32), v17);
			'l3: loop {
				v32 = any(&v28);
				if v32 {
					v35 = clt_r(v29, v22);
					v36 = and_r(v28, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = cne_r(v29, a2);
							v41 = v40;
							v42 = and_r(v36, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i7c384a2560ec96c9(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v42, a0, v29, a2);
								v47 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v46.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v48 = ceq_r(v46, splat((0i64 as i32) as u32));
								v52 = bsl_r(v42, orr_r(v47, and_r(v48, clt_r(v29, a2))), v40);
								v55 = v52;
								break 'b11;
							} else {
								v55 = v40;
								break 'b11;
							}
						}
						v56 = v55;
						v57 = and_r(v36, v56);
						v58 = bic_r(v36, v56);
						v60 = bsl_r(v58, splat(0u32 as u32), bsl_r(v57, splat(1u32 as u32), v30));
						v62 = bsl_r(v36, add_r(v31, v60), v31);
						if v37 {
							v65 = bsl_r(v36, add_r(v29, splat(1u32 as u32)), v29);
							(v28, v29, v30, v31) = (v36, v65, v60, v62);
							continue 'l3;
						} else {
							v26 = v62;
							break 'b4;
						}
					} else {
						v26 = v31;
						break 'b4;
					}
				} else {
					v26 = v31;
					break 'b4;
				}
			}
		} else {
			v24 = if42c65ce767d89a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `wave_gate_lowest`'s chunk of every lane.
pub(super) unsafe fn i66db9921f907754d(cx: Cx) {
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
	if3db36971786bd30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_doc`, called.
pub(super) unsafe fn i66f303ba4375c33f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v41: u64;
	let mut v47: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v75: R<4>;
	let mut v78: R<4>;
	'b3: {
		v0 = k;
		v13 = 8u32.wrapping_mul(a3);
		v19 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v19 as u32)));
		v27 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v35 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v33 as u32)));
		v41 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v47 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v53 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v55 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v53 as u32)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v58 = splat(if ((v21 == v21)) { u32::MAX } else { 0 });
		v59 = bic_r(v0, v58);
		v61 = splat(if ((v35 == v35)) { u32::MAX } else { 0 });
		v62 = bic_r(v0, v61);
		v63 = orr_r(v59, v62);
		v65 = splat(if ((v55 == v55)) { u32::MAX } else { 0 });
		v66 = bic_r(v0, v65);
		v67 = orr_r(v63, v66);
		v68 = any(&v67);
		if v68 {
			i216f9b548e21fe5c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, splat64(v21 as u64), splat64(v27 as u64), splat64(v35 as u64), splat64(v41 as u64), splat64(v47 as u64), splat64(v55 as u64), splat64(a2 as u64));
			v71 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			iadbe7eb81119f3ff(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a2);
			v75 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v78 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `delta_batch_in`'s chunk of every lane.
pub(super) unsafe fn i66fbf38f0a95d0bd(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0586aa4f98b03d5d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `wv_held_at`, called.
pub(super) unsafe fn i674019522ce21fec(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v89: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v107: R<4>;
	let mut v108: u32;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	'b5: {
		v2 = k;
		v18 = add_r(a8, splat(8u32 as u32));
		v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = ceq_r(a9, splat(4294967295u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 9472, 352);
				v29 = fla(cx.fp as u64 + 20736, 352);
				i2b693e42d052462c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v25, a0, a9);
				v31 = fla(cx.fp as u64 + 50688, 352);
				cpy(at((cx.fp as u64 + 20736), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v25, 352);
				cpy(at((cx.fp as u64 + 9472), iota(0), 352), at((cx.fp as u64 + 20736), iota(0), 352), &v25, 352);
				v34 = fla(cx.fp as u64 + 9772, 352);
				v36 = clt_r(v21, splat(2u32 as u32));
				v37 = bic_r(v25, v36);
				{ let i = words2(iota(0)); stj_u32(v25, bsl_r(v37, splat(2u32 as u32), v21), |j| (((cx.fp as u64 + 9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v40 = fla(cx.fp as u64 + 9752, 352);
				{ let i = words2(iota(0)); stj_u64(v25, splat64(16u64 as u64), |j| (((cx.fp as u64 + 9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v43 = cgt_r(v21, splat(0u32 as u32));
				v44 = and_r(v25, v43);
				v45 = any(&v44);
				if v45 {
					v50 = fla(cx.fp as u64 + 9736, 352);
					v51 = ic33d4342b503d0d8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
					{ let i = words2(iota(0)); stj_u64(v44, v51, |j| (((cx.fp as u64 + 9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v56 = cgt_r(v21, splat(1u32 as u32));
				v57 = and_r(v25, v56);
				v58 = any(&v57);
				if v58 {
					v60 = fla(cx.fp as u64 + 9744, 352);
					v61 = ic33d4342b503d0d8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v57, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
					{ let i = words2(iota(0)); stj_u64(v57, v61, |j| (((cx.fp as u64 + 9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v65 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v25, v28);
			(v67, v68, v69, v70) = (v25, v65, v24, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v71 = any(&v67);
					if v71 {
						v79 = cne_r(v68, splat(4294967295u32 as u32));
						v80 = and_r(v67, v79);
						v81 = any(&v80);
						if v81 {
							(v86, v87, v88) = (v80, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l16: loop {
								'b21: {
									v89 = any(&v86);
									if v89 {
										v102 = and_r(clt_r(v87, v21), v88);
										v103 = and_r(v86, v102);
										v104 = any(&v103);
										if v104 {
											v107 = icdab8386a358393f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, a0, a9, v68, v87);
											v108 = (words2(v87)[first(&v103)] as u32);
											v109 = i826b43006a407f4c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v108);
											v111 = bsl_r(v103, eq64(v107, v109), v88);
											v112 = bic_r(v103, v69);
											v113 = any(&v112);
											if v113 {
												v117 = bsl_r(v112, add_r(v87, splat(1u32 as u32)), v87);
												(v86, v87, v88) = (v112, v117, v111);
												continue 'l16;
											} else {
												v91 = v111;
												break 'b21;
											}
										} else {
											v91 = v88;
											break 'b21;
										}
									} else {
										v91 = v88;
										break 'b21;
									}
								}
								v92 = bic_r(v80, v69);
								v93 = v91;
								v94 = and_r(v92, v93);
								v95 = bsl_r(v94, v68, v70);
								v96 = orr_r(v69, v94);
								v97 = bic_r(v80, v96);
								v98 = any(&v97);
								if v98 {
									v120 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v97, v28);
									v121 = bsl_r(v97, v120, v68);
									(v67, v68, v69, v70) = (v97, v121, v96, v95);
									continue 'l10;
								} else {
									(v73, v74) = (v96, v95);
									break 'b15;
								}
							}
						} else {
							(v73, v74) = (v69, v70);
							break 'b15;
						}
					} else {
						(v73, v74) = (v69, v70);
						break 'b15;
					}
				}
				v75 = bic_r(v25, v73);
				v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
				v48 = v76;
				break 'b5;
			}
		} else {
			v48 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `work_of`, called.
pub(super) unsafe fn i6774239f4e266b63(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: u32;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 512, 64);
	v9 = (!63u32);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a0.wrapping_add(((((623u32 & v9)) as u64))) as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 520, 64);
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 524, 64);
	{ let i = words2(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 528, 64);
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla(cx.fp as u64 + 532, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla(cx.fp as u64 + 536, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64 + 536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla(cx.fp as u64 + 540, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64 + 540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla(cx.fp as u64 + 544, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64 + 544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla(cx.fp as u64 + 548, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64 + 548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla(cx.fp as u64 + 552, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64 + 552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla(cx.fp as u64 + 556, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64 + 556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla(cx.fp as u64 + 560, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64 + 560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla(cx.fp as u64 + 564, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64 + 564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla(cx.fp as u64 + 568, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64 + 568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla(cx.fp as u64 + 572, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64 + 572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla(cx.fp as u64 + 3072, 64);
	cpy(at((cx.fp as u64 + 3072), iota(0), 64), at((cx.fp as u64 + 512), iota(0), 64), &v1, 64);
	return ;
}

/// `chains_place_inner`, called.
pub(super) unsafe fn i67752f04a5a0d23d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<4>;
	let mut v142: u64;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<2>;
	v6 = k;
	v48 = (l64(a3)[first(&v6)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v6, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 52736);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words2(v60)[first(&v64)] as u32);
				v70 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(8u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v128 = fla(cx.fp as u64 + 19968, 208);
					v129 = fla(cx.fp as u64 + 26624, 208);
					v130 = (l64(v83)[first(&v125)] as u64);
					v132 = eq64(v83, splat64(v130 as u64));
					v133 = bic_r(v125, v132);
					v134 = any(&v133);
					if v134 {
						i143301b178990149(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v125, splat64(v54 as u64), v83);
						v138 = fla(cx.fp as u64 + 50176, 208);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 50176), iota(0), 208), &v125, 208);
						break 'b12;
					} else {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v125, v54, v130);
						v142 = (cx.fp as u64 + 50176);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v142 as u64); 8], &v125, 208);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v125, 208);
				v147 = lda_u32(add64(v77, splat64(40u64 as u64)), v125);
				v148 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v125, v54, v147);
				v150 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v96));
				v153 = lda_u32(add64(v148, cat_w(v150, R([vdupq_n_u32(0); 2]))), v125);
				v157 = lda_u32(add64(v148, cat_w(add_r(v150, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
				v159 = lda_u32(add64(v148, splat64(488u64 as u64)), v125);
				(v161, v162, v163) = (v125, splat(0u32 as u32), v124);
				'l13: loop {
					v164 = any(&v161);
					if v164 {
						v167 = clt_r(v162, v157);
						v168 = and_r(v161, v167);
						v169 = any(&v168);
						if v169 {
							'b20: {
								v177 = lda_u32(add64(v148, cat_w(add_r(v159, mul_r(splat(4u32 as u32), add_r(v153, v162))), R([vdupq_n_u32(0); 2]))), v168);
								v178 = (words2(v162)[first(&v168)] as u32);
								v179 = ia158c49c86b92e90(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v168, v128, v148, v96, v178, v177);
								v181 = cne_r(v179, splat(0u32 as u32));
								v182 = and_r(v168, v181);
								v183 = any(&v182);
								if v183 {
									sta_u32(add64(v148, cat_w(add_r(v150, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v182, v179);
									v190 = orr_r(v163, v182);
									v193 = v190;
									break 'b20;
								} else {
									v193 = v163;
									break 'b20;
								}
							}
							v194 = bic_r(v168, v193);
							v195 = any(&v194);
							if v195 {
								v198 = bsl_r(v194, add_r(v162, splat(1u32 as u32)), v162);
								(v161, v162, v163) = (v194, v198, v193);
								continue 'l13;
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
	} else {
		i02a33edb770ffe7a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn i67a5eb6a13692b27(cx: Cx) {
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
	ie5f25a0983c4772b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

