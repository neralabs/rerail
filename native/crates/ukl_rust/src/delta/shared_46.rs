//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_pscan`'s chunk of every lane.
pub(super) unsafe fn i6cc7022b47788d14(cx: Cx) {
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
	let mut v177: u64;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v164: u32;
	let mut v158: i32;
	let mut v160: R<2>;
	let mut v188: R<4>;
	let mut v192: R<4>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<4>;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v205: u64;
	let mut v207: u32;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v232: u64;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: u32;
	let mut v264: u32;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: u32;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v272: R<4>;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v275: R<4>;
	let mut v317: R<2>;
	let mut v318: u32;
	let mut v319: R<2>;
	let mut v483: R<4>;
	let mut v484: u64;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v493: R<4>;
	let mut v494: u64;
	let mut v498: u64;
	let mut v500: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v504: R<4>;
	let mut v506: R<4>;
	let mut v508: R<4>;
	let mut v509: u64;
	let mut v511: u32;
	let mut v514: u32;
	let mut v295: R<2>;
	let mut v297: R<4>;
	let mut v300: R<4>;
	let mut v301: R<2>;
	let mut v302: u32;
	let mut v304: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v517: u32;
	let mut v518: R<4>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<4>;
	let mut v522: u64;
	let mut v542: u64;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v315: bool;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<4>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v534: R<4>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: u32;
	let mut v546: R<4>;
	let mut v547: u32;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v564: R<4>;
	let mut v566: R<4>;
	let mut v568: R<2>;
	let mut v570: R<4>;
	let mut v571: u32;
	let mut v668: R<4>;
	let mut v669: u64;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v672: u32;
	let mut v676: u64;
	let mut v677: u64;
	let mut v679: R<4>;
	let mut v680: u64;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v450: R<4>;
	let mut v451: R<2>;
	let mut v452: u32;
	let mut v453: u32;
	let mut v454: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v579: R<2>;
	let mut v582: R<4>;
	let mut v585: R<2>;
	let mut v588: R<4>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v393: R<4>;
	let mut v394: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v425: u32;
	let mut v400: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v409: R<4>;
	let mut v413: u32;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v416: u32;
	let mut v417: u32;
	let mut v597: u32;
	let mut v598: R<4>;
	let mut v599: R<4>;
	let mut v600: u64;
	let mut v625: R<4>;
	let mut v626: u64;
	let mut v627: R<4>;
	let mut v420: u64;
	let mut v421: u32;
	let mut v423: u32;
	let mut v601: u32;
	let mut v606: u32;
	let mut v608: u64;
	let mut v612: u32;
	let mut v614: u64;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v619: R<4>;
	let mut v620: R<4>;
	let mut v621: u64;
	let mut v622: u32;
	let mut v629: R<4>;
	let mut v633: R<4>;
	let mut v635: R<4>;
	let mut v637: R<4>;
	let mut v640: bool;
	let mut v436: u32;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v650: R<4>;
	let mut v651: u64;
	let mut v652: R<4>;
	let mut v657: R<4>;
	let mut v658: R<4>;
	let mut v659: u64;
	let mut v662: u64;
	let mut v663: u32;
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
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v110, v113, false);
				v171 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v13, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v13, 208);
				v174 = fla(cx.fp as u64 + 42496, 64);
				v175 = v110.wrapping_add(4u64);
				v176 = (((v175 as u64)) as *const u32).read_unaligned();
				v177 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v176);
				v178 = fla(cx.fp as u64 + 29388, 208);
				v179 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v180 = (((cx.fp as u64 + 29388).wrapping_add(first(&v13) as u64 * 208)) as *const u32).read_unaligned();
				v181 = fla(cx.fp as u64 + 44544, 64);
				v183 = splat(if ((v177 == v177)) { u32::MAX } else { 0 });
				v184 = bic_r(v13, v183);
				v185 = any(&v184);
				if v185 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, splat64(v177 as u64), splat(v180 as u32));
					v188 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v13, 64);
					break 'b28;
				} else {
					i985309f64880d564(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v177, v180);
					v192 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v13, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v13, 64);
				v196 = (((v175 as u64)) as *const u32).read_unaligned();
				v197 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v196);
				v198 = fla(cx.fp as u64 + 46848, 104);
				v200 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v201 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v200);
				v202 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v13, 64);
				v204 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v205 = (((cx.fp as u64 + 54272).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v208 = fla(cx.fp as u64 + 50176, 104);
				v210 = splat(if ((v201 == v201)) { u32::MAX } else { 0 });
				v211 = bic_r(v13, v210);
				v212 = (l64(v168)[first(&v13)] as u64);
				v214 = eq64(v168, splat64(v212 as u64));
				v215 = bic_r(v13, v214);
				v216 = orr_r(v211, v215);
				v217 = any(&v216);
				if v217 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, splat64(v201 as u64), v168, splat(v207 as u32));
					v220 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v13, 104);
					break 'b31;
				} else {
					i87678d67009a1052(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v201, v212, v207);
					v224 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v13, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v13, 104);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v13, 64);
				v229 = fla(cx.fp as u64 + 59904, 64);
				cpy(at((cx.fp as u64 + 59904), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v13, 64);
				v231 = ld_u64(((cx.fp as u64 + 59904)) as *const u8, iota(0), 64);
				v232 = (((cx.fp as u64 + 59904).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v234 = (((v232.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v234)) {
					(v237, v238, v239, v240, v241, v242, v243) = (0u32, splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
					'l34: loop {
						'b49: {
							v244 = add_r(splat(v237 as u32), v94);
							v246 = clt_r(v244, splat(v234 as u32));
							v247 = bic_r(v13, v246);
							v248 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v249 = fla(cx.fp as u64 + 54324, 64);
							v250 = ld_u32(((cx.fp as u64 + 54324)) as *const u8, iota(0), 64);
							v251 = mul_r(splat(4u32 as u32), v244);
							v255 = lda_u32(add64(v248, cat_w(add_r(v250, v251), R([vdupq_n_u32(0); 2]))), v246);
							v257 = bsl_r(v247, splat(0u32 as u32), bsl_r(v246, v255, v238));
							v258 = fla(cx.fp as u64 + 58880, 8);
							v259 = and_r(v94, splat(7));
							v260 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3))));
							v261 = v95.checked_div(8u32).unwrap_or(0);
							if ((v261 <= 1u32)) {
								v272 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(4 * r), v.0[r]); } }
								(v277, v278, v279) = (v257, 1u32, v239);
								'l40: loop {
									v280 = { let v = words2(v277); let l = words2(splat(v278 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v281 = iota(cx.lid0 % 32);
									v283 = cge_r(v281, splat(v278 as u32));
									v284 = bic_r(v13, v283);
									v286 = bsl_r(v284, v277, bsl_r(v283, v280, v279));
									v288 = cge_r(v259, splat(v278 as u32));
									v290 = bsl_r(v288, add_r(v277, v286), v277);
									v291 = v278.wrapping_shl(1u32 as u32);
									if ((v291 < 8u32)) {
										(v277, v278, v279) = (v290, v291, v286);
										continue 'l40;
									} else {
										v295 = { let v = words2(v290); let l = words2(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v295; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(4 * r), v.0[r]); } }
										v297 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v290, v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v300 = fla(cx.fp as u64 + 61700, 8);
										v301 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
										v302 = (((cx.fp as u64 + 61952).wrapping_add(first(&v13) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v302 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v304 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v13, 8);
										(v307, v308, v309, v310) = (v286, v240, v241, v242);
										break 'b49;
									}
								}
							} else {
								v275 = fla(cx.fp as u64 + 61952, 4);
								(v317, v318, v319) = (v257, 1u32, v240);
								'l41: loop {
									v320 = { let v = words2(v317); let l = words2(splat(v318 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v321 = iota(cx.lid0 % 32);
									v323 = cge_r(v321, splat(v318 as u32));
									v324 = bic_r(v13, v323);
									v326 = bsl_r(v324, v317, bsl_r(v323, v320, v319));
									v328 = cge_r(v259, splat(v318 as u32));
									v330 = bsl_r(v328, add_r(v317, v326), v317);
									v331 = v318.wrapping_shl(1u32 as u32);
									if ((v331 < 8u32)) {
										(v317, v318, v319) = (v330, v331, v326);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<2> = v330; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(4 * r), v.0[r]); } }
											v337 = ceq_r(v259, splat(7u32 as u32));
											v338 = any(&v337);
											if v338 {
												v342 = add64(splat64(v46 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v343 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
												{ let i = words2(v260); stj_u32(v337, v343, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v261 <= 8u32)) {
												v351 = clt_r(v259, splat(v261 as u32));
												v352 = bic_r(v13, v351);
												v356 = ld_u32(base_on(&v351, 0u64.wrapping_add((v46 as u64))), ix_on(v351, v259), 4);
												v358 = bsl_r(v352, splat(0u32 as u32), bsl_r(v351, v356, v241));
												(v368, v369, v370) = (v358, 1u32, v242);
												'l70: loop {
													v371 = { let v = words2(v368); let l = words2(splat(v369 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v373 = cge_r(v321, splat(v369 as u32));
													v374 = bic_r(v13, v373);
													v376 = bsl_r(v374, v368, bsl_r(v373, v371, v370));
													v378 = cge_r(v259, splat(v369 as u32));
													v380 = bsl_r(v378, add_r(v368, v376), v368);
													v381 = v369.wrapping_shl(1u32 as u32);
													if ((v381 < 8u32)) {
														(v368, v369, v370) = (v380, v381, v376);
														continue 'l70;
													} else {
														v385 = fla(cx.fp as u64 + 61696, 8);
														v386 = sub_r(v380, v358);
														v388 = { let v = words2(v386); let l = words2(and_r(v260, splat(7u32 as u32))); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v389 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v388, v389), v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v393 = fla(cx.fp as u64 + 61700, 8);
														v394 = { let v = words2(v380); let l = words2(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v394, |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v361, v362) = (v358, v376);
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v125 {
														'b84: {
															if v125 {
																if ((0u32 < v261)) {
																	(v416, v417) = (0u32, 0u32);
																	'l87: loop {
																		v420 = v46.wrapping_add((((v416 as u64)).wrapping_mul(4u64)));
																		v421 = (((v420 as u64)) as *const u32).read_unaligned();
																		(((v420 as u64)) as *mut u32).write_unaligned(v417);
																		v423 = v417.wrapping_add(v421);
																		if v125 {
																			v436 = v416.wrapping_add(1u32);
																			if v125 {
																				if ((v436 < v261)) {
																					(v416, v417) = (v436, v423);
																					continue 'l87;
																				} else {
																					v425 = v423;
																					break 'b84;
																				}
																			} else {
																				v425 = v423;
																				break 'b84;
																			}
																		} else {
																			v425 = v423;
																			break 'b84;
																		}
																	}
																} else {
																	v425 = 0u32;
																	break 'b84;
																}
															} else {
																v425 = 0u32;
																break 'b84;
															}
														}
														(((v46.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v425);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v400 = fla(cx.fp as u64 + 61696, 8);
												v404 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v260, 4);
												v405 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v404, v405), v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v409 = fla(cx.fp as u64 + 61700, 8);
												v413 = (((v46.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v413 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v361, v362) = (v241, v242);
												break 'b81;
											}
										}
										v364 = fla(cx.fp as u64 + 61696, 8);
										v365 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v13, 8);
										(v307, v308, v309, v310) = (v239, v326, v361, v362);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v311 = fla(cx.fp as u64 + 62976, 8);
							v312 = fla(cx.fp as u64 + 59136, 8);
							cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 62976), iota(0), 8), &v13, 8);
							cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v13, 8);
							v315 = any(&v246);
							if v315 {
								'b67: {
									v445 = cne_r(v257, splat(0u32 as u32));
									v446 = and_r(v246, v445);
									v447 = any(&v446);
									if v447 {
										v457 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
										v458 = fla(cx.fp as u64 + 54328, 64);
										v459 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
										v460 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
										sta_u32(add64(v457, cat_w(add_r(v459, mul_r(splat(4u32 as u32), add_r(splat(v243 as u32), v460))), R([vdupq_n_u32(0); 2]))), v446, v244);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v469 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v470 = fla(cx.fp as u64 + 54296, 64);
								v471 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
								v474 = add64(v469, cat_w(add_r(v471, v251), R([vdupq_n_u32(0); 2])));
								v475 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
								sta_u32(v474, v246, sub_r(add_r(add_r(splat(v243 as u32), v475), v257), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v450 = fla(cx.fp as u64 + 58884, 8);
						v451 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
						v452 = (((cx.fp as u64 + 58884).wrapping_add(first(&v13) as u64 * 8)) as *const u32).read_unaligned();
						v453 = v243.wrapping_add(v452);
						v454 = v237.wrapping_add(v95);
						if ((v454 < v234)) {
							(v237, v238, v239, v240, v241, v242, v243) = (v454, v257, v307, v308, v309, v310, v453);
							continue 'l34;
						} else {
							v264 = v453;
							break 'b35;
						}
					}
				} else {
					v264 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v266 = cne_r(v94, splat(0u32 as u32));
				v267 = bic_r(v13, v266);
				v268 = any(&v267);
				if v268 {
					v483 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v484 = (((cx.fp as u64 + 54272).wrapping_add(first(&v267) as u64 * 64)) as *const u64).read_unaligned();
					v485 = fla(cx.fp as u64 + 54328, 64);
					v486 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
					v487 = (((cx.fp as u64 + 54328).wrapping_add(first(&v267) as u64 * 64)) as *const u32).read_unaligned();
					(((v484.wrapping_add(((v487.wrapping_add(4u32.wrapping_mul(v264)) as u64))) as u64)) as *mut u32).write_unaligned(v234);
					v493 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v494 = (((cx.fp as u64 + 54272).wrapping_add(first(&v267) as u64 * 64)) as *const u64).read_unaligned();
					(((v494.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v264);
					v498 = (((v197.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v500 = i8675419a723ff5e1(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v267, v197, v121, 1u32, ((v498 as u32)), v264);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v13, 64);
				v504 = fla(cx.fp as u64 + 56320, 104);
				cpy(at((cx.fp as u64 + 56320), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v13, 104);
				v506 = fla(cx.fp as u64 + 63488, 64);
				cpy(at((cx.fp as u64 + 63488), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v13, 64);
				v508 = ld_u64(((cx.fp as u64 + 63488)) as *const u8, iota(0), 64);
				v509 = (((cx.fp as u64 + 63488).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v511 = (((v509.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v514 = v511.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v514)) {
					(v517, v518, v519, v520, v521, v522) = (0u32, splat64(v57 as u64), splat(v48 as u32), splat(v48 as u32), splat64(v57 as u64), 0u64);
					'l52: loop {
						v523 = add_r(splat(v517 as u32), v94);
						v525 = clt_r(v523, splat(v514 as u32));
						v526 = bic_r(v13, v525);
						v527 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
						v528 = fla(cx.fp as u64 + 56332, 104);
						v529 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
						v530 = mul_r(splat(8u32 as u32), v523);
						v534 = lda_u64(add64(v527, cat_w(add_r(v529, v530), R([vdupq_n_u32(0); 2]))), v525);
						v536 = bsl_w(v526, splat64(0u64 as u64), bsl_w(v525, v534, v518));
						v537 = fla(cx.fp as u64 + 61696, 16);
						v538 = and_r(v94, splat(7));
						v539 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3))));
						v540 = v95.checked_div(8u32).unwrap_or(0);
						(v546, v547, v548, v549) = (v536, 1u32, v519, v520);
						'l57: loop {
							v550 = lo::<2, 4>(v546);
							v551 = { let v = words2(v550); let l = words2(splat(v547 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v552 = iota(cx.lid0 % 32);
							v554 = cge_r(v552, splat(v547 as u32));
							v555 = bic_r(v13, v554);
							v557 = bsl_r(v555, v550, bsl_r(v554, v551, v548));
							v559 = lo::<2, 4>(shr64(v546, (32u64 as u32) % 64));
							v560 = { let v = words2(v559); let l = words2(splat(v547 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v562 = bsl_r(v555, v559, bsl_r(v554, v560, v549));
							v564 = shl64(cat_w(v562, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
							v566 = orr_r(v564, cat_w(v557, R([vdupq_n_u32(0); 2])));
							v568 = cge_r(v538, splat(v547 as u32));
							v570 = bsl_w(v568, add64(v546, v566), v546);
							v571 = v547.wrapping_shl(1u32 as u32);
							if ((v571 < 8u32)) {
								(v546, v547, v548, v549) = (v570, v571, v557, v562);
								continue 'l57;
							} else {
								'b80: {
									v576 = ceq_r(v538, splat(7u32 as u32));
									v577 = any(&v576);
									if v577 {
										v579 = mul_r(splat(2u32 as u32), v539);
										v582 = add64(splat64(v47 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										{ let i = words2(v579); stj_u32(v576, (lo::<2, 4>(v570)), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v585 = add_r(v579, splat(1u32 as u32));
										v588 = add64(splat64(v47 as u64), mul64(cat_w(v585, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										{ let i = words2(v585); stj_u32(v576, (lo::<2, 4>(shr64(v570, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v540)) {
										(v597, v598, v599, v600) = (0u32, v521, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v601 = 2u32.wrapping_mul(v597);
											v606 = (((v47.wrapping_add((((v601.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v608 = ((v606 as u64)).wrapping_shl(32u64 as u32);
											v612 = (((v47.wrapping_add((((v601 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v614 = (v608 | ((v612 as u64)));
											v616 = clt_r(splat(v597 as u32), v539);
											v617 = bic_r(v13, v616);
											v619 = bsl_w(v617, splat64(0u64 as u64), bsl_w(v616, splat64(v614 as u64), v598));
											v620 = add64(v599, v619);
											v621 = v600.wrapping_add(v614);
											v622 = v597.wrapping_add(1u32);
											if ((v622 < v540)) {
												(v597, v598, v599, v600) = (v622, v619, v620, v621);
												continue 'l88;
											} else {
												(v625, v626, v627) = (v620, v621, v619);
												break 'b89;
											}
										}
									} else {
										(v625, v626, v627) = (splat64(0u64 as u64), 0u64, v521);
										break 'b89;
									}
								}
								'b98: {
									v629 = fla(cx.fp as u64 + 66048, 16);
									{ let i = words2(iota(0)); stjf_u64(sub64(add64(v625, v570), v536), |j| (((cx.fp as u64 + 66048)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v633 = fla(cx.fp as u64 + 66056, 16);
									{ let i = words2(iota(0)); stjf_u64(splat64(v626 as u64), |j| (((cx.fp as u64 + 66056)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v635 = fla(cx.fp as u64 + 66560, 16);
									cpy(at((cx.fp as u64 + 66560), iota(0), 16), at((cx.fp as u64 + 66048), iota(0), 16), &v13, 16);
									v637 = fla(cx.fp as u64 + 62208, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v13, 16);
									cpy(at((cx.fp as u64 + 61696), iota(0), 16), at((cx.fp as u64 + 62208), iota(0), 16), &v13, 16);
									v640 = any(&v525);
									if v640 {
										v646 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
										v647 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
										v650 = add64(v646, cat_w(add_r(v647, v530), R([vdupq_n_u32(0); 2])));
										v651 = (v522 as u64);
										v652 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 16);
										sta_u64(v650, v525, add64(splat64(v651 as u64), v652));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v657 = fla(cx.fp as u64 + 61704, 16);
								v658 = ld_u64(((cx.fp as u64 + 61704)) as *const u8, iota(0), 16);
								v659 = (((cx.fp as u64 + 61704).wrapping_add(first(&v13) as u64 * 16)) as *const u64).read_unaligned();
								v662 = ((((v522 as u64)).wrapping_add(v659)) as u64);
								v663 = v517.wrapping_add(v95);
								if ((v663 < v514)) {
									(v517, v518, v519, v520, v521, v522) = (v663, v536, v557, v562, v627, v662);
									continue 'l52;
								} else {
									v542 = v662;
									break 'b53;
								}
							}
						}
					}
				} else {
					v542 = 0u64;
					break 'b53;
				}
			}
			if v268 {
				v668 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
				v669 = (((cx.fp as u64 + 56320).wrapping_add(first(&v267) as u64 * 104)) as *const u64).read_unaligned();
				v670 = fla(cx.fp as u64 + 56332, 104);
				v671 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
				v672 = (((cx.fp as u64 + 56332).wrapping_add(first(&v267) as u64 * 104)) as *const u32).read_unaligned();
				v676 = v669.wrapping_add(((v672.wrapping_add(8u32.wrapping_mul(v514)) as u64)));
				v677 = (v542 as u64);
				(((v676 as u64)) as *mut u64).write_unaligned(v677);
				v679 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v680 = (((cx.fp as u64 + 54272).wrapping_add(first(&v267) as u64 * 64)) as *const u64).read_unaligned();
				(((v680.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v677);
				return;
			} else {
				return;
			}
		}
	}
}

/// `phase_encruns`, called.
pub(super) unsafe fn i6ccbbd68b7b32905(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v179: R<4>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v195: R<2>;
	v1 = k;
	v19 = 0i64;
	v20 = (l64(a0)[first(&v1)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = any(&v23);
	if v24 {
		'b5: {
			v26 = add64(a0, splat64(328u64 as u64));
			v27 = lda_u32(v26, v1);
			v29 = cgt_r(v27, splat(1u32 as u32));
			v30 = and_r(v1, v29);
			v31 = bic_r(v1, v29);
			v32 = lda_u32(v26, v30);
			v33 = bsl_r(v31, splat(1u32 as u32), v32);
			v34 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v35 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v36 = fla(cx.fp as u64 + 12288, 32);
			v37 = add64(a0, splat64(240u64 as u64));
			v38 = add64(a0, splat64(308u64 as u64));
			v39 = lda_u32(v38, v1);
			v40 = add_r(v39, v34);
			v41 = fla(cx.fp as u64 + 13312, 32);
			v42 = (l64(v37)[first(&v1)] as u64);
			v44 = eq64(v37, splat64(v42 as u64));
			v45 = bic_r(v1, v44);
			v46 = any(&v45);
			if v46 {
				idfd494c3d0492fde(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v37, v40, splat(0u32 as u32), splat(0u32 as u32));
				v51 = fla(cx.fp as u64 + 22016, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 22016), iota(0), 32), &v1, 32);
				break 'b5;
			} else {
				ifea37ccd88070bce(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v42, v40, 0u32, 0u32);
				v55 = fla(cx.fp as u64 + 22016, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 22016), iota(0), 32), &v1, 32);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v1, 32);
			v60 = lda_u32(add64(a0, splat64(292u64 as u64)), v1);
			v61 = mul_r(splat(4u32 as u32), v34);
			v62 = add64(a0, splat64(304u64 as u64));
			v63 = lda_u32(v62, v1);
			v66 = add_r(v60, mul_r(v61, add_r(v63, splat(1u32 as u32))));
			v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v1);
			v69 = mul_r(splat(8u32 as u32), v34);
			v70 = lda_u32(v62, v1);
			v72 = add_r(v68, mul_r(v69, v70));
			v74 = ceq_r(v35, splat(0u32 as u32));
			v75 = and_r(v1, v74);
			v76 = any(&v75);
			if v76 {
				v78 = lda_u64(v37, v75);
				v79 = lda_u64(v37, v75);
				v80 = lda_u32(v38, v75);
				v81 = add_r(v80, v34);
				v82 = fla(cx.fp as u64 + 16896, 104);
				cpy(at((cx.fp as u64 + 16896), iota(0), 104), l64(v37), &v75, 104);
				v84 = fla(cx.fp as u64 + 16936, 104);
				v85 = ld_u32(((cx.fp as u64 + 16936)) as *const u8, iota(0), 104);
				v86 = fla(cx.fp as u64 + 16992, 104);
				v87 = ld_u32(((cx.fp as u64 + 16992)) as *const u8, iota(0), 104);
				v97 = lda_u32(add64(v79, cat_w(add_r(add_r(v85, mul_r(add_r(mul_r(add_r(mul_r(v81, v87), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
				v101 = add64(v78, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 2])));
				v102 = lda_u32(v62, v75);
				sta_u32(v101, v75, v102);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v106 = mul_r(v35, splat(128u32 as u32));
		v107 = lda_u32(v62, v1);
		v108 = add_r(v106, splat(128u32 as u32));
		v110 = clt_r(v107, v108);
		v111 = bic_r(v1, v110);
		v112 = bsl_r(v111, v108, v107);
		v114 = cge_r(v106, v112);
		v115 = and_r(v1, v114);
		v116 = bic_r(v1, v115);
		v117 = any(&v116);
		if v117 {
			'b13: {
				v119 = lda_u64(v37, v116);
				v120 = lda_u32(v38, v116);
				v121 = add_r(v120, v34);
				v122 = fla(cx.fp as u64 + 16896, 104);
				cpy(at((cx.fp as u64 + 16896), iota(0), 104), l64(v37), &v116, 104);
				v124 = fla(cx.fp as u64 + 16932, 104);
				v125 = ld_u32(((cx.fp as u64 + 16932)) as *const u8, iota(0), 104);
				v126 = fla(cx.fp as u64 + 16984, 104);
				v127 = ld_u32(((cx.fp as u64 + 16984)) as *const u8, iota(0), 104);
				v137 = lda_u32(add64(v119, cat_w(add_r(add_r(v125, mul_r(add_r(mul_r(add_r(mul_r(v121, v127), v35), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v116);
				v139 = cgt_r(v106, splat(0u32 as u32));
				v140 = and_r(v116, v139);
				v141 = bic_r(v116, v139);
				v142 = any(&v140);
				if v142 {
					v146 = ia5bcf248f981b5c2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v36, sub_r(v106, splat(1u32 as u32)));
					v149 = v146;
					break 'b13;
				} else {
					v149 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v150 = bsl_w(v141, splat64((0i64 as i64) as u64), v149);
			(v152, v153, v154, v155) = (v116, v106, v150, v137);
			'l14: loop {
				v156 = any(&v152);
				if v156 {
					v159 = clt_r(v153, v112);
					v160 = and_r(v152, v159);
					v161 = any(&v160);
					if v161 {
						'b21: {
							v164 = ia5bcf248f981b5c2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v160, a0, v36, v153);
							v165 = ceq_r(v153, splat(0u32 as u32));
							v168 = orr_r(v165, ne64(v164, v154));
							v169 = and_r(v160, v168);
							v170 = any(&v169);
							if v170 {
								v173 = lda_u64(v37, v169);
								sta_u32(add64(v173, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v153);
								v179 = lda_u64(v37, v169);
								sta_u64(add64(v179, cat_w(add_r(v72, mul_r(splat(8u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v164);
								v186 = bsl_r(v169, add_r(v155, splat(1u32 as u32)), v155);
								v189 = v186;
								break 'b21;
							} else {
								v189 = v155;
								break 'b21;
							}
						}
						v190 = bsl_w(v160, v164, v154);
						v191 = bic_r(v160, v115);
						v192 = any(&v191);
						if v192 {
							v195 = bsl_r(v191, add_r(v153, splat(1u32 as u32)), v153);
							(v152, v153, v154, v155) = (v191, v195, v190, v189);
							continue 'l14;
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
		i4e31d83412bab539(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1);
		return ;
	}
}

/// `wv_key_hash`, called.
pub(super) unsafe fn i6cfb881123c68b45(cx: Cx, k: R<2>, a0: R<2>, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, splat(0u32 as u32), v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(v15, a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v25, v15), 8);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<2, 4>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<2, 4>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v46 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v46, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `clif_col_at`, called.
pub(super) unsafe fn i6d111386b919ba5f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `wave_filter_scan_items_inner`, called.
pub(super) unsafe fn i6d48079e25623c8c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `merge_sketch_items_n`, called.
pub(super) unsafe fn i6d5579e735116e7a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v18, v20);
			v32 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 64);
		cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v40 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
		v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v3);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla(cx.fp as u64 + 25600, 208);
			cpy(at((cx.fp as u64 + 25600), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v45, 208);
			v50 = fla(cx.fp as u64 + 25784, 208);
			v51 = ld_u64(((cx.fp as u64 + 25784)) as *const u8, iota(0), 208);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v45);
			v54 = bsl_r(v45, v53, splat(0u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `enc_slope`, called.
pub(super) unsafe fn i6dae0164186af02d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v57: u64;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<4>;
	let mut v86: u64;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	'b5: {
		v6 = k;
		v14 = clt_r(a2, splat(2u32 as u32));
		v15 = and_r(v6, v14);
		v16 = bic_r(v6, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = fla(cx.fp as u64 + 768, 16);
				v20 = fla(cx.fp as u64 + 7424, 16);
				{ let i = words2(iota(0)); stj_u64(v16, a1, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v23 = fla(cx.fp as u64 + 7432, 16);
				{ let i = words2(iota(0)); stj_u64(v16, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v26 = fla(cx.fp as u64 + 8192, 16);
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v28 = fla(cx.fp as u64 + 1792, 16);
				cpy(at((cx.fp as u64 + 1792), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				{ let i = words2(iota(0)); stj_u64(v16, a0, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words2(iota(0)); stj_u64(v16, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v35 = fla(cx.fp as u64 + 2304, 16);
				cpy(at((cx.fp as u64 + 2304), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				v37 = fla(cx.fp as u64 + 1280, 16);
				v38 = (l64(v28)[first(&v16)] as u64);
				v40 = eq64(v28, splat64(v38 as u64));
				v41 = bic_r(v16, v40);
				v42 = (l64(v35)[first(&v16)] as u64);
				v44 = eq64(v35, splat64(v42 as u64));
				v45 = bic_r(v16, v44);
				v46 = orr_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					ib1e89630b36be985(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v28, v35);
					v53 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v16, 16);
					break 'b6;
				} else {
					iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v38, v42);
					v57 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), [(v57 as u64); 8], &v16, 16);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 1280), iota(0), 16), &v16, 16);
				v61 = fla(cx.fp as u64 + 776, 16);
				v62 = ld_u64(((cx.fp as u64 + 776)) as *const u8, iota(0), 16);
				v63 = lt64s(v62, splat64((0i64 as i64) as u64));
				{ let i = words2(iota(0)); stj_u64(v16, splat64(0u64 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words2(iota(0)); stj_u64(v16, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v67 = fla(cx.fp as u64 + 4096, 16);
				cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				v69 = fla(cx.fp as u64 + 3584, 16);
				v70 = (l64(v67)[first(&v16)] as u64);
				v72 = eq64(v67, splat64(v70 as u64));
				v73 = bic_r(v16, v72);
				v74 = (l64(v19)[first(&v16)] as u64);
				v76 = eq64(v19, splat64(v74 as u64));
				v77 = bic_r(v16, v76);
				v78 = orr_r(v73, v77);
				v79 = any(&v78);
				if v79 {
					ib1e89630b36be985(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v67, v19);
					v82 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v16, 16);
					break 'b9;
				} else {
					iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v70, v74);
					v86 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), [(v86 as u64); 8], &v16, 16);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 16), at((cx.fp as u64 + 3584), iota(0), 16), &v16, 16);
			v90 = fla(cx.fp as u64 + 7936, 16);
			cpy(at((cx.fp as u64 + 7936), iota(0), 16), at((cx.fp as u64 + 768), iota(0), 16), &v16, 16);
			v92 = fla(cx.fp as u64 + 8448, 16);
			v93 = v63;
			v94 = and_r(v16, v93);
			v95 = bic_r(v16, v93);
			v96 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 16);
			v97 = ld_u64(((cx.fp as u64 + 7936)) as *const u8, iota(0), 16);
			{ let i = words2(iota(0)); stj_u64(v16, bsl_w(v95, v97, v96), |j| (((cx.fp as u64 + 8448)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v100 = fla(cx.fp as u64 + 8456, 16);
			v101 = ld_u64(((cx.fp as u64 + 7432)) as *const u8, iota(0), 16);
			v102 = fla(cx.fp as u64 + 7944, 16);
			v103 = ld_u64(((cx.fp as u64 + 7944)) as *const u8, iota(0), 16);
			{ let i = words2(iota(0)); stj_u64(v16, bsl_w(v95, v103, v101), |j| (((cx.fp as u64 + 8456)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v106 = fla(cx.fp as u64 + 9216, 16);
			cpy(at((cx.fp as u64 + 9216), iota(0), 16), at((cx.fp as u64 + 8448), iota(0), 16), &v16, 16);
			v108 = fla(cx.fp as u64 + 3072, 16);
			cpy(at((cx.fp as u64 + 3072), iota(0), 16), at((cx.fp as u64 + 9216), iota(0), 16), &v16, 16);
			cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 3072), iota(0), 16), &v16, 16);
			v112 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v113 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v114 = shl64(v113, (16u64 as u32) % 64);
			v115 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v116 = shr64(v115, (48u64 as u32) % 64);
			v118 = shl64(bsl_w(v16, { let w0 = l64(v116); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v120 = orr_r(v118, shr64(v114, (32u64 as u32) % 64));
			v121 = bsl_w(v16, { let w0 = l64(v120); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4]));
			v123 = shl64(bsl_w(v16, { let w0 = l64(v120); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v126 = orr_r(v123, and_r(v114, splat64(((4294967295u32 as u64)) as u64)));
			v127 = shl64(v121, (32u64 as u32) % 64);
			v129 = orr_r(v127, bsl_w(v16, { let w0 = l64(v126); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v131 = sub64(splat64(0u64 as u64), v129);
			v134 = bsl_w(v16, bsl_w(v95, v129, v131), splat64((0i64 as i64) as u64));
			v50 = v134;
			break 'b5;
		} else {
			v50 = splat64((0i64 as i64) as u64);
			break 'b5;
		}
	}
	return v50;
}

/// `wave_seed_open_items_inner`, called.
pub(super) unsafe fn i6dafb4520b67de6c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8f96f4d4df12d7c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_lost`, called.
pub(super) unsafe fn i6dd503bbb2aeaea8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i00621187db4ab9eb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

/// `wv_row_hash`, called.
pub(super) unsafe fn i6de5c23e16c9d2f9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v66: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v68: R<2>;
	let mut v83: u32;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v70: R<2>;
	let mut v98: R<2>;
	'b4: {
		v1 = k;
		v13 = 0u32;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1)] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1)] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1)] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1)] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1)] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			v56 = eor_r(splat(2654435769u32 as u32), a9);
			(v62, v63, v64, v65) = (v1, splat(0u32 as u32), splat(v13 as u32), v56);
			'l3: loop {
				'b9: {
					v66 = any(&v62);
					if v66 {
						v75 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
						v76 = bsl_r(v62, v75, v64);
						v78 = clt_r(v63, v76);
						v79 = and_r(v62, v78);
						v80 = any(&v79);
						if v80 {
							v83 = (words2(v63)[first(&v79)] as u32);
							v84 = i826b43006a407f4c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v79, a0, a1, a2, a3, a4, a5, a6, a7, a8, v83);
							v85 = v84;
							v89 = bsl_r(v79, mul_r(eor_r(v65, (lo::<2, 4>(v85))), splat(2246822519u32 as u32)), v65);
							v94 = bsl_r(v79, mul_r(eor_r(v89, (lo::<2, 4>(shr64(v85, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v65);
							if v80 {
								v98 = bsl_r(v79, add_r(v63, splat(1u32 as u32)), v63);
								(v62, v63, v64, v65) = (v79, v98, v76, v94);
								continue 'l3;
							} else {
								v68 = v94;
								break 'b9;
							}
						} else {
							v68 = v65;
							break 'b9;
						}
					} else {
						v68 = v65;
						break 'b9;
					}
				}
				v70 = eor_r(v68, R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v60 = v70;
				break 'b4;
			}
		} else {
			v58 = i11e1cdbd360dd473(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9);
			v60 = v58;
			break 'b4;
		}
	}
	return v60;
}

/// `wv_port`, called.
pub(super) unsafe fn i6e46420c7f0fca2e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v15 = ie33df322426dc27b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i7429d79168640a6e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `merge_ranges_inner`, called.
pub(super) unsafe fn i6e500f532b718e36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v196: R<4>;
	let mut v200: R<4>;
	let mut v192: R<4>;
	let mut v193: bool;
	let mut v206: R<4>;
	let mut v210: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v237: R<4>;
	let mut v238: u64;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v250: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 99840);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 208);
				v110 = fla(cx.fp as u64 + 26624, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v64, v67, false);
				v112 = fla(cx.fp as u64 + 102400, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102400), iota(0), 208), &v97, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v97, 208);
				v115 = fla(cx.fp as u64 + 33280, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v117);
				v119 = fla(cx.fp as u64 + 20172, 208);
				v120 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v121 = fla(cx.fp as u64 + 35328, 64);
				v123 = splat(if ((v118 == v118)) { u32::MAX } else { 0 });
				v124 = bic_r(v97, v123);
				v125 = any(&v124);
				if v125 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, splat64(v118 as u64), v120);
					v129 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v97, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v118, v120);
					v133 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v97, 64);
				v137 = (((v116 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v137);
				v139 = fla(cx.fp as u64 + 37632, 104);
				v141 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v141);
				v143 = fla(cx.fp as u64 + 82944, 64);
				cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v97, 64);
				v145 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v97);
				v148 = fla(cx.fp as u64 + 40960, 104);
				v150 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
				v151 = bic_r(v97, v150);
				v152 = (l64(v109)[first(&v97)] as u64);
				v154 = eq64(v109, splat64(v152 as u64));
				v155 = bic_r(v97, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, splat64(v142 as u64), v109, v147);
					v160 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v97, 104);
					break 'b16;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v142, v152, v147);
					v164 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v97, 104);
				v168 = fla(cx.fp as u64 + 82944, 208);
				cpy(at((cx.fp as u64 + 82944), iota(0), 208), at((cx.fp as u64 + 19968), iota(0), 208), &v97, 208);
				v170 = fla(cx.fp as u64 + 83128, 208);
				v171 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
				v173 = lda_u32(add64(v171, splat64(0u64 as u64)), v97);
				v176 = clt_r(v78, add_r(v173, splat(8u32 as u32)));
				v177 = and_r(v97, v176);
				v178 = any(&v177);
				if v178 {
					'b22: {
						v180 = fla(cx.fp as u64 + 44288, 280);
						v181 = (l64(v109)[first(&v177)] as u64);
						v183 = eq64(v109, splat64(v181 as u64));
						v184 = bic_r(v177, v183);
						v186 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
						v187 = bic_r(v177, v186);
						v188 = orr_r(v184, v187);
						v189 = any(&v188);
						if v189 {
							i5e2c54aae0dd2a47(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, v109, splat64(v138 as u64));
							v196 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v177, 280);
							break 'b22;
						} else {
							i8e38e92b986d0e2a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, v181, v138);
							v200 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v177, 280);
							break 'b22;
						}
					}
					i55617c7c603e7558(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, splat64(v138 as u64), v139, v180, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v192 = fla(cx.fp as u64 + 53248, 216);
				v193 = any(&v155);
				if v193 {
					i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v206 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b25;
				} else {
					i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v152);
					v210 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v213 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
				v214 = fla(cx.fp as u64 + 60160, 216);
				if v193 {
					i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v217 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b28;
				} else {
					i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v152);
					v221 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b28;
				}
			}
			v225 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v226 = add_r(v213, v225);
			cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v97, 64);
			v228 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
			v230 = lda_u32(add64(v228, splat64(4u64 as u64)), v97);
			v233 = clt_r(v78, mul_r(v226, v230));
			v234 = and_r(v97, v233);
			v235 = any(&v234);
			if v235 {
				'b33: {
					v237 = fla(cx.fp as u64 + 67072, 472);
					v238 = (l64(v109)[first(&v234)] as u64);
					v240 = eq64(v109, splat64(v238 as u64));
					v241 = bic_r(v234, v240);
					v243 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v244 = bic_r(v234, v243);
					v245 = orr_r(v241, v244);
					v246 = any(&v245);
					if v246 {
						ib845d93f09488f9d(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, v109, splat64(v138 as u64));
						v250 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v234, 472);
						break 'b33;
					} else {
						i893f1b1fb5a7da85(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, v238, v138);
						v254 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v234, 472);
						break 'b33;
					}
				}
				v257 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v258 = fla(cx.fp as u64 + 37656, 104);
				v259 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v260 = fla(cx.fp as u64 + 37660, 104);
				v261 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v263 = lda_u32(add64(v257, splat64(36u64 as u64)), v234);
				v265 = cne_r(v263, splat(0u32 as u32));
				v266 = bic_r(v234, v265);
				i09768d196dc314f5(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, splat64(v138 as u64), v139, v237, bsl_r(v266, v259, v261), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_put`, called.
pub(super) unsafe fn i6e527249f8034f58(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items_inner`, called.
pub(super) unsafe fn i6e628fabc976fc99(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i52016036c37416b5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `ukl_stc_u64`, called.
pub(super) unsafe fn i6e7f31996fd3a8e0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v30: bool;
	v1 = k;
	v7 = (l64(a0)[first(&v1)] as u64);
	v9 = eq64(a0, splat64(v7 as u64));
	v10 = bic_r(v1, v9);
	v11 = any(&v10);
	if v11 {
		'b5: {
			v18 = ceq_r((lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)))), splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v18);
			v21 = any(&v19);
			if v21 {
				sta_u64(add64(a0, a1), v19, a2);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v30 = any(&v20);
		if v30 {
			i36ce96488765b98f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v20, a0, a1, a2, 64u32);
			return ;
		} else {
			return ;
		}
	} else {
		i2bb844104b8b3e91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1, a2);
		return ;
	}
}

/// `merge_sketch_items_inner`, called.
pub(super) unsafe fn i6e90fe59a4d83b12(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ide05db8dfbf8b7ea(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0e8e091274087113(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i6e9b1e912b2e5239(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<4>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i30e70c6890259ad1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `consolidate_passes_more`, called.
pub(super) unsafe fn i6e9df6318fa872ec(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v4, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v4, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v4, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, splat(v64 as u32));
			v66 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v67 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v68 = add64(v66, splat64(12u64 as u64));
			v69 = lda_u32(v68, v4);
			v71 = cge_r(v69, v67);
			v72 = and_r(v4, v71);
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(16u32 as u32), v69);
				sta_u32(v68, v73, v76);
				v78 = add64(v66, splat64(16u64 as u64));
				v79 = lda_u32(v78, v73);
				sta_u32(v78, v73, eor_r(v79, splat(1u32 as u32)));
				v83 = bsl_r(v73, clt_r(v76, v67), splat(if false { u32::MAX } else { 0 }));
				v31 = v83;
				break 'b5;
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = iebd0aeb194cc5546(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `k0_pass_stmts_items_inner`, called.
pub(super) unsafe fn i6e9ff77f46045b42(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i854a91b821b38e0f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

