//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c9f31fd69b7ec24(cx: Cx) {
	let mut v13: R<1>;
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
	let mut v94: R<1>;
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
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v132: u32;
	let mut v133: bool;
	let mut v147: R<1>;
	let mut v144: u32;
	let mut v145: bool;
	let mut v138: u32;
	let mut v139: bool;
	let mut v148: bool;
	let mut v156: R<1>;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v164: u32;
	let mut v158: i32;
	let mut v160: R<1>;
	let mut v188: R<2>;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v224: u64;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v264: u32;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v272: R<2>;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v279: R<1>;
	let mut v275: R<2>;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v483: R<2>;
	let mut v484: u64;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v493: R<2>;
	let mut v494: u64;
	let mut v498: u64;
	let mut v500: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u64;
	let mut v511: u32;
	let mut v514: u32;
	let mut v295: R<1>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<1>;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v517: u32;
	let mut v518: R<2>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v522: u64;
	let mut v542: u64;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v315: bool;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: u32;
	let mut v546: R<2>;
	let mut v547: u32;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v568: R<1>;
	let mut v570: R<2>;
	let mut v571: u32;
	let mut v668: R<2>;
	let mut v669: u64;
	let mut v670: R<2>;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u64;
	let mut v677: u64;
	let mut v679: R<2>;
	let mut v680: u64;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v452: u32;
	let mut v453: u32;
	let mut v454: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v579: R<1>;
	let mut v582: R<2>;
	let mut v585: R<1>;
	let mut v588: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v425: u32;
	let mut v400: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v409: R<2>;
	let mut v413: u32;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v416: u32;
	let mut v417: u32;
	let mut v597: u32;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: u64;
	let mut v625: R<2>;
	let mut v626: u64;
	let mut v627: R<2>;
	let mut v420: u64;
	let mut v421: u32;
	let mut v423: u32;
	let mut v601: u32;
	let mut v606: u32;
	let mut v608: u64;
	let mut v612: u32;
	let mut v614: u64;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: u64;
	let mut v622: u32;
	let mut v629: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v640: bool;
	let mut v436: u32;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v650: R<2>;
	let mut v651: u64;
	let mut v652: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: u64;
	let mut v662: u64;
	let mut v663: u32;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 1]);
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v14, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40);
	v99 = (cx.fp as u64 + 71168);
	{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v97 as u64) as *mut u8, 176); }
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v96 as u64) as *mut u8, 176); }
	v102 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v19, v17, v93);
	if ((v102 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v106 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v19, v17, v102);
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
						v158 = (words1(and_r(v156, splat(1)))[first(&v124)] as i32);
						v160 = bsl_r(v124, splat(if ((v158 != 0)) { u32::MAX } else { 0 }), splat(if v133 { u32::MAX } else { 0 }));
						v147 = v160;
						break 'b17;
					}
				}
				'b27: {
					v148 = (words1(v147)[first(&v124)] != 0);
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
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v110, v113, false);
				v171 = fla(cx.fp as u64 + 73728, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 73728), &v13, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v13, 208);
				v174 = fla(cx.fp as u64 + 42496, 64);
				v175 = v110.wrapping_add(4u64);
				v176 = (((v175 as u64)) as *const u32).read_unaligned();
				v177 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v176);
				v178 = fla(cx.fp as u64 + 29388, 208);
				v179 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v180 = (((cx.fp as u64 + 29388).wrapping_add(first(&v13) as u64 * 208)) as *const u32).read_unaligned();
				v181 = fla(cx.fp as u64 + 44544, 64);
				v183 = splat(if ((v177 == v177)) { u32::MAX } else { 0 });
				v184 = bic_r(v13, v183);
				v185 = any(&v184);
				if v185 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, splat64(v177 as u64), splat(v180 as u32));
					v188 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v13, 64);
					break 'b28;
				} else {
					if0673af4fd783d13(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v177, v180);
					v192 = (cx.fp as u64 + 57344);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v192 as u64); 8], &v13, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v13, 64);
				v196 = (((v175 as u64)) as *const u32).read_unaligned();
				v197 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v196);
				v198 = fla(cx.fp as u64 + 46848, 104);
				v200 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v96, v200);
				v202 = fla(cx.fp as u64 + 54272, 64);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v13, 64);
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
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, splat64(v201 as u64), v168, splat(v207 as u32));
					v220 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v13, 104);
					break 'b31;
				} else {
					i8cd61860242afed6(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v201, v212, v207);
					v224 = (cx.fp as u64 + 79872);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v224 as u64); 8], &v13, 104);
					break 'b31;
				}
			}
			'b35: {
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v13, 104);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v13, 64);
				v229 = fla(cx.fp as u64 + 59904, 64);
				cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 54272), &v13, 64);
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
							v255 = lda_u32(add64(v248, cat_w(add_r(v250, v251), R([vdupq_n_u32(0); 1]))), v246);
							v257 = bsl_r(v247, splat(0u32 as u32), bsl_r(v246, v255, v238));
							v258 = fla(cx.fp as u64 + 58880, 8);
							v259 = and_r(v94, splat(7));
							v260 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3))));
							v261 = v95.checked_div(8u32).unwrap_or(0);
							if ((v261 <= 1u32)) {
								v272 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
								(v277, v278, v279) = (v257, 1u32, v239);
								'l40: loop {
									v280 = { let v = words1(v277); let l = words1(splat(v278 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
										v295 = { let v = words1(v290); let l = words1(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v295; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
										v297 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v290, v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v300 = fla(cx.fp as u64 + 61700, 8);
										v301 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
										v302 = (((cx.fp as u64 + 61952).wrapping_add(first(&v13) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v302 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v304 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v13, 8);
										(v307, v308, v309, v310) = (v286, v240, v241, v242);
										break 'b49;
									}
								}
							} else {
								v275 = fla(cx.fp as u64 + 61952, 4);
								(v317, v318, v319) = (v257, 1u32, v240);
								'l41: loop {
									v320 = { let v = words1(v317); let l = words1(splat(v318 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
											{ let v: R<1> = v330; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
											v337 = ceq_r(v259, splat(7u32 as u32));
											v338 = any(&v337);
											if v338 {
												v342 = add64(splat64(v46 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v343 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(v260); stj_u32(v337, v343, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
													v371 = { let v = words1(v368); let l = words1(splat(v369 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
														v388 = { let v = words1(v386); let l = words1(and_r(v260, splat(7u32 as u32))); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v388, v389), v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v393 = fla(cx.fp as u64 + 61700, 8);
														v394 = { let v = words1(v380); let l = words1(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v394, |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v405 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v404, v405), v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v409 = fla(cx.fp as u64 + 61700, 8);
												v413 = (((v46.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v413 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v361, v362) = (v241, v242);
												break 'b81;
											}
										}
										v364 = fla(cx.fp as u64 + 61696, 8);
										v365 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v13, 8);
										(v307, v308, v309, v310) = (v239, v326, v361, v362);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v311 = fla(cx.fp as u64 + 62976, 8);
							v312 = fla(cx.fp as u64 + 59136, 8);
							cpyb((cx.fp as u64 + 59136), (cx.fp as u64 + 62976), &v13, 8);
							cpyb((cx.fp as u64 + 58880), (cx.fp as u64 + 59136), &v13, 8);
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
										sta_u32(add64(v457, cat_w(add_r(v459, mul_r(splat(4u32 as u32), add_r(splat(v243 as u32), v460))), R([vdupq_n_u32(0); 1]))), v446, v244);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v469 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v470 = fla(cx.fp as u64 + 54296, 64);
								v471 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
								v474 = add64(v469, cat_w(add_r(v471, v251), R([vdupq_n_u32(0); 1])));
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
					v500 = i1899f3445df6aa08(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v267, v197, v121, 1u32, ((v498 as u32)), v264);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v13, 64);
				v504 = fla(cx.fp as u64 + 56320, 104);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 46848), &v13, 104);
				v506 = fla(cx.fp as u64 + 63488, 64);
				cpyb((cx.fp as u64 + 63488), (cx.fp as u64 + 54272), &v13, 64);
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
						v534 = lda_u64(add64(v527, cat_w(add_r(v529, v530), R([vdupq_n_u32(0); 1]))), v525);
						v536 = bsl_w(v526, splat64(0u64 as u64), bsl_w(v525, v534, v518));
						v537 = fla(cx.fp as u64 + 61696, 16);
						v538 = and_r(v94, splat(7));
						v539 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3))));
						v540 = v95.checked_div(8u32).unwrap_or(0);
						(v546, v547, v548, v549) = (v536, 1u32, v519, v520);
						'l57: loop {
							v550 = lo::<1, 2>(v546);
							v551 = { let v = words1(v550); let l = words1(splat(v547 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v552 = iota(cx.lid0 % 32);
							v554 = cge_r(v552, splat(v547 as u32));
							v555 = bic_r(v13, v554);
							v557 = bsl_r(v555, v550, bsl_r(v554, v551, v548));
							v559 = lo::<1, 2>(shr64(v546, (32u64 as u32) % 64));
							v560 = { let v = words1(v559); let l = words1(splat(v547 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v562 = bsl_r(v555, v559, bsl_r(v554, v560, v549));
							v564 = shl64(cat_w(v562, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v566 = orr_r(v564, cat_w(v557, R([vdupq_n_u32(0); 1])));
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
										v582 = add64(splat64(v47 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v579); stj_u32(v576, (lo::<1, 2>(v570)), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v585 = add_r(v579, splat(1u32 as u32));
										v588 = add64(splat64(v47 as u64), mul64(cat_w(v585, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v585); stj_u32(v576, (lo::<1, 2>(shr64(v570, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v625, v570), v536), |j| (((cx.fp as u64 + 66048)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v633 = fla(cx.fp as u64 + 66056, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v626 as u64), |j| (((cx.fp as u64 + 66056)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v635 = fla(cx.fp as u64 + 66560, 16);
									cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 66048), &v13, 16);
									v637 = fla(cx.fp as u64 + 62208, 16);
									cpyb((cx.fp as u64 + 62208), (cx.fp as u64 + 66560), &v13, 16);
									cpyb((cx.fp as u64 + 61696), (cx.fp as u64 + 62208), &v13, 16);
									v640 = any(&v525);
									if v640 {
										v646 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
										v647 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
										v650 = add64(v646, cat_w(add_r(v647, v530), R([vdupq_n_u32(0); 1])));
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

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca695b1b85ebd2c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v28: R<1>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	v1 = k;
	v13 = 0u32;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24, v25) = (v1, splat(0u32 as u32), splat(v13 as u32), v20);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v32 = add_r(a8, splat(8u32 as u32));
				v35 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v32), 1);
				v36 = bsl_r(v22, v35, v24);
				v38 = clt_r(v23, v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v43 = (words1(v23)[first(&v39)] as u32);
					v44 = ibc5823ca82587d60(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v43);
					v45 = v44;
					v49 = bsl_r(v39, mul_r(eor_r(v25, (lo::<1, 2>(v45))), splat(2246822519u32 as u32)), v25);
					v54 = bsl_r(v39, mul_r(eor_r(v49, (lo::<1, 2>(shr64(v45, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v40 {
						v58 = bsl_r(v39, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v39, v58, v36, v54);
						continue 'l1;
					} else {
						v28 = v54;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ccac6bb68e37b6c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v196: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				'b15: {
					v115 = fla(cx.fp as u64 + 19968, 208);
					v116 = fla(cx.fp as u64 + 26624, 208);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v62, v65, false);
					v118 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v111, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v111, 208);
					v121 = fla(cx.fp as u64 + 33280, 64);
					v122 = v62.wrapping_add(4u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v123);
					v125 = fla(cx.fp as u64 + 20172, 208);
					v126 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v127 = fla(cx.fp as u64 + 35328, 64);
					v129 = splat(if ((v124 == v124)) { u32::MAX } else { 0 });
					v130 = bic_r(v111, v129);
					v131 = any(&v130);
					if v131 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, splat64(v124 as u64), v126);
						v135 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v111, 64);
						break 'b15;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v124, v126);
						v139 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v111, 64);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v111, 64);
					v143 = (((v122 as u64)) as *const u32).read_unaligned();
					v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v143);
					v145 = fla(cx.fp as u64 + 37632, 104);
					v147 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v147);
					v149 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v111, 64);
					v151 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v153 = lda_u32(add64(v151, splat64(4u64 as u64)), v111);
					v154 = fla(cx.fp as u64 + 40960, 104);
					v156 = splat(if ((v148 == v148)) { u32::MAX } else { 0 });
					v157 = bic_r(v111, v156);
					v158 = (l64(v115)[first(&v111)] as u64);
					v160 = eq64(v115, splat64(v158 as u64));
					v161 = bic_r(v111, v160);
					v162 = orr_r(v157, v161);
					v163 = any(&v162);
					if v163 {
						i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, splat64(v148 as u64), v115, v153);
						v166 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v111, 104);
						break 'b18;
					} else {
						ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v148, v158, v153);
						v170 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v111, 104);
						break 'b18;
					}
				}
				'b21: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v111, 104);
					v174 = fla(cx.fp as u64 + 44288, 352);
					v175 = (l64(v121)[first(&v111)] as u64);
					v177 = eq64(v121, splat64(v175 as u64));
					v178 = bic_r(v111, v177);
					v179 = orr_r(v161, v178);
					v181 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
					v182 = bic_r(v111, v181);
					v183 = orr_r(v179, v182);
					v184 = (l64(v145)[first(&v111)] as u64);
					v186 = eq64(v145, splat64(v184 as u64));
					v187 = bic_r(v111, v186);
					v188 = orr_r(v183, v187);
					v189 = any(&v188);
					if v189 {
						i523f9eb2a3a03fbe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v115, v121, splat64(v144 as u64), v145);
						v192 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v111, 352);
						break 'b21;
					} else {
						i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v158, v175, v144, v184);
						v196 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v196 as u64); 8], &v111, 352);
						break 'b21;
					}
				}
				i3c986bfb4c2568ec(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v174, v144, v73);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d289d18ab608bcc(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i6f32f31265b38400(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d7b13c061fdf304(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v71: bool;
	let mut v88: u64;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v123: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: R<2>;
	let mut v190: u64;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v283: bool;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v254: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v292: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v346: bool;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: u64;
	let mut v318: u32;
	let mut v319: u32;
	let mut v320: u32;
	let mut v321: bool;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v405: bool;
	let mut v331: R<1>;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v379: bool;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v414: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v448: bool;
	let mut v340: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v470: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v400: R<1>;
	let mut v436: R<1>;
	let mut v483: u64;
	let mut v484: u32;
	let mut v485: u32;
	let mut v486: u32;
	let mut v487: bool;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v509: bool;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v659: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v632: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v522: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v683: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v695: R<1>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v698: R<2>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: bool;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v726: u64;
	let mut v727: u32;
	let mut v728: u32;
	let mut v729: u32;
	let mut v730: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v1133: R<2>;
	let mut v1135: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: bool;
	let mut v598: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v609: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v758: bool;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v1143: R<2>;
	let mut v615: u64;
	let mut v616: u32;
	let mut v617: u32;
	let mut v618: u32;
	let mut v619: u32;
	let mut v620: bool;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v628: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v1091: R<1>;
	let mut v625: R<1>;
	let mut v766: R<1>;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v818: R<2>;
	let mut v819: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v836: bool;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v864: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v838: R<1>;
	let mut v1087: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v852: R<2>;
	let mut v853: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v891: R<1>;
	let mut v895: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: bool;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v919: R<1>;
	let mut v927: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v928: bool;
	let mut v1007: bool;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v947: R<1>;
	let mut v1020: R<1>;
	let mut v1024: R<1>;
	let mut v1028: R<1>;
	let mut v1032: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1039: R<1>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: bool;
	let mut v953: u64;
	let mut v954: u32;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: bool;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v1051: R<1>;
	let mut v1052: u64;
	let mut v1053: u32;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: bool;
	let mut v1058: R<1>;
	let mut v1061: R<1>;
	let mut v1080: R<2>;
	let mut v1081: R<1>;
	let mut v963: R<1>;
	let mut v966: R<1>;
	let mut v974: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1065: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: bool;
	let mut v975: bool;
	let mut v1075: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v983: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v995: R<1>;
	v28 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v59 = 0u32;
	v71 = false;
	v88 = (l64(a3)[first(&v28)] as u64);
	v90 = eq64(a3, splat64(v88 as u64));
	v91 = bic_r(v28, v90);
	v92 = any(&v91);
	if v92 {
		v94 = (cx.fp as u64 + 7936);
		v95 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v97 = (cx.fp as u64 + 62464);
		{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
		{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
		v100 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
		v102 = ceq_r(v100, splat(4294967295u32 as u32));
		v103 = and_r(v28, v102);
		v104 = bic_r(v28, v103);
		v105 = any(&v104);
		if v105 {
			'b7: {
				v109 = (words1(v100)[first(&v104)] as u32);
				v110 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v104, a5, a3, v109);
				v112 = lda_u32(add64(a3, splat64(12u64 as u64)), v104);
				v117 = bsl_w(v104, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v100, v112), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v119 = lda_u32(add64(a3, splat64(16u64 as u64)), v104);
				v123 = bsl_w(v104, add64(splat64(a2 as u64), cat_w(mul_r(v100, v119), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v129 = mul64(cat_w(mul_r(v100, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v131 = bsl_w(v104, add64(splat64(a4 as u64), v129), splat64(a4 as u64));
				v133 = bsl_w(v104, add64(splat64(a5 as u64), v129), splat64(a5 as u64));
				v136 = add_r(mul_r(sub_r(splat(a27 as u32), v110), splat(8u32 as u32)), a28);
				v137 = lda_u32(a3, v104);
				v142 = lda_u32(add64(v131, mul64(cat_w(add_r(splat(0u32 as u32), v137), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v104);
				v143 = cge_r(v136, v142);
				v144 = v143;
				v145 = bic_r(v104, v144);
				v146 = any(&v145);
				if v146 {
					v150 = lda_u32(add64(v133, splat64(360u64 as u64)), v145);
					v151 = cne_r(v150, splat(0u32 as u32));
					v152 = v151;
					v153 = bic_r(v145, v152);
					v155 = lda_u32(add64(v133, splat64(364u64 as u64)), v153);
					v158 = bsl_r(v145, orr_r(v151, cne_r(v155, splat(0u32 as u32))), v143);
					v161 = v158;
					break 'b7;
				} else {
					v161 = v143;
					break 'b7;
				}
			}
			v162 = v161;
			v163 = and_r(v104, v162);
			v164 = orr_r(v103, v163);
			v165 = bic_r(v104, v164);
			v166 = any(&v165);
			if v166 {
				v169 = cne_r(v136, splat(0u32 as u32));
				v170 = and_r(v165, v169);
				v171 = orr_r(v164, v170);
				v172 = bic_r(v165, v171);
				v173 = any(&v172);
				if v173 {
					'b14: {
						v176 = fla(cx.fp as u64 + 19968, 208);
						v177 = fla(cx.fp as u64 + 26624, 208);
						v178 = (l64(v123)[first(&v172)] as u64);
						v180 = eq64(v123, splat64(v178 as u64));
						v181 = bic_r(v172, v180);
						v182 = any(&v181);
						if v182 {
							i8c07052169919586(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, splat64(v94 as u64), v123);
							v186 = fla(cx.fp as u64 + 59904, 208);
							cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 59904), &v172, 208);
							break 'b14;
						} else {
							ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, v94, v178);
							v190 = (cx.fp as u64 + 59904);
							cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v190 as u64); 8], &v172, 208);
							break 'b14;
						}
					}
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v172, 208);
					v195 = lda_u32(add64(v117, splat64(40u64 as u64)), v172);
					v196 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, v94, v195);
					v197 = iddb39ac71a517c88(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, splat64(v94 as u64), v123);
					v199 = lda_u32(add64(v196, splat64(484u64 as u64)), v172);
					v201 = lda_u32(add64(v196, splat64(480u64 as u64)), v172);
					v203 = lda_u32(add64(v196, splat64(488u64 as u64)), v172);
					v204 = add64(v196, splat64(504u64 as u64));
					v205 = lda_u32(v204, v172);
					(v207, v208, v209) = (v172, splat(0u32 as u32), splat(v59 as u32));
					'l15: loop {
						'b20: {
							v210 = any(&v207);
							if v210 {
								v213 = clt_r(v208, v197);
								v214 = and_r(v207, v213);
								v215 = any(&v214);
								if v215 {
									'b27: {
										v219 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v208));
										v222 = lda_u32(add64(v196, cat_w(v219, R([vdupq_n_u32(0); 1]))), v214);
										v226 = lda_u32(add64(v196, cat_w(add_r(v219, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v214);
										v230 = lda_u32(add64(v196, cat_w(add_r(v219, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v214);
										v231 = ceq_r(v230, splat(0u32 as u32));
										v234 = and_r(v231, cgt_r(v226, splat(0u32 as u32)));
										v235 = and_r(v214, v234);
										v236 = any(&v235);
										if v236 {
											'b31: {
												v243 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v222)), R([vdupq_n_u32(0); 1]))), v235);
												v247 = lda_u32(add64(v196, cat_w(add_r(v243, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v235);
												v248 = cne_r(v247, splat(0u32 as u32));
												v249 = v248;
												v250 = and_r(v235, v249);
												v251 = any(&v250);
												if v251 {
													v267 = (l64(v196)[first(&v250)] as u64);
													v268 = (words1(v243)[first(&v250)] as u32);
													v269 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v250, v267, v268);
													v270 = bsl_r(v250, splat(if v269 { u32::MAX } else { 0 }), v248);
													v273 = v270;
													break 'b31;
												} else {
													v273 = v248;
													break 'b31;
												}
											}
											v274 = bsl_r(v235, v273, splat(if false { u32::MAX } else { 0 }));
											v254 = v274;
											break 'b27;
										} else {
											v254 = splat(if false { u32::MAX } else { 0 });
											break 'b27;
										}
									}
									v257 = add64(v196, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
									v258 = v254;
									v259 = and_r(v214, v258);
									v260 = bic_r(v214, v258);
									v262 = bsl_r(v260, splat(0u32 as u32), bsl_r(v259, splat(1u32 as u32), v209));
									sta_u32(v257, v214, v262);
									v264 = bic_r(v214, v171);
									v265 = any(&v264);
									if v265 {
										v277 = bsl_r(v264, add_r(v208, splat(1u32 as u32)), v208);
										(v207, v208, v209) = (v264, v277, v262);
										continue 'l15;
									} else {
										(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
										break 'b20;
									}
								} else {
									(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
									break 'b20;
								}
							} else {
								(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
								break 'b20;
							}
						}
						'l20: loop {
							'b30: {
								v283 = any(&v280);
								if v283 {
									v286 = clt_r(v281, v197);
									v287 = and_r(v280, v286);
									v288 = any(&v287);
									if v288 {
										'b38: {
											v292 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v281));
											v295 = add64(v196, cat_w(add_r(v292, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
											v296 = lda_u32(v295, v287);
											v298 = cne_r(and_r(v296, splat(1u32 as u32)), splat(0u32 as u32));
											v299 = v298;
											v300 = and_r(v287, v299);
											v301 = any(&v300);
											if v301 {
												v306 = lda_u32(add64(v196, cat_w(v292, R([vdupq_n_u32(0); 1]))), v300);
												v311 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v306)), R([vdupq_n_u32(0); 1]))), v300);
												v315 = lda_u32(add64(v196, cat_w(add_r(v311, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v300);
												v316 = bsl_r(v300, v315, v282);
												v317 = (l64(v196)[first(&v300)] as u64);
												v318 = (words1(v197)[first(&v300)] as u32);
												v319 = (words1(v203)[first(&v300)] as u32);
												v320 = (words1(v316)[first(&v300)] as u32);
												v321 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v300, v317, v318, v319, v320, v320);
												v322 = bsl_r(v300, splat(if v321 { u32::MAX } else { 0 }), v298);
												(v325, v326) = (v322, v316);
												break 'b38;
											} else {
												(v325, v326) = (v298, v282);
												break 'b38;
											}
										}
										'b48: {
											v327 = v325;
											v328 = and_r(v287, v327);
											v329 = any(&v328);
											if v329 {
												v331 = lda_u32(v295, v328);
												sta_u32(v295, v328, orr_r(v331, splat(2u32 as u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v336 = bic_r(v287, v171);
										v337 = any(&v336);
										if v337 {
											v340 = bsl_r(v336, add_r(v281, splat(1u32 as u32)), v281);
											(v280, v281, v282) = (v336, v340, v326);
											continue 'l20;
										} else {
											(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
											break 'b30;
										}
									} else {
										(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b30;
									}
								} else {
									(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b30;
								}
							}
							'l30: loop {
								'b41: {
									v346 = any(&v343);
									if v346 {
										v349 = clt_r(v344, v197);
										v350 = and_r(v343, v349);
										v351 = any(&v350);
										if v351 {
											'b49: {
												v355 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v344));
												v359 = lda_u32(add64(v196, cat_w(add_r(v355, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v350);
												v360 = ceq_r(v359, splat(0u32 as u32));
												v361 = v360;
												v362 = and_r(v350, v361);
												v366 = lda_u32(add64(v196, cat_w(add_r(v355, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v369 = bsl_r(v350, and_r(v360, cgt_r(v366, splat(0u32 as u32))), v345);
												v370 = v369;
												v371 = and_r(v350, v370);
												v372 = any(&v371);
												if v372 {
													v375 = (l64(v196)[first(&v371)] as u64);
													v376 = (words1(v197)[first(&v371)] as u32);
													v377 = (words1(v203)[first(&v371)] as u32);
													v378 = (words1(v344)[first(&v371)] as u32);
													v379 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v371, v375, v376, v377, v378);
													v380 = bsl_r(v371, splat(if v379 { u32::MAX } else { 0 }), v369);
													v383 = v380;
													break 'b49;
												} else {
													v383 = v369;
													break 'b49;
												}
											}
											'b61: {
												v384 = v383;
												v385 = and_r(v350, v384);
												v386 = any(&v385);
												if v386 {
													v390 = add64(v196, cat_w(add_r(v355, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
													v391 = lda_u32(v390, v385);
													sta_u32(v390, v385, orr_r(v391, splat(8u32 as u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v396 = bic_r(v350, v171);
											v397 = any(&v396);
											if v397 {
												v400 = bsl_r(v396, add_r(v344, splat(1u32 as u32)), v344);
												(v343, v344, v345) = (v396, v400, v369);
												continue 'l30;
											} else {
												(v403, v404) = (v172, splat(0u32 as u32));
												break 'b41;
											}
										} else {
											(v403, v404) = (v172, splat(0u32 as u32));
											break 'b41;
										}
									} else {
										(v403, v404) = (v172, splat(0u32 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b52: {
										v405 = any(&v403);
										if v405 {
											v408 = clt_r(v404, v197);
											v409 = and_r(v403, v408);
											v410 = any(&v409);
											if v410 {
												'b62: {
													v414 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v404));
													v418 = lda_u32(add64(v196, cat_w(add_r(v414, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v409);
													v421 = cne_r(and_r(v418, splat(8u32 as u32)), splat(0u32 as u32));
													v422 = and_r(v409, v421);
													v423 = any(&v422);
													if v423 {
														sta_u32(add64(v196, cat_w(add_r(v414, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v422, splat(9u32 as u32));
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v432 = bic_r(v409, v171);
												v433 = any(&v432);
												if v433 {
													v436 = bsl_r(v432, add_r(v404, splat(1u32 as u32)), v404);
													(v403, v404) = (v432, v436);
													continue 'l41;
												} else {
													(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v448 = any(&v439);
											if v448 {
												v457 = clt_r(v440, v197);
												v458 = and_r(v439, v457);
												v459 = any(&v458);
												if v459 {
													'b75: {
														v463 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v440));
														v466 = lda_u32(add64(v196, cat_w(v463, R([vdupq_n_u32(0); 1]))), v458);
														v470 = lda_u32(add64(v196, cat_w(add_r(v463, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v458);
														v474 = lda_u32(add64(v196, cat_w(add_r(v463, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v458);
														v476 = cne_r(v474, splat(0u32 as u32));
														v477 = and_r(v458, v476);
														v478 = bic_r(v458, v477);
														v479 = bic_r(v478, v171);
														v480 = any(&v479);
														if v480 {
															v483 = (l64(v196)[first(&v479)] as u64);
															v484 = (words1(v197)[first(&v479)] as u32);
															v485 = (words1(v203)[first(&v479)] as u32);
															v486 = (words1(v440)[first(&v479)] as u32);
															v487 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v479, v483, v484, v485, v486);
															(v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v479, splat(0u32 as u32), v441, v442, v443, v444, v445, v446, v447);
															'l74: loop {
																v509 = any(&v500);
																if v509 {
																	v512 = clt_r(v501, v470);
																	v513 = and_r(v500, v512);
																	v514 = any(&v513);
																	if v514 {
																		'b94: {
																			v522 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), add_r(v466, v501))), R([vdupq_n_u32(0); 1]))), v513);
																			v526 = lda_u32(add64(v196, cat_w(add_r(v522, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v513);
																			v528 = ceq_r(v526, splat(0u32 as u32));
																			v529 = and_r(v513, v528);
																			v530 = bsl_r(v529, splat(0u32 as u32), v502);
																			v531 = bic_r(v513, v529);
																			v533 = ceq_r(v526, splat(2u32 as u32));
																			v534 = and_r(v531, v533);
																			v535 = bsl_r(v534, splat(3u32 as u32), v530);
																			v536 = orr_r(v529, v534);
																			v537 = bic_r(v531, v536);
																			v541 = lda_u32(add64(v196, cat_w(add_r(v522, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v537);
																			v543 = ceq_r(v541, splat(4294967295u32 as u32));
																			v544 = and_r(v537, v543);
																			v545 = bic_r(v537, v543);
																			v547 = bsl_r(v545, splat(2u32 as u32), bsl_r(v544, splat(1u32 as u32), v503));
																			v548 = bsl_r(v537, v547, v535);
																			if v487 {
																				v552 = bsl_r(v513, ceq_r(v548, splat(3u32 as u32)), splat(if v487 { u32::MAX } else { 0 }));
																				v555 = v552;
																				break 'b94;
																			} else {
																				v555 = splat(if v487 { u32::MAX } else { 0 });
																				break 'b94;
																			}
																		}
																		'b105: {
																			v556 = v555;
																			v557 = and_r(v513, v556);
																			v558 = bic_r(v513, v557);
																			v559 = bic_r(v558, v171);
																			v560 = any(&v559);
																			if v560 {
																				'b112: {
																					v563 = ceq_r(v548, splat(0u32 as u32));
																					v564 = and_r(v559, v563);
																					v565 = bic_r(v559, v563);
																					v567 = bsl_r(v564, add_r(v504, splat(1u32 as u32)), v504);
																					v569 = ceq_r(v548, splat(1u32 as u32));
																					v570 = and_r(v565, v569);
																					v571 = bic_r(v565, v569);
																					v573 = bsl_r(v570, add_r(v505, splat(1u32 as u32)), v505);
																					v574 = ceq_r(v548, splat(2u32 as u32));
																					v575 = v574;
																					v576 = and_r(v571, v575);
																					v577 = bic_r(v571, v575);
																					v579 = bsl_r(v576, add_r(v506, splat(1u32 as u32)), v506);
																					v581 = bsl_r(v577, add_r(v507, splat(1u32 as u32)), v507);
																					v582 = and_r(v559, v575);
																					v583 = any(&v582);
																					if v583 {
																						'b119: {
																							v598 = lda_u32(add64(v196, cat_w(add_r(add_r(v522, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v582);
																							v602 = lda_u32(add64(v196, cat_w(add_r(v522, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v582);
																							v603 = ceq_r(v598, v602);
																							v604 = v603;
																							v605 = bic_r(v582, v604);
																							v606 = any(&v605);
																							if v606 {
																								v615 = (l64(v196)[first(&v605)] as u64);
																								v616 = (words1(v197)[first(&v605)] as u32);
																								v617 = (words1(v203)[first(&v605)] as u32);
																								v618 = (words1(v598)[first(&v605)] as u32);
																								v619 = (words1(v602)[first(&v605)] as u32);
																								v620 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v605, v615, v616, v617, v618, v619);
																								v621 = bsl_r(v605, splat(if v620 { u32::MAX } else { 0 }), v603);
																								v624 = v621;
																								break 'b119;
																							} else {
																								v624 = v603;
																								break 'b119;
																							}
																						}
																						v625 = bsl_r(v582, v624, v574);
																						v609 = v625;
																						break 'b112;
																					} else {
																						v609 = v574;
																						break 'b112;
																					}
																				}
																				v610 = v609;
																				v611 = and_r(v559, v610);
																				v613 = bsl_r(v611, add_r(v508, splat(1u32 as u32)), v508);
																				(v586, v587, v588, v589, v590) = (v567, v573, v579, v581, v613);
																				break 'b105;
																			} else {
																				(v586, v587, v588, v589, v590) = (v504, v505, v506, v507, v508);
																				break 'b105;
																			}
																		}
																		v591 = bic_r(v513, v171);
																		v592 = any(&v591);
																		if v592 {
																			v628 = bsl_r(v591, add_r(v501, splat(1u32 as u32)), v501);
																			(v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v591, v628, v548, v547, v586, v587, v588, v589, v590);
																			continue 'l74;
																		} else {
																			(v490, v491, v492, v493, v494, v495, v496) = (v548, v547, v586, v587, v588, v589, v590);
																			break 'b75;
																		}
																	} else {
																		(v490, v491, v492, v493, v494, v495, v496) = (v502, v503, v504, v505, v506, v507, v508);
																		break 'b75;
																	}
																} else {
																	(v490, v491, v492, v493, v494, v495, v496) = (v502, v503, v504, v505, v506, v507, v508);
																	break 'b75;
																}
															}
														} else {
															(v490, v491, v492, v493, v494, v495, v496) = (v441, v442, v443, v444, v445, v446, v447);
															break 'b75;
														}
													}
													v497 = bic_r(v458, v171);
													v498 = any(&v497);
													if v498 {
														v632 = bsl_r(v497, add_r(v440, splat(1u32 as u32)), v440);
														(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v497, v632, v490, v491, v492, v493, v494, v495, v496);
														continue 'l52;
													} else {
														(v450, v451, v452, v453, v454) = (v492, v493, v494, v496, v495);
														break 'b65;
													}
												} else {
													(v450, v451, v452, v453, v454) = (v443, v444, v445, v447, v446);
													break 'b65;
												}
											} else {
												(v450, v451, v452, v453, v454) = (v443, v444, v445, v447, v446);
												break 'b65;
											}
										}
										if v173 {
											v636 = add_r(v205, mul_r(splat(4u32 as u32), v450));
											v638 = add_r(v636, mul_r(splat(4u32 as u32), v451));
											v640 = add_r(v638, mul_r(splat(4u32 as u32), v452));
											(v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v172, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, splat(0u32 as u32), splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v659 = any(&v643);
													if v659 {
														v670 = clt_r(v644, v197);
														v671 = and_r(v643, v670);
														v672 = any(&v671);
														if v672 {
															'b95: {
																v676 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v644));
																v679 = lda_u32(add64(v196, cat_w(v676, R([vdupq_n_u32(0); 1]))), v671);
																v683 = lda_u32(add64(v196, cat_w(add_r(v676, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v671);
																v687 = lda_u32(add64(v196, cat_w(add_r(v676, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v671);
																v689 = cne_r(v687, splat(0u32 as u32));
																v690 = and_r(v671, v689);
																v691 = any(&v690);
																if v691 {
																	v695 = bsl_r(v690, add_r(v645, splat(1u32 as u32)), v645);
																	v696 = fla(cx.fp as u64 + 20144, 208);
																	v697 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																	v698 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v690, v94, v697, v644, 0u32);
																	v699 = lo::<1, 2>(v698);
																	v700 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																	v701 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v690, v94, v700, v644, 1u32);
																	v702 = lo::<1, 2>(v701);
																	v703 = ceq_r(v646, splat(0u32 as u32));
																	v705 = orr_r(v703, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v699.0[r]), vreinterpretq_s32_u32(v647.0[r])))));
																	v706 = ceq_r(v699, v647);
																	v710 = orr_r(v705, and_r(v706, clt_r(v702, v648)));
																	v711 = and_r(v690, v710);
																	v712 = bsl_r(v711, v699, v647);
																	v713 = bsl_r(v711, v702, v648);
																	v714 = bsl_r(v711, v687, v646);
																	(v717, v718, v719, v720, v721) = (v690, v695, v714, v712, v713);
																	break 'b95;
																} else {
																	(v717, v718, v719, v720, v721) = (v58, v645, v646, v647, v648);
																	break 'b95;
																}
															}
															'b107: {
																v722 = bic_r(v671, v717);
																v723 = bic_r(v722, v171);
																v724 = any(&v723);
																if v724 {
																	v726 = (l64(v196)[first(&v723)] as u64);
																	v727 = (words1(v197)[first(&v723)] as u32);
																	v728 = (words1(v203)[first(&v723)] as u32);
																	v729 = (words1(v644)[first(&v723)] as u32);
																	v730 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v723, v726, v727, v728, v729);
																	(v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757) = (v723, splat(0u32 as u32), v649, v650, v651, v652, v653, v654, v655, v656, v657, v658);
																	'l106: loop {
																		v758 = any(&v746);
																		if v758 {
																			v761 = clt_r(v747, v683);
																			v762 = and_r(v746, v761);
																			v763 = any(&v762);
																			if v763 {
																				'b124: {
																					v766 = add_r(v679, v747);
																					v771 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v766)), R([vdupq_n_u32(0); 1]))), v762);
																					v775 = lda_u32(add64(v196, cat_w(add_r(v771, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v762);
																					v776 = add_r(v771, splat(48u32 as u32));
																					v780 = lda_u32(add64(v196, cat_w(add_r(v771, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v762);
																					v782 = ceq_r(v780, splat(0u32 as u32));
																					v783 = and_r(v762, v782);
																					v784 = bsl_r(v783, splat(0u32 as u32), v748);
																					v785 = bic_r(v762, v783);
																					v787 = ceq_r(v780, splat(2u32 as u32));
																					v788 = and_r(v785, v787);
																					v789 = bsl_r(v788, splat(3u32 as u32), v784);
																					v790 = orr_r(v783, v788);
																					v791 = bic_r(v785, v790);
																					v795 = lda_u32(add64(v196, cat_w(add_r(v771, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v791);
																					v797 = ceq_r(v795, splat(4294967295u32 as u32));
																					v798 = and_r(v791, v797);
																					v799 = bic_r(v791, v797);
																					v801 = bsl_r(v799, splat(2u32 as u32), bsl_r(v798, splat(1u32 as u32), v749));
																					v802 = bsl_r(v791, v801, v789);
																					if v730 {
																						v806 = bsl_r(v762, ceq_r(v802, splat(3u32 as u32)), splat(if v730 { u32::MAX } else { 0 }));
																						v809 = v806;
																						break 'b124;
																					} else {
																						v809 = splat(if v730 { u32::MAX } else { 0 });
																						break 'b124;
																					}
																				}
																				'b128: {
																					v810 = v809;
																					v811 = and_r(v762, v810);
																					v812 = bic_r(v762, v811);
																					v813 = bic_r(v812, v171);
																					v814 = any(&v813);
																					if v814 {
																						v818 = add64(v196, cat_w(add_r(v771, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																						v819 = lda_u32(v818, v813);
																						(v833, v834, v835) = (v813, splat(0u32 as u32), splat(4294967295u32 as u32));
																						'l127: loop {
																							'b135: {
																								v836 = any(&v833);
																								if v836 {
																									v864 = clt_r(v834, splat(8u32 as u32));
																									v867 = and_r(v864, ceq_r(v835, splat(4294967295u32 as u32)));
																									v868 = and_r(v833, v867);
																									v869 = any(&v868);
																									if v869 {
																										v872 = cne_r(v819, splat(0u32 as u32));
																										v873 = v872;
																										v874 = and_r(v868, v873);
																										v880 = lda_u32(add64(v196, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v834))), R([vdupq_n_u32(0); 1]))), v874);
																										v883 = and_r(v872, ceq_r(v880, v819));
																										v884 = and_r(v868, v883);
																										v885 = bsl_r(v884, v834, v835);
																										v886 = bic_r(v868, v171);
																										v887 = any(&v886);
																										if v887 {
																											v891 = bsl_r(v886, add_r(v834, splat(1u32 as u32)), v834);
																											(v833, v834, v835) = (v886, v891, v885);
																											continue 'l127;
																										} else {
																											v838 = v885;
																											break 'b135;
																										}
																									} else {
																										v838 = v835;
																										break 'b135;
																									}
																								} else {
																									v838 = v835;
																									break 'b135;
																								}
																							}
																							'b140: {
																								sta_u32(add64(v196, cat_w(add_r(v771, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v813, v838);
																								v843 = ceq_r(v838, splat(4294967295u32 as u32));
																								v844 = ceq_r(v802, splat(0u32 as u32));
																								v846 = and_r(v843, v844);
																								v847 = and_r(v813, v846);
																								v849 = bsl_r(v847, add_r(v750, splat(1u32 as u32)), v750);
																								v852 = add64(v196, cat_w(add_r(v771, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
																								v853 = lda_u32(v852, v813);
																								v855 = cgt_r(v853, v751);
																								v856 = and_r(v813, v855);
																								v857 = lda_u32(v852, v856);
																								v858 = bsl_r(v856, v857, v751);
																								v859 = v844;
																								v860 = and_r(v813, v859);
																								v861 = bic_r(v813, v859);
																								v862 = any(&v860);
																								if v862 {
																									v895 = bsl_r(v860, add_r(v752, splat(1u32 as u32)), v752);
																									sta_u32(add64(v196, cat_w(add_r(v205, mul_r(splat(4u32 as u32), v752)), R([vdupq_n_u32(0); 1]))), v860, v766);
																									v903 = v895;
																									break 'b140;
																								} else {
																									v903 = v752;
																									break 'b140;
																								}
																							}
																							'b145: {
																								v904 = any(&v861);
																								if v904 {
																									'b146: {
																										v907 = ceq_r(v802, splat(1u32 as u32));
																										v908 = and_r(v861, v907);
																										v909 = bic_r(v861, v907);
																										v910 = any(&v908);
																										if v910 {
																											v919 = bsl_r(v908, add_r(v753, splat(1u32 as u32)), v753);
																											sta_u32(add64(v196, cat_w(add_r(v636, mul_r(splat(4u32 as u32), v753)), R([vdupq_n_u32(0); 1]))), v908, v766);
																											v927 = v919;
																											break 'b146;
																										} else {
																											v927 = v753;
																											break 'b146;
																										}
																									}
																									v928 = any(&v909);
																									if v928 {
																										'b159: {
																											v930 = ceq_r(v802, splat(2u32 as u32));
																											v931 = v930;
																											v932 = and_r(v909, v931);
																											v933 = any(&v932);
																											if v933 {
																												'b164: {
																													v939 = lda_u32(add64(v196, cat_w(add_r(v776, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v932);
																													v940 = lda_u32(v818, v932);
																													v941 = ceq_r(v939, v940);
																													v942 = v941;
																													v943 = bic_r(v932, v942);
																													v944 = any(&v943);
																													if v944 {
																														v953 = (l64(v196)[first(&v943)] as u64);
																														v954 = (words1(v197)[first(&v943)] as u32);
																														v955 = (words1(v203)[first(&v943)] as u32);
																														v956 = (words1(v939)[first(&v943)] as u32);
																														v957 = (words1(v940)[first(&v943)] as u32);
																														v958 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v943, v953, v954, v955, v956, v957);
																														v959 = bsl_r(v943, splat(if v958 { u32::MAX } else { 0 }), v941);
																														v962 = v959;
																														break 'b164;
																													} else {
																														v962 = v941;
																														break 'b164;
																													}
																												}
																												v963 = bsl_r(v932, v962, v930);
																												v947 = v963;
																												break 'b159;
																											} else {
																												v947 = v930;
																												break 'b159;
																											}
																										}
																										'b168: {
																											v948 = v947;
																											v949 = and_r(v909, v948);
																											v950 = bic_r(v909, v948);
																											v951 = any(&v949);
																											if v951 {
																												v966 = bsl_r(v949, add_r(v754, splat(1u32 as u32)), v754);
																												sta_u32(add64(v196, cat_w(add_r(v638, mul_r(splat(4u32 as u32), v754)), R([vdupq_n_u32(0); 1]))), v949, v766);
																												v974 = v966;
																												break 'b168;
																											} else {
																												v974 = v754;
																												break 'b168;
																											}
																										}
																										v975 = any(&v950);
																										if v975 {
																											'b175: {
																												v977 = and_r(v950, v931);
																												v978 = bic_r(v950, v931);
																												v979 = any(&v977);
																												if v979 {
																													v983 = bsl_r(v977, add_r(v755, splat(1u32 as u32)), v755);
																													sta_u32(add64(v196, cat_w(add_r(v638, mul_r(splat(4u32 as u32), v755)), R([vdupq_n_u32(0); 1]))), v977, v766);
																													v991 = v983;
																													break 'b175;
																												} else {
																													v991 = v755;
																													break 'b175;
																												}
																											}
																											v992 = any(&v978);
																											if v992 {
																												v995 = bsl_r(v978, add_r(v756, splat(1u32 as u32)), v756);
																												sta_u32(add64(v196, cat_w(add_r(v640, mul_r(splat(4u32 as u32), v756)), R([vdupq_n_u32(0); 1]))), v978, v766);
																												(v913, v914, v915, v916) = (v927, v974, v991, v995);
																												break 'b145;
																											} else {
																												(v913, v914, v915, v916) = (v927, v974, v991, v756);
																												break 'b145;
																											}
																										} else {
																											(v913, v914, v915, v916) = (v927, v974, v755, v756);
																											break 'b145;
																										}
																									} else {
																										(v913, v914, v915, v916) = (v927, v754, v755, v756);
																										break 'b145;
																									}
																								} else {
																									(v913, v914, v915, v916) = (v753, v754, v755, v756);
																									break 'b145;
																								}
																							}
																							(v1003, v1004, v1005, v1006) = (v813, splat(0u32 as u32), v776, v757);
																							'l147: loop {
																								'b156: {
																									v1007 = any(&v1003);
																									if v1007 {
																										v1013 = clt_r(v1004, v775);
																										v1014 = and_r(v1003, v1013);
																										v1015 = any(&v1014);
																										if v1015 {
																											'b167: {
																												v1020 = lda_u32(add64(v196, cat_w(v1005, R([vdupq_n_u32(0); 1]))), v1014);
																												v1024 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1028 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1032 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1036 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1037 = cne_r(v1020, splat(5u32 as u32));
																												v1039 = and_r(v1037, cne_r(v1020, splat(7u32 as u32)));
																												v1042 = and_r(v1039, ceq_r(and_r(v1032, splat(255u32 as u32)), splat(255u32 as u32)));
																												v1044 = and_r(v1042, cne_r(v1036, splat(0u32 as u32)));
																												v1045 = v1044;
																												v1046 = and_r(v1014, v1045);
																												v1047 = any(&v1046);
																												if v1047 {
																													v1051 = orr_r(v1028, R(core::array::from_fn(|r| vshlq_u32(v1036.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																													v1052 = (l64(v196)[first(&v1046)] as u64);
																													v1053 = (words1(v199)[first(&v1046)] as u32);
																													v1054 = (words1(v201)[first(&v1046)] as u32);
																													v1055 = (words1(v1024)[first(&v1046)] as u32);
																													v1056 = (words1(v1051)[first(&v1046)] as u32);
																													v1057 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1046, v1052, v1053, v1054, v1055, v1056);
																													v1058 = bsl_r(v1046, splat(if v1057 { u32::MAX } else { 0 }), v1044);
																													v1061 = v1058;
																													break 'b167;
																												} else {
																													v1061 = v1044;
																													break 'b167;
																												}
																											}
																											v1062 = v1061;
																											v1063 = and_r(v1014, v1062);
																											v1065 = bsl_r(v1063, add_r(v1006, splat(1u32 as u32)), v1006);
																											v1070 = bsl_r(v1014, add_r(v1005, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1028)))), v1005);
																											v1071 = bic_r(v1014, v171);
																											v1072 = any(&v1071);
																											if v1072 {
																												v1075 = bsl_r(v1071, add_r(v1004, splat(1u32 as u32)), v1004);
																												(v1003, v1004, v1005, v1006) = (v1071, v1075, v1070, v1065);
																												continue 'l147;
																											} else {
																												(v1009, v1010) = (v1070, v1065);
																												break 'b156;
																											}
																										} else {
																											(v1009, v1010) = (v1005, v1006);
																											break 'b156;
																										}
																									} else {
																										(v1009, v1010) = (v1005, v1006);
																										break 'b156;
																									}
																								}
																								if v730 {
																									v1080 = add64(v196, cat_w(add_r(v1009, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
																									v1081 = lda_u32(v1080, v813);
																									sta_u32(v1080, v813, orr_r(v1081, splat(16777216u32 as u32)));
																									(v822, v823, v824, v825, v826, v827, v828, v829) = (v849, v858, v903, v913, v914, v915, v916, v1010);
																									break 'b128;
																								} else {
																									(v822, v823, v824, v825, v826, v827, v828, v829) = (v849, v858, v903, v913, v914, v915, v916, v1010);
																									break 'b128;
																								}
																							}
																						}
																					} else {
																						(v822, v823, v824, v825, v826, v827, v828, v829) = (v750, v751, v752, v753, v754, v755, v756, v757);
																						break 'b128;
																					}
																				}
																				v830 = bic_r(v762, v171);
																				v831 = any(&v830);
																				if v831 {
																					v1087 = bsl_r(v830, add_r(v747, splat(1u32 as u32)), v747);
																					(v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757) = (v830, v1087, v802, v801, v822, v823, v824, v825, v826, v827, v828, v829);
																					continue 'l106;
																				} else {
																					(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v802, v801, v822, v823, v824, v825, v826, v827, v828, v829);
																					break 'b107;
																				}
																			} else {
																				(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v748, v749, v750, v751, v752, v753, v754, v755, v756, v757);
																				break 'b107;
																			}
																		} else {
																			(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v748, v749, v750, v751, v752, v753, v754, v755, v756, v757);
																			break 'b107;
																		}
																	}
																} else {
																	(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v649, v650, v651, v652, v653, v654, v655, v656, v657, v658);
																	break 'b107;
																}
															}
															v743 = bic_r(v671, v171);
															v744 = any(&v743);
															if v744 {
																v1091 = bsl_r(v743, add_r(v644, splat(1u32 as u32)), v644);
																(v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v743, v1091, v718, v719, v720, v721, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																continue 'l76;
															} else {
																(v661, v662, v663, v664, v665, v666, v667) = (v742, v718, v736, v735, v719, v720, v721);
																break 'b87;
															}
														} else {
															(v661, v662, v663, v664, v665, v666, v667) = (v658, v645, v652, v651, v646, v647, v648);
															break 'b87;
														}
													} else {
														(v661, v662, v663, v664, v665, v666, v667) = (v658, v645, v652, v651, v646, v647, v648);
														break 'b87;
													}
												}
												if v173 {
													'b102: {
														sta_u32(add64(v196, splat64(476u64 as u64)), v172, v661);
														sta_u32(add64(v196, splat64(460u64 as u64)), v172, v662);
														sta_u32(add64(v196, splat64(496u64 as u64)), v172, v663);
														sta_u32(add64(v196, splat64(500u64 as u64)), v172, v450);
														sta_u32(v204, v172, v205);
														sta_u32(add64(v196, splat64(512u64 as u64)), v172, v451);
														sta_u32(add64(v196, splat64(516u64 as u64)), v172, v636);
														sta_u32(add64(v196, splat64(520u64 as u64)), v172, v452);
														sta_u32(add64(v196, splat64(524u64 as u64)), v172, v638);
														sta_u32(add64(v196, splat64(528u64 as u64)), v172, v454);
														sta_u32(add64(v196, splat64(532u64 as u64)), v172, v640);
														sta_u32(add64(v196, splat64(508u64 as u64)), v172, v664);
														sta_u32(add64(v196, splat64(536u64 as u64)), v172, v453);
														v1120 = cne_r(v665, splat(0u32 as u32));
														v1121 = and_r(v172, v1120);
														v1122 = any(&v1121);
														if v1122 {
															sta_u32(add64(v196, splat64(464u64 as u64)), v1121, v665);
															sta_u32(add64(v196, splat64(468u64 as u64)), v1121, v666);
															sta_u32(add64(v196, splat64(472u64 as u64)), v1121, v667);
															break 'b102;
														} else {
															break 'b102;
														}
													}
													v1133 = add64(v133, splat64(408u64 as u64));
													v1135 = lda_u32(add64(v196, splat64(492u64 as u64)), v172);
													sta_u32(v1133, v172, sub_r(v1135, splat(320u32 as u32)));
													v1139 = cne_r(v662, splat(0u32 as u32));
													v1140 = and_r(v172, v1139);
													v1141 = any(&v1140);
													if v1141 {
														v1143 = add64(v133, splat64(360u64 as u64));
														sta_u32(v1143, v1140, orr_r(splat(2147483648u32 as u32), v665));
														return ;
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
								}
							}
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
		if583636a00e11169(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v28, a0, a1, a2, v88, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d7f8f56b15f7e0f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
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
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: bool;
	let mut v140: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 38400);
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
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
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					v132 = splat(if v131 { u32::MAX } else { 0 });
					v133 = and_r(v121, v132);
					v134 = v127.wrapping_add(328u64);
					v135 = (((base_on(&v133, (v134 as u64)) as u64)) as *const u64).read_unaligned();
					v137 = (v131 & ((v135 == v128)));
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v140 = v127.wrapping_add(344u64);
					v141 = splat(if v137 { u32::MAX } else { 0 });
					v142 = bic_r(v121, v141);
					v144 = (words1(bsl_r(v142, splat(0u32 as u32), splat(1u32 as u32)))[first(&v121)] as u32);
					(((v140 as u64)) as *mut u64).write_unaligned(((v144 as u64)));
					v148 = splat(if ((!v137)) { u32::MAX } else { 0 });
					v149 = and_r(v121, v148);
					v150 = any(&v149);
					if v150 {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v134 as u64)) as *mut u64).write_unaligned(0u64);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_wave`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d834b8bb1a14319(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d8bae135d9607e1(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = iab6e39c53fa5e9b2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = iab6e39c53fa5e9b2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

