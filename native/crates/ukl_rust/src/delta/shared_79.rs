//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_pscan`'s chunk of every lane.
pub(super) unsafe fn ica4ecec03bce0a3b(cx: Cx) {
	let mut v13: R<2>;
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
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v132: u32;
	let mut v133: bool;
	let mut v147: R<2>;
	let mut v144: u32;
	let mut v145: bool;
	let mut v138: u32;
	let mut v139: bool;
	let mut v148: bool;
	let mut v156: R<2>;
	let mut v152: u32;
	let mut v154: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v164: u32;
	let mut v158: i32;
	let mut v160: R<2>;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v197: u32;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v201: u32;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: R<4>;
	let mut v210: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: u64;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v230: u64;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v235: u64;
	let mut v237: u32;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v267: u32;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: u32;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v275: R<4>;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v278: R<4>;
	let mut v320: R<2>;
	let mut v321: u32;
	let mut v322: R<2>;
	let mut v486: R<4>;
	let mut v487: u64;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v490: u32;
	let mut v496: R<4>;
	let mut v497: u64;
	let mut v501: u64;
	let mut v503: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: u32;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: u32;
	let mut v507: R<4>;
	let mut v509: R<4>;
	let mut v511: R<4>;
	let mut v512: u64;
	let mut v514: u32;
	let mut v517: u32;
	let mut v298: R<2>;
	let mut v300: R<4>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v305: u32;
	let mut v307: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v520: u32;
	let mut v521: R<4>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<4>;
	let mut v525: u64;
	let mut v545: u64;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v318: bool;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<4>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v537: R<4>;
	let mut v539: R<4>;
	let mut v540: R<4>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: u32;
	let mut v549: R<4>;
	let mut v550: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v567: R<4>;
	let mut v569: R<4>;
	let mut v571: R<2>;
	let mut v573: R<4>;
	let mut v574: u32;
	let mut v671: R<4>;
	let mut v672: u64;
	let mut v673: R<4>;
	let mut v674: R<2>;
	let mut v675: u32;
	let mut v679: u64;
	let mut v680: u64;
	let mut v682: R<4>;
	let mut v683: u64;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v453: R<4>;
	let mut v454: R<2>;
	let mut v455: u32;
	let mut v456: u32;
	let mut v457: u32;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v371: R<2>;
	let mut v372: u32;
	let mut v373: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v472: R<4>;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v477: R<4>;
	let mut v478: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: u32;
	let mut v582: R<2>;
	let mut v585: R<4>;
	let mut v588: R<2>;
	let mut v591: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v428: u32;
	let mut v403: R<4>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v412: R<4>;
	let mut v416: u32;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v419: u32;
	let mut v420: u32;
	let mut v600: u32;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v603: u64;
	let mut v628: R<4>;
	let mut v629: u64;
	let mut v630: R<4>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: u32;
	let mut v604: u32;
	let mut v609: u32;
	let mut v611: u64;
	let mut v615: u32;
	let mut v617: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v622: R<4>;
	let mut v623: R<4>;
	let mut v624: u64;
	let mut v625: u32;
	let mut v632: R<4>;
	let mut v636: R<4>;
	let mut v638: R<4>;
	let mut v640: R<4>;
	let mut v643: bool;
	let mut v439: u32;
	let mut v649: R<4>;
	let mut v650: R<2>;
	let mut v653: R<4>;
	let mut v654: u64;
	let mut v655: R<4>;
	let mut v660: R<4>;
	let mut v661: R<4>;
	let mut v662: u64;
	let mut v665: u64;
	let mut v666: u32;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 2]);
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as u64);
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v46 = (cx.tg as u64 + 0);
		v47 = (cx.tg as u64 + 528);
		v48 = 0u32;
		v57 = 0u64;
		v59 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v41 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v41.wrapping_add((((v42 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v41.wrapping_add((((v42.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v41.wrapping_add((((v42.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v94 = iota(cx.lid0);
	v95 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v96 = (cx.fp as u64 + 16896);
	v97 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v14, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40);
	v99 = (cx.fp as u64 + 71168);
	{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v97 as u64) as *mut u8, 176); }
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v96 as u64) as *mut u8, 176); }
	v102 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v19, v17, v93);
	if ((v102 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v106 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v19, v17, v102);
			v110 = v15.wrapping_add((((v102.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v113 = v16.wrapping_add(((v102.wrapping_mul(v61) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = v18.wrapping_add(v119);
			v121 = v19.wrapping_add(v119);
			v122 = v93.wrapping_sub(v106);
			v124 = ceq_r(v94, splat(0u32 as u32));
			v125 = any(&v124);
			if v125 {
				'b17: {
					v127 = v46.wrapping_add(0u64);
					v132 = (((v120.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = (v122 >= v132);
					if v133 {
						v147 = splat(if v133 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v144 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v145 = (v144 != 0u32);
							if v145 {
								v156 = splat(if v145 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v152 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v154 = bsl_r(v124, splat(if ((v152 != 0u32)) { u32::MAX } else { 0 }), splat(if v145 { u32::MAX } else { 0 }));
								v156 = v154;
								break 'b24;
							}
						}
						v158 = (words2(and_r(v156, splat(1)))[first(&v124)] as i32);
						v160 = bsl_r(v124, splat(if ((v158 != 0)) { u32::MAX } else { 0 }), splat(if v133 { u32::MAX } else { 0 }));
						v147 = v160;
						break 'b17;
					}
				}
				'b27: {
					v148 = (words2(v147)[first(&v124)] != 0);
					if v148 {
						v164 = 1u32;
						break 'b27;
					} else {
						v164 = 0u32;
						break 'b27;
					}
				}
				(((v127 as u64)) as *mut u32).write_unaligned(v164);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v138 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v139 = (v138 != 0u32);
		if v139 {
			return;
		} else {
			'b28: {
				v168 = fla(cx.fp as u64 + 29184, 208);
				v169 = fla(cx.fp as u64 + 35840, 208);
				i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v110, v113, false);
				v171 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v13, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v13, 208);
				v174 = fla(cx.fp as u64 + 42496, 64);
				v175 = v110.wrapping_add(4u64);
				v176 = (((v175 as u64)) as *const u32).read_unaligned();
				v177 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, splat(v176 as u32));
				v178 = fla(cx.fp as u64 + 29388, 208);
				v179 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v180 = (((cx.fp as u64 + 29388).wrapping_add(first(&v13) as u64 * 208)) as *const u32).read_unaligned();
				v181 = fla(cx.fp as u64 + 44544, 64);
				v182 = (l64(v177)[first(&v13)] as u64);
				v184 = eq64(v177, splat64(v182 as u64));
				v185 = bic_r(v13, v184);
				v186 = any(&v185);
				if v186 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v177, splat(v180 as u32));
					v189 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v13, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v182, splat(v180 as u32));
					v193 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v13, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v13, 64);
				v197 = (((v175 as u64)) as *const u32).read_unaligned();
				v198 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, splat(v197 as u32));
				v199 = fla(cx.fp as u64 + 46848, 104);
				v201 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v202 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, splat(v201 as u32));
				v203 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v13, 64);
				v205 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v206 = (((cx.fp as u64 + 54272).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v208 = (((v206.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v209 = fla(cx.fp as u64 + 50176, 104);
				v210 = (l64(v202)[first(&v13)] as u64);
				v212 = eq64(v202, splat64(v210 as u64));
				v213 = bic_r(v13, v212);
				v214 = (l64(v168)[first(&v13)] as u64);
				v216 = eq64(v168, splat64(v214 as u64));
				v217 = bic_r(v13, v216);
				v218 = orr_r(v213, v217);
				v219 = any(&v218);
				if v219 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v202, v168, splat(v208 as u32));
					v222 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v13, 104);
					break 'b31;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v210, v214, splat(v208 as u32));
					v226 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v13, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v13, 104);
				v230 = (l64(v198)[first(&v13)] as u64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v13, 64);
				v232 = fla(cx.fp as u64 + 59904, 64);
				cpy(at((cx.fp as u64 + 59904), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v13, 64);
				v234 = ld_u64(((cx.fp as u64 + 59904)) as *const u8, iota(0), 64);
				v235 = (((cx.fp as u64 + 59904).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v237 = (((v235.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v237)) {
					(v240, v241, v242, v243, v244, v245, v246) = (0u32, splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
					'l34: loop {
						'b49: {
							v247 = add_r(splat(v240 as u32), v94);
							v249 = clt_r(v247, splat(v237 as u32));
							v250 = bic_r(v13, v249);
							v251 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v252 = fla(cx.fp as u64 + 54324, 64);
							v253 = ld_u32(((cx.fp as u64 + 54324)) as *const u8, iota(0), 64);
							v254 = mul_r(splat(4u32 as u32), v247);
							v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 2]))), v249);
							v260 = bsl_r(v250, splat(0u32 as u32), bsl_r(v249, v258, v241));
							v261 = fla(cx.fp as u64 + 58880, 8);
							v262 = and_r(v94, splat(7));
							v263 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3))));
							v264 = v95.checked_div(8u32).unwrap_or(0);
							if ((v264 <= 1u32)) {
								v275 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(4 * r), v.0[r]); } }
								(v280, v281, v282) = (v260, 1u32, v242);
								'l40: loop {
									v283 = { let v = words2(v280); let l = words2(splat(v281 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v284 = iota(cx.lid0 % 32);
									v286 = cge_r(v284, splat(v281 as u32));
									v287 = bic_r(v13, v286);
									v289 = bsl_r(v287, v280, bsl_r(v286, v283, v282));
									v291 = cge_r(v262, splat(v281 as u32));
									v293 = bsl_r(v291, add_r(v280, v289), v280);
									v294 = v281.wrapping_shl(1u32 as u32);
									if ((v294 < 8u32)) {
										(v280, v281, v282) = (v293, v294, v289);
										continue 'l40;
									} else {
										v298 = { let v = words2(v293); let l = words2(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v298; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(4 * r), v.0[r]); } }
										v300 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v293, v260), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v303 = fla(cx.fp as u64 + 61700, 8);
										v304 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
										v305 = (((cx.fp as u64 + 61952).wrapping_add(first(&v13) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v305 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v307 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v13, 8);
										(v310, v311, v312, v313) = (v289, v243, v244, v245);
										break 'b49;
									}
								}
							} else {
								v278 = fla(cx.fp as u64 + 61952, 4);
								(v320, v321, v322) = (v260, 1u32, v243);
								'l41: loop {
									v323 = { let v = words2(v320); let l = words2(splat(v321 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v324 = iota(cx.lid0 % 32);
									v326 = cge_r(v324, splat(v321 as u32));
									v327 = bic_r(v13, v326);
									v329 = bsl_r(v327, v320, bsl_r(v326, v323, v322));
									v331 = cge_r(v262, splat(v321 as u32));
									v333 = bsl_r(v331, add_r(v320, v329), v320);
									v334 = v321.wrapping_shl(1u32 as u32);
									if ((v334 < 8u32)) {
										(v320, v321, v322) = (v333, v334, v329);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<2> = v333; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(4 * r), v.0[r]); } }
											v340 = ceq_r(v262, splat(7u32 as u32));
											v341 = any(&v340);
											if v341 {
												v345 = add64(splat64(v46 as u64), mul64(cat_w(v263, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v346 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
												{ let i = words2(v263); stj_u32(v340, v346, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v264 <= 8u32)) {
												v354 = clt_r(v262, splat(v264 as u32));
												v355 = bic_r(v13, v354);
												v359 = ld_u32(base_on(&v354, 0u64.wrapping_add((v46 as u64))), ix_on(v354, v262), 4);
												v361 = bsl_r(v355, splat(0u32 as u32), bsl_r(v354, v359, v244));
												(v371, v372, v373) = (v361, 1u32, v245);
												'l70: loop {
													v374 = { let v = words2(v371); let l = words2(splat(v372 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v376 = cge_r(v324, splat(v372 as u32));
													v377 = bic_r(v13, v376);
													v379 = bsl_r(v377, v371, bsl_r(v376, v374, v373));
													v381 = cge_r(v262, splat(v372 as u32));
													v383 = bsl_r(v381, add_r(v371, v379), v371);
													v384 = v372.wrapping_shl(1u32 as u32);
													if ((v384 < 8u32)) {
														(v371, v372, v373) = (v383, v384, v379);
														continue 'l70;
													} else {
														v388 = fla(cx.fp as u64 + 61696, 8);
														v389 = sub_r(v383, v361);
														v391 = { let v = words2(v389); let l = words2(and_r(v263, splat(7u32 as u32))); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v392 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v391, v392), v260), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v396 = fla(cx.fp as u64 + 61700, 8);
														v397 = { let v = words2(v383); let l = words2(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v397, |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v364, v365) = (v361, v379);
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v125 {
														'b84: {
															if v125 {
																if ((0u32 < v264)) {
																	(v419, v420) = (0u32, 0u32);
																	'l87: loop {
																		v423 = v46.wrapping_add((((v419 as u64)).wrapping_mul(4u64)));
																		v424 = (((v423 as u64)) as *const u32).read_unaligned();
																		(((v423 as u64)) as *mut u32).write_unaligned(v420);
																		v426 = v420.wrapping_add(v424);
																		if v125 {
																			v439 = v419.wrapping_add(1u32);
																			if v125 {
																				if ((v439 < v264)) {
																					(v419, v420) = (v439, v426);
																					continue 'l87;
																				} else {
																					v428 = v426;
																					break 'b84;
																				}
																			} else {
																				v428 = v426;
																				break 'b84;
																			}
																		} else {
																			v428 = v426;
																			break 'b84;
																		}
																	}
																} else {
																	v428 = 0u32;
																	break 'b84;
																}
															} else {
																v428 = 0u32;
																break 'b84;
															}
														}
														(((v46.wrapping_add((((v264 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v428);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v403 = fla(cx.fp as u64 + 61696, 8);
												v407 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v263, 4);
												v408 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v407, v408), v260), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v412 = fla(cx.fp as u64 + 61700, 8);
												v416 = (((v46.wrapping_add((((v264 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v416 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v364, v365) = (v244, v245);
												break 'b81;
											}
										}
										v367 = fla(cx.fp as u64 + 61696, 8);
										v368 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v13, 8);
										(v310, v311, v312, v313) = (v242, v329, v364, v365);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v314 = fla(cx.fp as u64 + 62976, 8);
							v315 = fla(cx.fp as u64 + 59136, 8);
							cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 62976), iota(0), 8), &v13, 8);
							cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v13, 8);
							v318 = any(&v249);
							if v318 {
								'b67: {
									v448 = cne_r(v260, splat(0u32 as u32));
									v449 = and_r(v249, v448);
									v450 = any(&v449);
									if v450 {
										v460 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
										v461 = fla(cx.fp as u64 + 54328, 64);
										v462 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
										v463 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
										sta_u32(add64(v460, cat_w(add_r(v462, mul_r(splat(4u32 as u32), add_r(splat(v246 as u32), v463))), R([vdupq_n_u32(0); 2]))), v449, v247);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v472 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v473 = fla(cx.fp as u64 + 54296, 64);
								v474 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
								v477 = add64(v472, cat_w(add_r(v474, v254), R([vdupq_n_u32(0); 2])));
								v478 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
								sta_u32(v477, v249, sub_r(add_r(add_r(splat(v246 as u32), v478), v260), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v453 = fla(cx.fp as u64 + 58884, 8);
						v454 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
						v455 = (((cx.fp as u64 + 58884).wrapping_add(first(&v13) as u64 * 8)) as *const u32).read_unaligned();
						v456 = v246.wrapping_add(v455);
						v457 = v240.wrapping_add(v95);
						if ((v457 < v237)) {
							(v240, v241, v242, v243, v244, v245, v246) = (v457, v260, v310, v311, v312, v313, v456);
							continue 'l34;
						} else {
							v267 = v456;
							break 'b35;
						}
					}
				} else {
					v267 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v269 = cne_r(v94, splat(0u32 as u32));
				v270 = bic_r(v13, v269);
				v271 = any(&v270);
				if v271 {
					v486 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v487 = (((cx.fp as u64 + 54272).wrapping_add(first(&v270) as u64 * 64)) as *const u64).read_unaligned();
					v488 = fla(cx.fp as u64 + 54328, 64);
					v489 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
					v490 = (((cx.fp as u64 + 54328).wrapping_add(first(&v270) as u64 * 64)) as *const u32).read_unaligned();
					(((v487.wrapping_add(((v490.wrapping_add(4u32.wrapping_mul(v267)) as u64))) as u64)) as *mut u32).write_unaligned(v237);
					v496 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v497 = (((cx.fp as u64 + 54272).wrapping_add(first(&v270) as u64 * 64)) as *const u64).read_unaligned();
					(((v497.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v267);
					v501 = (((v230.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v503 = i632c6b10c470f465(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v270, v230, v121, 1u32, splat(((v501 as u32)) as u32), v267);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v13, 64);
				v507 = fla(cx.fp as u64 + 56320, 104);
				cpy(at((cx.fp as u64 + 56320), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v13, 104);
				v509 = fla(cx.fp as u64 + 63488, 64);
				cpy(at((cx.fp as u64 + 63488), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v13, 64);
				v511 = ld_u64(((cx.fp as u64 + 63488)) as *const u8, iota(0), 64);
				v512 = (((cx.fp as u64 + 63488).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v514 = (((v512.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v517 = v514.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v517)) {
					(v520, v521, v522, v523, v524, v525) = (0u32, splat64(v57 as u64), splat(v48 as u32), splat(v48 as u32), splat64(v57 as u64), 0u64);
					'l52: loop {
						v526 = add_r(splat(v520 as u32), v94);
						v528 = clt_r(v526, splat(v517 as u32));
						v529 = bic_r(v13, v528);
						v530 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
						v531 = fla(cx.fp as u64 + 56332, 104);
						v532 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
						v533 = mul_r(splat(8u32 as u32), v526);
						v537 = lda_u64(add64(v530, cat_w(add_r(v532, v533), R([vdupq_n_u32(0); 2]))), v528);
						v539 = bsl_w(v529, splat64(0u64 as u64), bsl_w(v528, v537, v521));
						v540 = fla(cx.fp as u64 + 61696, 16);
						v541 = and_r(v94, splat(7));
						v542 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3))));
						v543 = v95.checked_div(8u32).unwrap_or(0);
						(v549, v550, v551, v552) = (v539, 1u32, v522, v523);
						'l57: loop {
							v553 = lo::<2, 4>(v549);
							v554 = { let v = words2(v553); let l = words2(splat(v550 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v555 = iota(cx.lid0 % 32);
							v557 = cge_r(v555, splat(v550 as u32));
							v558 = bic_r(v13, v557);
							v560 = bsl_r(v558, v553, bsl_r(v557, v554, v551));
							v562 = lo::<2, 4>(shr64(v549, (32u64 as u32) % 64));
							v563 = { let v = words2(v562); let l = words2(splat(v550 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v565 = bsl_r(v558, v562, bsl_r(v557, v563, v552));
							v567 = shl64(cat_w(v565, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
							v569 = orr_r(v567, cat_w(v560, R([vdupq_n_u32(0); 2])));
							v571 = cge_r(v541, splat(v550 as u32));
							v573 = bsl_w(v571, add64(v549, v569), v549);
							v574 = v550.wrapping_shl(1u32 as u32);
							if ((v574 < 8u32)) {
								(v549, v550, v551, v552) = (v573, v574, v560, v565);
								continue 'l57;
							} else {
								'b80: {
									v579 = ceq_r(v541, splat(7u32 as u32));
									v580 = any(&v579);
									if v580 {
										v582 = mul_r(splat(2u32 as u32), v542);
										v585 = add64(splat64(v47 as u64), mul64(cat_w(v582, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										{ let i = words2(v582); stj_u32(v579, (lo::<2, 4>(v573)), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v588 = add_r(v582, splat(1u32 as u32));
										v591 = add64(splat64(v47 as u64), mul64(cat_w(v588, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										{ let i = words2(v588); stj_u32(v579, (lo::<2, 4>(shr64(v573, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v543)) {
										(v600, v601, v602, v603) = (0u32, v524, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v604 = 2u32.wrapping_mul(v600);
											v609 = (((v47.wrapping_add((((v604.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v611 = ((v609 as u64)).wrapping_shl(32u64 as u32);
											v615 = (((v47.wrapping_add((((v604 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v617 = (v611 | ((v615 as u64)));
											v619 = clt_r(splat(v600 as u32), v542);
											v620 = bic_r(v13, v619);
											v622 = bsl_w(v620, splat64(0u64 as u64), bsl_w(v619, splat64(v617 as u64), v601));
											v623 = add64(v602, v622);
											v624 = v603.wrapping_add(v617);
											v625 = v600.wrapping_add(1u32);
											if ((v625 < v543)) {
												(v600, v601, v602, v603) = (v625, v622, v623, v624);
												continue 'l88;
											} else {
												(v628, v629, v630) = (v623, v624, v622);
												break 'b89;
											}
										}
									} else {
										(v628, v629, v630) = (splat64(0u64 as u64), 0u64, v524);
										break 'b89;
									}
								}
								'b98: {
									v632 = fla(cx.fp as u64 + 66048, 16);
									{ let i = words2(iota(0)); stjf_u64(sub64(add64(v628, v573), v539), |j| (((cx.fp as u64 + 66048)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v636 = fla(cx.fp as u64 + 66056, 16);
									{ let i = words2(iota(0)); stjf_u64(splat64(v629 as u64), |j| (((cx.fp as u64 + 66056)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v638 = fla(cx.fp as u64 + 66560, 16);
									cpy(at((cx.fp as u64 + 66560), iota(0), 16), at((cx.fp as u64 + 66048), iota(0), 16), &v13, 16);
									v640 = fla(cx.fp as u64 + 62208, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v13, 16);
									cpy(at((cx.fp as u64 + 61696), iota(0), 16), at((cx.fp as u64 + 62208), iota(0), 16), &v13, 16);
									v643 = any(&v528);
									if v643 {
										v649 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
										v650 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
										v653 = add64(v649, cat_w(add_r(v650, v533), R([vdupq_n_u32(0); 2])));
										v654 = (v525 as u64);
										v655 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 16);
										sta_u64(v653, v528, add64(splat64(v654 as u64), v655));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v660 = fla(cx.fp as u64 + 61704, 16);
								v661 = ld_u64(((cx.fp as u64 + 61704)) as *const u8, iota(0), 16);
								v662 = (((cx.fp as u64 + 61704).wrapping_add(first(&v13) as u64 * 16)) as *const u64).read_unaligned();
								v665 = ((((v525 as u64)).wrapping_add(v662)) as u64);
								v666 = v520.wrapping_add(v95);
								if ((v666 < v517)) {
									(v520, v521, v522, v523, v524, v525) = (v666, v539, v560, v565, v630, v665);
									continue 'l52;
								} else {
									v545 = v665;
									break 'b53;
								}
							}
						}
					}
				} else {
					v545 = 0u64;
					break 'b53;
				}
			}
			if v271 {
				v671 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
				v672 = (((cx.fp as u64 + 56320).wrapping_add(first(&v270) as u64 * 104)) as *const u64).read_unaligned();
				v673 = fla(cx.fp as u64 + 56332, 104);
				v674 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
				v675 = (((cx.fp as u64 + 56332).wrapping_add(first(&v270) as u64 * 104)) as *const u32).read_unaligned();
				v679 = v672.wrapping_add(((v675.wrapping_add(8u32.wrapping_mul(v517)) as u64)));
				v680 = (v545 as u64);
				(((v679 as u64)) as *mut u64).write_unaligned(v680);
				v682 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v683 = (((cx.fp as u64 + 54272).wrapping_add(first(&v270) as u64 * 64)) as *const u64).read_unaligned();
				(((v683.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v680);
				return;
			} else {
				return;
			}
		}
	}
}

/// `wave_head_clear_inner`, called.
pub(super) unsafe fn icabdd3157c5f6c6b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: R<4>;
	let mut v151: u32;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: R<4>;
	let mut v188: u32;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: R<4>;
	let mut v225: u32;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: R<4>;
	let mut v262: u32;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: R<4>;
	let mut v299: u32;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: R<4>;
	let mut v336: u32;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: R<4>;
	let mut v373: u32;
	let mut v374: R<4>;
	let mut v376: R<2>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: R<4>;
	let mut v410: u32;
	let mut v411: R<4>;
	let mut v413: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37376);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v131 as u32));
					v134 = lda_u32(add64(v132, splat64(320u64 as u64)), v111);
					v135 = add_r(splat(320u32 as u32), v134);
					v137 = lda_u32(add64(v132, splat64(616u64 as u64)), v111);
					v139 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v135, v137).0[r], vdupq_n_s32(-2))));
					v142 = v139;
					break 'b13;
				} else {
					v142 = splat(0u32 as u32);
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, v142);
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, splat(v149 as u32));
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, splat(v151 as u32));
					v154 = lda_u32(add64(v152, splat64(616u64 as u64)), v145);
					sta_u32(add64(v150, cat_w(add_r(v154, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v145, splat(0u32 as u32));
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v168 as u32));
					v171 = lda_u32(add64(v169, splat64(320u64 as u64)), v111);
					v172 = add_r(splat(320u32 as u32), v171);
					v174 = lda_u32(add64(v169, splat64(616u64 as u64)), v111);
					v176 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v172, v174).0[r], vdupq_n_s32(-2))));
					v179 = v176;
					break 'b19;
				} else {
					v179 = splat(0u32 as u32);
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, v179);
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, splat(v186 as u32));
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, splat(v188 as u32));
					v191 = lda_u32(add64(v189, splat64(616u64 as u64)), v182);
					sta_u32(add64(v187, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v182, splat(0u32 as u32));
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v205 as u32));
					v208 = lda_u32(add64(v206, splat64(320u64 as u64)), v111);
					v209 = add_r(splat(320u32 as u32), v208);
					v211 = lda_u32(add64(v206, splat64(616u64 as u64)), v111);
					v213 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v209, v211).0[r], vdupq_n_s32(-2))));
					v216 = v213;
					break 'b25;
				} else {
					v216 = splat(0u32 as u32);
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, v216);
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, splat(v223 as u32));
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, splat(v225 as u32));
					v228 = lda_u32(add64(v226, splat64(616u64 as u64)), v219);
					sta_u32(add64(v224, cat_w(add_r(v228, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v219, splat(0u32 as u32));
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v242 as u32));
					v245 = lda_u32(add64(v243, splat64(320u64 as u64)), v111);
					v246 = add_r(splat(320u32 as u32), v245);
					v248 = lda_u32(add64(v243, splat64(616u64 as u64)), v111);
					v250 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v246, v248).0[r], vdupq_n_s32(-2))));
					v253 = v250;
					break 'b31;
				} else {
					v253 = splat(0u32 as u32);
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, v253);
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, splat(v260 as u32));
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, splat(v262 as u32));
					v265 = lda_u32(add64(v263, splat64(616u64 as u64)), v256);
					sta_u32(add64(v261, cat_w(add_r(v265, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v256, splat(0u32 as u32));
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v279 as u32));
					v282 = lda_u32(add64(v280, splat64(320u64 as u64)), v111);
					v283 = add_r(splat(320u32 as u32), v282);
					v285 = lda_u32(add64(v280, splat64(616u64 as u64)), v111);
					v287 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v283, v285).0[r], vdupq_n_s32(-2))));
					v290 = v287;
					break 'b37;
				} else {
					v290 = splat(0u32 as u32);
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, v290);
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, splat(v297 as u32));
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, splat(v299 as u32));
					v302 = lda_u32(add64(v300, splat64(616u64 as u64)), v293);
					sta_u32(add64(v298, cat_w(add_r(v302, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v293, splat(0u32 as u32));
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v316 as u32));
					v319 = lda_u32(add64(v317, splat64(320u64 as u64)), v111);
					v320 = add_r(splat(320u32 as u32), v319);
					v322 = lda_u32(add64(v317, splat64(616u64 as u64)), v111);
					v324 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v320, v322).0[r], vdupq_n_s32(-2))));
					v327 = v324;
					break 'b43;
				} else {
					v327 = splat(0u32 as u32);
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, v327);
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, splat(v334 as u32));
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, splat(v336 as u32));
					v339 = lda_u32(add64(v337, splat64(616u64 as u64)), v330);
					sta_u32(add64(v335, cat_w(add_r(v339, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v330, splat(0u32 as u32));
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v353 as u32));
					v356 = lda_u32(add64(v354, splat64(320u64 as u64)), v111);
					v357 = add_r(splat(320u32 as u32), v356);
					v359 = lda_u32(add64(v354, splat64(616u64 as u64)), v111);
					v361 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v357, v359).0[r], vdupq_n_s32(-2))));
					v364 = v361;
					break 'b49;
				} else {
					v364 = splat(0u32 as u32);
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, v364);
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, splat(v371 as u32));
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, splat(v373 as u32));
					v376 = lda_u32(add64(v374, splat64(616u64 as u64)), v367);
					sta_u32(add64(v372, cat_w(add_r(v376, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v367, splat(0u32 as u32));
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v390 as u32));
					v393 = lda_u32(add64(v391, splat64(320u64 as u64)), v111);
					v394 = add_r(splat(320u32 as u32), v393);
					v396 = lda_u32(add64(v391, splat64(616u64 as u64)), v111);
					v398 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v394, v396).0[r], vdupq_n_s32(-2))));
					v401 = v398;
					break 'b55;
				} else {
					v401 = splat(0u32 as u32);
					break 'b55;
				}
			}
			v403 = clt_r(v92, v401);
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, splat(v408 as u32));
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, splat(v410 as u32));
				v413 = lda_u32(add64(v411, splat64(616u64 as u64)), v404);
				sta_u32(add64(v409, cat_w(add_r(v413, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 2]))), v404, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
pub(super) unsafe fn icad637b0b08e939f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 55296);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words2(v55)[first(&v59)] as u32);
				v65 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v125, v126, true);
					v128 = fla(cx.fp as u64 + 57856, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v120, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v120, 64);
				v154 = lda_u32(v132, v120);
				v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v154);
				v156 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v157 = fla(cx.fp as u64 + 33296, 64);
				v158 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
				v159 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v160 = i9af40d8047c200eb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v123, v159, v91);
				sta_u32(add64(v156, cat_w(add_r(v158, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 2]))), v120, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		if5144f66098e5f08(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_clear`'s chunk of every lane.
pub(super) unsafe fn icb11e878dded0d4b(cx: Cx) {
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
	icabdd3157c5f6c6b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_pscan_items_n`, called.
pub(super) unsafe fn icb17d0ecb859fe05(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v2)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v22, v20);
			v33 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
	v37 = (((v16 as u64)) as *const u32).read_unaligned();
	v38 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v37 as u32));
	v39 = fla(cx.fp as u64 + 25600, 64);
	cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v41 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
	v45 = cne_r(v43, splat(0u32 as u32));
	v46 = bic_r(v2, v45);
	return bsl_r(v46, splat(1u32 as u32), splat(0u32 as u32));
}

/// `sk_vput`, called.
pub(super) unsafe fn icb40a9030cd3c6f8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v13: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v36: R<4>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v10); stj_u8(v22, and_r(lo::<2, 4>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v13); stj_u8(v2, and_r(lo::<2, 4>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `wv_xwalk`, called.
pub(super) unsafe fn icb5e01f11180d034(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v319: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v338: bool;
	let mut v390: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v363: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v463: R<4>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v180: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v474: bool;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v387: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v543: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v579: R<2>;
	let mut v619: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v644: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v601: R<2>;
	let mut v658: bool;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v673: R<4>;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v768: bool;
	let mut v684: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: bool;
	let mut v689: R<2>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v709: R<4>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v726: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v813: R<2>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v835: R<2>;
	let mut v758: R<2>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v39), 1);
		v43 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v2, v45);
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v50 = add_r(a1, splat(12u32 as u32));
				v52 = add64(splat64(v34 as u64), cat_w(v50, R([vdupq_n_u32(0); 2])));
				v53 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v47, v50), 1);
				v57 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v58 = and_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					'b11: {
						v64 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v58, v50), 1);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = v36.wrapping_add(324u64);
						v68 = (((v67 as u64)) as *const u32).read_unaligned();
						v75 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v68.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v77 = i730123cf34e672bc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, a0, v43, v66, splat(((v75 as i32)) as u32));
						v78 = a0.wrapping_add(208u64);
						v79 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, v32, v78, v43);
						v81 = ceq_r(v77, splat(4294967295u32 as u32));
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							'b14: {
								v93 = cne_r(v79, splat(4294967295u32 as u32));
								v94 = and_r(v82, v93);
								v95 = bic_r(v82, v93);
								v96 = any(&v94);
								if v96 {
									v104 = ie40e226ab8667441(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, a0, a1, v79, a2, a3, a4, splat(0u32 as u32));
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v11 as u32);
									break 'b14;
								}
							}
							v109 = bsl_r(v82, bsl_r(v95, splat(0u32 as u32), v107), splat(0u32 as u32));
							v110 = orr_r(v46, v82);
							(v99, v100) = (v110, v109);
							break 'b11;
						} else {
							(v99, v100) = (v46, splat(0u32 as u32));
							break 'b11;
						}
					}
					v101 = bic_r(v58, v99);
					v102 = any(&v101);
					if v102 {
						v112 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v101, v50), 1);
						v115 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v119 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
						v122 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v101, v119), 1);
						v125 = and_r(v115, ceq_r(v122, splat(4294967295u32 as u32)));
						v126 = and_r(v101, v125);
						v127 = bsl_r(v126, splat(0u32 as u32), v100);
						v128 = orr_r(v99, v126);
						v129 = bic_r(v101, v128);
						v130 = any(&v129);
						if v130 {
							'b29: {
								v133 = v115;
								v134 = and_r(v129, v133);
								v135 = bic_r(v129, v133);
								v136 = any(&v134);
								if v136 {
									v139 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v11 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v32, v78, v43);
								v145 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v129, v50), 1);
								v148 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v149 = v148;
								v150 = and_r(v129, v149);
								v151 = any(&v150);
								if v151 {
									v153 = (((v67 as u64)) as *const u32).read_unaligned();
									v160 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v163 = bsl_r(v150, splat(if ((((v160 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v148);
									v166 = v163;
									break 'b41;
								} else {
									v166 = v148;
									break 'b41;
								}
							}
							v167 = fla(cx.fp as u64 + 11520, 352);
							v168 = fla(cx.fp as u64 + 22784, 352);
							i51ed8a1352e35d01(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla(cx.fp as u64 + 68096, 352);
							cpy(at((cx.fp as u64 + 22784), iota(0), 352), at((cx.fp as u64 + 68096), iota(0), 352), &v129, 352);
							cpy(at((cx.fp as u64 + 11520), iota(0), 352), at((cx.fp as u64 + 22784), iota(0), 352), &v129, 352);
							v173 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v167);
							(v175, v176, v177, v178, v179) = (v129, v173, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b64: {
									v180 = any(&v175);
									if v180 {
										v189 = cne_r(v176, splat(4294967295u32 as u32));
										v190 = and_r(v175, v189);
										v191 = any(&v190);
										if v191 {
											'b78: {
												v194 = and_r(v190, v133);
												v195 = any(&v194);
												if v195 {
													'b84: {
														v198 = cge_r(v176, v143);
														v199 = v198;
														v200 = bic_r(v194, v199);
														v201 = any(&v200);
														if v201 {
															v211 = i57bdd5af96a2a92c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v200, a0, v122, v176);
															v213 = bsl_r(v200, ceq_r(v211, R([vdupq_n_u32(0); 2])), v198);
															v216 = v213;
															break 'b84;
														} else {
															v216 = v198;
															break 'b84;
														}
													}
													v217 = bsl_r(v194, v216, v115);
													v204 = v217;
													break 'b78;
												} else {
													v204 = v115;
													break 'b78;
												}
											}
											'b95: {
												v205 = v204;
												v206 = and_r(v190, v205);
												v207 = bic_r(v190, v206);
												v208 = bic_r(v207, v177);
												v209 = any(&v208);
												if v209 {
													v219 = i3937ed6a2c8eecaf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v208, a0, a1, v43, v77, v176);
													v221 = ceq_r(v219, R([vdupq_n_u32(0); 2]));
													v222 = and_r(v208, v221);
													v223 = orr_r(v206, v222);
													v224 = bic_r(v208, v223);
													v225 = bic_r(v224, v177);
													v226 = any(&v225);
													if v226 {
														'b112: {
															v235 = cne_r(v144, splat(4294967295u32 as u32));
															v236 = v235;
															v237 = and_r(v225, v236);
															v238 = any(&v237);
															if v238 {
																v241 = i3938456552d9e2ec(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v237, a0, v32, v78, v43, v144, v77, v176, v166);
																v243 = bsl_r(v237, ceq_r(v241, R([vdupq_n_u32(0); 2])), v235);
																v246 = v243;
																break 'b112;
															} else {
																v246 = v235;
																break 'b112;
															}
														}
														v247 = v246;
														v248 = and_r(v225, v247);
														v249 = orr_r(v223, v248);
														v250 = bic_r(v225, v249);
														v251 = bic_r(v250, v177);
														v252 = any(&v251);
														if v252 {
															v254 = i20201091fd284982(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v251, splat64(a0 as u64), a1, v176, splat((1i64 as i32) as u32), splat64(a3 as u64), a4, v178);
															v255 = bsl_r(v251, v254, v178);
															if a2 {
																v258 = bsl_r(v251, v254, v179);
																v259 = orr_r(v177, v251);
																(v229, v230, v231) = (v259, v255, v258);
																break 'b95;
															} else {
																(v229, v230, v231) = (v177, v255, v179);
																break 'b95;
															}
														} else {
															(v229, v230, v231) = (v177, v178, v179);
															break 'b95;
														}
													} else {
														(v229, v230, v231) = (v177, v178, v179);
														break 'b95;
													}
												} else {
													(v229, v230, v231) = (v177, v178, v179);
													break 'b95;
												}
											}
											v232 = bic_r(v190, v229);
											v233 = any(&v232);
											if v233 {
												v262 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v232, v167);
												v263 = bsl_r(v232, v262, v176);
												(v175, v176, v177, v178, v179) = (v232, v263, v229, v230, v231);
												continue 'l47;
											} else {
												(v182, v183, v184) = (v229, v230, v231);
												break 'b64;
											}
										} else {
											(v182, v183, v184) = (v177, v178, v179);
											break 'b64;
										}
									} else {
										(v182, v183, v184) = (v177, v178, v179);
										break 'b64;
									}
								}
								v185 = bic_r(v129, v182);
								v186 = any(&v185);
								if v186 {
									'b87: {
										v267 = cne_r(v144, splat(4294967295u32 as u32));
										v268 = and_r(v185, v267);
										v269 = bic_r(v185, v267);
										v270 = any(&v268);
										if v270 {
											v273 = ie40e226ab8667441(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v268, a0, a1, v144, a2, a3, a4, v183);
											v276 = v273;
											break 'b87;
										} else {
											v276 = splat(v11 as u32);
											break 'b87;
										}
									}
									v278 = bsl_r(v185, bsl_r(v269, v183, v276), v184);
									v279 = orr_r(v182, v185);
									(v86, v87, v88) = (v279, v278, v183);
									break 'b8;
								} else {
									(v86, v87, v88) = (v182, v184, v183);
									break 'b8;
								}
							}
						} else {
							(v86, v87, v88) = (v128, v127, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v86, v87, v88) = (v99, v100, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v86, v87, v88) = (v46, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v89 = bic_r(v47, v86);
			v90 = any(&v89);
			if v90 {
				'b23: {
					v281 = a0.wrapping_add(208u64);
					v282 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v89, v32, v281, v43);
					v284 = cne_r(v282, splat(4294967295u32 as u32));
					v285 = and_r(v89, v284);
					v286 = any(&v285);
					if v286 {
						v289 = fla(cx.fp as u64 + 35328, 48);
						cpy(at((cx.fp as u64 + 35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v291 = fla(cx.fp as u64 + 35336, 48);
						v292 = ld_u64(((cx.fp as u64 + 35336)) as *const u8, iota(0), 48);
						v294 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v282));
						v297 = lda_u32(add64(v292, cat_w(v294, R([vdupq_n_u32(0); 2]))), v285);
						cpy(at((cx.fp as u64 + 35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v299 = ld_u64(((cx.fp as u64 + 35336)) as *const u8, iota(0), 48);
						v303 = lda_u32(add64(v299, cat_w(add_r(v294, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v285);
						v305 = cge_r(v297, v303);
						v306 = and_r(v285, v305);
						v307 = bsl_r(v306, splat(0u32 as u32), v87);
						v308 = orr_r(v86, v306);
						v309 = bic_r(v285, v308);
						v310 = any(&v309);
						if v310 {
							v319 = fla(cx.fp as u64 + 40960, 48);
							cpy(at((cx.fp as u64 + 40960), iota(0), 48), [(v281 as u64); 8], &v309, 48);
							v321 = ld_u64(((cx.fp as u64 + 40960)) as *const u8, iota(0), 48);
							v322 = fla(cx.fp as u64 + 40984, 48);
							v323 = ld_u32(((cx.fp as u64 + 40984)) as *const u8, iota(0), 48);
							v328 = lda_u32(add64(v321, mul64(cat_w(add_r(v323, v282), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v309);
							v329 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v309, a0, v328);
							(v332, v333, v334, v335, v336, v337) = (v309, v297, v308, splat(v27 as u32), v88, v307);
							'l26: loop {
								'b38: {
									v338 = any(&v332);
									if v338 {
										v348 = clt_r(v333, v303);
										v349 = and_r(v332, v348);
										v350 = any(&v349);
										if v350 {
											'b50: {
												v353 = i13e64675fa4953c8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v349, splat64(a0 as u64), a1, v329, v333);
												v355 = ceq_r(v353, R([vdupq_n_u32(0); 2]));
												v356 = and_r(v349, v355);
												v357 = bic_r(v349, v356);
												v358 = bic_r(v357, v334);
												v359 = any(&v358);
												if v359 {
													v363 = lda_u64(add64(v329, splat64(600u64 as u64)), v358);
													v369 = lda_u32(add64(v329, add64(v363, cat_w(mul_r(splat(4u32 as u32), v333), R([vdupq_n_u32(0); 2])))), v358);
													v370 = bsl_r(v358, v369, v335);
													v371 = i20201091fd284982(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v358, splat64(a0 as u64), a1, v333, v370, splat64(a3 as u64), a4, v336);
													v372 = bsl_r(v358, v371, v336);
													if a2 {
														v382 = bsl_r(v358, v371, v337);
														v383 = orr_r(v334, v358);
														(v375, v376, v377, v378) = (v383, v370, v372, v382);
														break 'b50;
													} else {
														(v375, v376, v377, v378) = (v334, v370, v372, v337);
														break 'b50;
													}
												} else {
													(v375, v376, v377, v378) = (v334, v335, v336, v337);
													break 'b50;
												}
											}
											v379 = bic_r(v349, v375);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v333, splat(1u32 as u32)), v333);
												(v332, v333, v334, v335, v336, v337) = (v379, v387, v375, v376, v377, v378);
												continue 'l26;
											} else {
												(v340, v341, v342) = (v375, v377, v378);
												break 'b38;
											}
										} else {
											(v340, v341, v342) = (v334, v336, v337);
											break 'b38;
										}
									} else {
										(v340, v341, v342) = (v334, v336, v337);
										break 'b38;
									}
								}
								v343 = bic_r(v309, v340);
								v344 = bsl_r(v343, v341, v342);
								v345 = orr_r(v340, v343);
								(v313, v314, v315) = (v345, v344, v341);
								break 'b23;
							}
						} else {
							(v313, v314, v315) = (v308, v307, v88);
							break 'b23;
						}
					} else {
						(v313, v314, v315) = (v86, v87, v88);
						break 'b23;
					}
				}
				v316 = bic_r(v89, v313);
				v317 = any(&v316);
				if v317 {
					v390 = fla(cx.fp as u64 + 35328, 48);
					cpy(at((cx.fp as u64 + 35328), iota(0), 48), [(v281 as u64); 8], &v316, 48);
					v392 = fla(cx.fp as u64 + 35360, 48);
					v393 = ld_u32(((cx.fp as u64 + 35360)) as *const u8, iota(0), 48);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v316, v395);
					v397 = fla(cx.fp as u64 + 35364, 48);
					v398 = ld_u32(((cx.fp as u64 + 35364)) as *const u8, iota(0), 48);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v403 = and_r(v316, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v314);
					v405 = orr_r(v313, v403);
					v406 = bic_r(v316, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = ifb83ca8d0a25d6a2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0);
							v433 = v431;
							v434 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v433, v432);
							v435 = sub_r(R([vdupq_n_u32(0); 2]), v433);
							v436 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v435, v432);
							v438 = ceq_r(v422, splat(4294967295u32 as u32));
							v439 = and_r(v406, v438);
							v440 = any(&v439);
							if v440 {
								v443 = ceq_r(v416, splat(4294967295u32 as u32));
								v446 = orr_r(v443, ceq_r(v436, R([vdupq_n_u32(0); 2])));
								v447 = and_r(v439, v446);
								v448 = bsl_r(v447, splat(0u32 as u32), v404);
								v449 = orr_r(v405, v447);
								v450 = bic_r(v439, v449);
								v451 = any(&v450);
								if v451 {
									v460 = fla(cx.fp as u64 + 11776, 352);
									v461 = fla(cx.fp as u64 + 23040, 352);
									i2b693e42d052462c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, a0, v416);
									v463 = fla(cx.fp as u64 + 52736, 352);
									cpy(at((cx.fp as u64 + 23040), iota(0), 352), at((cx.fp as u64 + 52736), iota(0), 352), &v450, 352);
									cpy(at((cx.fp as u64 + 11776), iota(0), 352), at((cx.fp as u64 + 23040), iota(0), 352), &v450, 352);
									v466 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v315, v448);
									'l51: loop {
										'b67: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b81: {
														v489 = i3937ed6a2c8eecaf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 2]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = i6132694d6ff83c6d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 2])), v490);
															v501 = v498;
															break 'b81;
														} else {
															v501 = v490;
															break 'b81;
														}
													}
													'b98: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = i20201091fd284982(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v505, splat64(a0 as u64), a1, v470, v435, splat64(a3 as u64), a4, v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b98;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b98;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b98;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l51;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b67;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b67;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b67;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v315, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v315, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b68: {
								v526 = v434;
								v527 = and_r(v457, v526);
								v528 = bic_r(v457, v526);
								v529 = any(&v527);
								if v529 {
									v532 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v527, a0, v422);
									v535 = v532;
									break 'b68;
								} else {
									v535 = splat(v11 as u32);
									break 'b68;
								}
							}
							v536 = bsl_r(v528, v423, v535);
							(v538, v539, v540, v541, v542) = (v457, v423, v454, v455, v456);
							'l75: loop {
								'b92: {
									v543 = any(&v538);
									if v543 {
										v552 = clt_r(v539, v536);
										v553 = and_r(v538, v552);
										v554 = any(&v553);
										if v554 {
											'b109: {
												v557 = i57bdd5af96a2a92c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v553, a0, v422, v539);
												v558 = ceq_r(v557, R([vdupq_n_u32(0); 2]));
												v559 = v558;
												v560 = bic_r(v553, v559);
												v561 = any(&v560);
												if v561 {
													v564 = i3937ed6a2c8eecaf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v560, a0, a1, v43, v422, v539);
													v566 = bsl_r(v560, ceq_r(v564, R([vdupq_n_u32(0); 2])), v558);
													v569 = v566;
													break 'b109;
												} else {
													v569 = v558;
													break 'b109;
												}
											}
											'b118: {
												v570 = v569;
												v571 = bic_r(v553, v570);
												v572 = any(&v571);
												if v572 {
													v574 = i6132694d6ff83c6d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, a0, a1, v43, v539, (1i64 as i32));
													v576 = bsl_r(v571, ceq_r(v574, R([vdupq_n_u32(0); 2])), v569);
													v579 = v576;
													break 'b118;
												} else {
													v579 = v569;
													break 'b118;
												}
											}
											'b130: {
												v580 = v579;
												v581 = and_r(v553, v580);
												v582 = bic_r(v553, v581);
												v583 = bic_r(v582, v540);
												v584 = any(&v583);
												if v584 {
													v586 = i20201091fd284982(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, splat64(a0 as u64), a1, v539, v433, splat64(a3 as u64), a4, v541);
													v587 = bsl_r(v583, v586, v541);
													if a2 {
														v596 = bsl_r(v583, v586, v542);
														v597 = orr_r(v540, v583);
														(v590, v591, v592) = (v597, v587, v596);
														break 'b130;
													} else {
														(v590, v591, v592) = (v540, v587, v542);
														break 'b130;
													}
												} else {
													(v590, v591, v592) = (v540, v541, v542);
													break 'b130;
												}
											}
											v593 = bic_r(v553, v590);
											v594 = any(&v593);
											if v594 {
												v601 = bsl_r(v593, add_r(v539, splat(1u32 as u32)), v539);
												(v538, v539, v540, v541, v542) = (v593, v601, v590, v591, v592);
												continue 'l75;
											} else {
												(v545, v546, v547) = (v590, v591, v592);
												break 'b92;
											}
										} else {
											(v545, v546, v547) = (v540, v541, v542);
											break 'b92;
										}
									} else {
										(v545, v546, v547) = (v540, v541, v542);
										break 'b92;
									}
								}
								v548 = bic_r(v457, v545);
								v549 = any(&v548);
								if v549 {
									v604 = ceq_r(v416, splat(4294967295u32 as u32));
									v607 = orr_r(v604, ceq_r(v436, R([vdupq_n_u32(0); 2])));
									v608 = and_r(v548, v607);
									v609 = bsl_r(v608, v546, v547);
									v610 = orr_r(v545, v608);
									v611 = bic_r(v548, v610);
									v612 = any(&v611);
									if v612 {
										(v617, v618) = (v611, v422);
										'l115: loop {
											'b127: {
												v619 = any(&v617);
												if v619 {
													v626 = cne_r(v618, splat(4294967295u32 as u32));
													v629 = and_r(v626, cne_r(v618, v416));
													v630 = and_r(v617, v629);
													v631 = any(&v630);
													if v631 {
														v634 = fla(cx.fp as u64 + 12032, 80);
														ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v630, a0, v618);
														v636 = fla(cx.fp as u64 + 44032, 80);
														cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 44032), iota(0), 80), &v630, 80);
														v639 = ld_u32(((cx.fp as u64 + 12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v640 = bsl_r(v630, v639, v618);
														v641 = bic_r(v630, v610);
														(v617, v618) = (v641, v640);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v622 = ceq_r(v618, v416);
												v623 = and_r(v611, v622);
												v624 = any(&v623);
												if v624 {
													v644 = bsl_r(v623, v422, v618);
													(v653, v654, v655, v656, v657) = (v623, v644, v610, v546, v609);
													'l135: loop {
														'b143: {
															v658 = any(&v653);
															if v658 {
																v665 = cne_r(v654, v416);
																v666 = and_r(v653, v665);
																v667 = any(&v666);
																if v667 {
																	v670 = fla(cx.fp as u64 + 12032, 80);
																	v671 = fla(cx.fp as u64 + 14592, 80);
																	ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, a0, v654);
																	v673 = fla(cx.fp as u64 + 44032, 80);
																	cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 44032), iota(0), 80), &v666, 80);
																	cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v666, 80);
																	v676 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, v670);
																	(v679, v680, v681, v682, v683) = (v666, splat(0u32 as u32), v655, v656, v657);
																	'l145: loop {
																		'b155: {
																			v684 = any(&v679);
																			if v684 {
																				v695 = clt_r(v680, v676);
																				v696 = and_r(v679, v695);
																				v697 = any(&v696);
																				if v697 {
																					'b161: {
																						v700 = i7ca11a3232f0d513(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v696, splat64(a0 as u64), v670, v680);
																						v701 = ceq_r(v700, splat(4294967295u32 as u32));
																						v703 = orr_r(v701, cge_r(v700, v423));
																						v704 = v703;
																						v705 = bic_r(v696, v704);
																						v706 = any(&v705);
																						if v706 {
																							v709 = fla(cx.fp as u64 + 12084, 80);
																							v710 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
																							v711 = i57bdd5af96a2a92c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v705, a0, v710, v700);
																							v713 = bsl_r(v705, ceq_r(v711, R([vdupq_n_u32(0); 2])), v703);
																							v716 = v713;
																							break 'b161;
																						} else {
																							v716 = v703;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v717 = v716;
																						v718 = bic_r(v696, v717);
																						v719 = any(&v718);
																						if v719 {
																							v721 = i3937ed6a2c8eecaf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v718, a0, a1, v43, v416, v700);
																							v723 = bsl_r(v718, ceq_r(v721, R([vdupq_n_u32(0); 2])), v716);
																							v726 = v723;
																							break 'b167;
																						} else {
																							v726 = v716;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v727 = v726;
																						v728 = bic_r(v696, v727);
																						v729 = any(&v728);
																						if v729 {
																							v731 = i6132694d6ff83c6d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v728, a0, a1, v43, v700, (-1i64 as i32));
																							v733 = bsl_r(v728, ceq_r(v731, R([vdupq_n_u32(0); 2])), v726);
																							v736 = v733;
																							break 'b173;
																						} else {
																							v736 = v726;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v737 = v736;
																						v738 = and_r(v696, v737);
																						v739 = bic_r(v696, v738);
																						v740 = bic_r(v739, v681);
																						v741 = any(&v740);
																						if v741 {
																							v743 = i20201091fd284982(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v740, splat64(a0 as u64), a1, v700, v435, splat64(a3 as u64), a4, v682);
																							v744 = bsl_r(v740, v743, v682);
																							if a2 {
																								v753 = bsl_r(v740, v743, v683);
																								v754 = orr_r(v681, v740);
																								(v747, v748, v749) = (v754, v744, v753);
																								break 'b183;
																							} else {
																								(v747, v748, v749) = (v681, v744, v683);
																								break 'b183;
																							}
																						} else {
																							(v747, v748, v749) = (v681, v682, v683);
																							break 'b183;
																						}
																					}
																					v750 = bic_r(v696, v747);
																					v751 = any(&v750);
																					if v751 {
																						v758 = bsl_r(v750, add_r(v680, splat(1u32 as u32)), v680);
																						(v679, v680, v681, v682, v683) = (v750, v758, v747, v748, v749);
																						continue 'l145;
																					} else {
																						(v686, v687, v688) = (v747, v748, v749);
																						break 'b155;
																					}
																				} else {
																					(v686, v687, v688) = (v681, v682, v683);
																					break 'b155;
																				}
																			} else {
																				(v686, v687, v688) = (v681, v682, v683);
																				break 'b155;
																			}
																		}
																		v689 = bic_r(v666, v686);
																		v690 = fla(cx.fp as u64 + 12084, 80);
																		v691 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
																		v692 = bsl_r(v689, v691, v654);
																		(v653, v654, v655, v656, v657) = (v689, v692, v686, v687, v688);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v660 = bic_r(v623, v655);
														v661 = bsl_r(v660, v656, v657);
														v662 = orr_r(v655, v660);
														(v647, v648, v649) = (v662, v656, v661);
														break 'b136;
													}
												} else {
													(v647, v648, v649) = (v610, v546, v609);
													break 'b136;
												}
											}
											v650 = bic_r(v611, v647);
											v651 = any(&v650);
											if v651 {
												(v763, v764, v765, v766, v767) = (v650, splat(0u32 as u32), v647, v648, v649);
												'l144: loop {
													'b152: {
														v768 = any(&v763);
														if v768 {
															v777 = clt_r(v764, v423);
															v778 = and_r(v763, v777);
															v779 = any(&v778);
															if v779 {
																'b160: {
																	v782 = i57bdd5af96a2a92c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v778, a0, v416, v764);
																	v783 = ceq_r(v782, R([vdupq_n_u32(0); 2]));
																	v784 = v783;
																	v785 = bic_r(v778, v784);
																	v786 = any(&v785);
																	if v786 {
																		v789 = i57bdd5af96a2a92c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v785, a0, v422, v764);
																		v790 = bsl_r(v785, v789, v783);
																		v793 = v790;
																		break 'b160;
																	} else {
																		v793 = v783;
																		break 'b160;
																	}
																}
																'b166: {
																	v794 = v793;
																	v795 = bic_r(v778, v794);
																	v796 = any(&v795);
																	if v796 {
																		v798 = i3937ed6a2c8eecaf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v795, a0, a1, v43, v416, v764);
																		v800 = bsl_r(v795, ceq_r(v798, R([vdupq_n_u32(0); 2])), v793);
																		v803 = v800;
																		break 'b166;
																	} else {
																		v803 = v793;
																		break 'b166;
																	}
																}
																'b172: {
																	v804 = v803;
																	v805 = bic_r(v778, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = i6132694d6ff83c6d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v805, a0, a1, v43, v764, (-1i64 as i32));
																		v810 = bsl_r(v805, ceq_r(v808, R([vdupq_n_u32(0); 2])), v803);
																		v813 = v810;
																		break 'b172;
																	} else {
																		v813 = v803;
																		break 'b172;
																	}
																}
																'b180: {
																	v814 = v813;
																	v815 = and_r(v778, v814);
																	v816 = bic_r(v778, v815);
																	v817 = bic_r(v816, v765);
																	v818 = any(&v817);
																	if v818 {
																		v820 = i20201091fd284982(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v817, splat64(a0 as u64), a1, v764, v435, splat64(a3 as u64), a4, v766);
																		v821 = bsl_r(v817, v820, v766);
																		if a2 {
																			v830 = bsl_r(v817, v820, v767);
																			v831 = orr_r(v765, v817);
																			(v824, v825, v826) = (v831, v821, v830);
																			break 'b180;
																		} else {
																			(v824, v825, v826) = (v765, v821, v767);
																			break 'b180;
																		}
																	} else {
																		(v824, v825, v826) = (v765, v766, v767);
																		break 'b180;
																	}
																}
																v827 = bic_r(v778, v824);
																v828 = any(&v827);
																if v828 {
																	v835 = bsl_r(v827, add_r(v764, splat(1u32 as u32)), v764);
																	(v763, v764, v765, v766, v767) = (v827, v835, v824, v825, v826);
																	continue 'l144;
																} else {
																	(v770, v771, v772) = (v824, v825, v826);
																	break 'b152;
																}
															} else {
																(v770, v771, v772) = (v765, v766, v767);
																break 'b152;
															}
														} else {
															(v770, v771, v772) = (v765, v766, v767);
															break 'b152;
														}
													}
													v773 = bic_r(v650, v770);
													v774 = bsl_r(v773, v771, v772);
													v62 = v774;
													break 'b5;
												}
											} else {
												v62 = v649;
												break 'b5;
											}
										}
									} else {
										v62 = v609;
										break 'b5;
									}
								} else {
									v62 = v547;
									break 'b5;
								}
							}
						} else {
							v62 = v456;
							break 'b5;
						}
					} else {
						v62 = v404;
						break 'b5;
					}
				} else {
					v62 = v314;
					break 'b5;
				}
			} else {
				v62 = v87;
				break 'b5;
			}
		} else {
			v62 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v62;
}

/// `ukl_atomic_add_at`, called.
#[inline]
pub(super) unsafe fn icb7e95ba78b789f0(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v6 = { let a = l64(add64(splat64(a0 as u64), a1)); let xs = words2(splat(a2 as u32)); let ys = [0; 8]; let b = bits(&v0); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
	return v6;
}

