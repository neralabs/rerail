//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie997f4db6aca6b6e(cx: Cx) {
	let mut v12: R<1>;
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
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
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
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 272);
		v47 = 0u32;
		v57 = 0u64;
		v59 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v99 = (cx.fp as u64 + 71168);
	{ let f = [(v99 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v97 as u64) as *mut u8, 176); }
	{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v96 as u64) as *mut u8, 176); }
	v102 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v18, v16, v93);
	if ((v102 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v106 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v18, v16, v102);
			v110 = v14.wrapping_add((((v102.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v113 = v15.wrapping_add(((v102.wrapping_mul(v61) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = v17.wrapping_add(v119);
			v121 = v18.wrapping_add(v119);
			v122 = v93.wrapping_sub(v106);
			v124 = ceq_r(v94, splat(0u32 as u32));
			v125 = any(&v124);
			if v125 {
				'b17: {
					v127 = v45.wrapping_add(0u64);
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
		v138 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v139 = (v138 != 0u32);
		if v139 {
			return;
		} else {
			'b28: {
				v168 = fla(cx.fp as u64 + 29184, 208);
				v169 = fla(cx.fp as u64 + 35840, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v96, v110, v113, false);
				v171 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v12, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v12, 208);
				v174 = fla(cx.fp as u64 + 42496, 64);
				v175 = v110.wrapping_add(4u64);
				v176 = (((v175 as u64)) as *const u32).read_unaligned();
				v177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v96, v176);
				v178 = fla(cx.fp as u64 + 29388, 208);
				v179 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v180 = (((cx.fp as u64 + 29388).wrapping_add(first(&v12) as u64 * 208)) as *const u32).read_unaligned();
				v181 = fla(cx.fp as u64 + 44544, 64);
				v183 = splat(if ((v177 == v177)) { u32::MAX } else { 0 });
				v184 = bic_r(v12, v183);
				v185 = any(&v184);
				if v185 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, splat64(v177 as u64), splat(v180 as u32));
					v188 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v12, 64);
					break 'b28;
				} else {
					id5b9d69bea2466c0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v177, v180);
					v192 = (cx.fp as u64 + 57344);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v192 as u64); 16], &v12, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v12, 64);
				v196 = (((v175 as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v96, v196);
				v198 = fla(cx.fp as u64 + 46848, 104);
				v200 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v96, v200);
				v202 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v12, 64);
				v204 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v205 = (((cx.fp as u64 + 54272).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v208 = fla(cx.fp as u64 + 50176, 104);
				v210 = splat(if ((v201 == v201)) { u32::MAX } else { 0 });
				v211 = bic_r(v12, v210);
				v212 = (l64(v168)[first(&v12)] as u64);
				v214 = eq64(v168, splat64(v212 as u64));
				v215 = bic_r(v12, v214);
				v216 = orr_r(v211, v215);
				v217 = any(&v216);
				if v217 {
					ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, splat64(v201 as u64), v168, splat(v207 as u32));
					v220 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v12, 104);
					break 'b31;
				} else {
					i5f3ae0846958dcbb(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v201, v212, v207);
					v224 = (cx.fp as u64 + 79872);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v224 as u64); 16], &v12, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v12, 104);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v12, 64);
				v229 = fla(cx.fp as u64 + 59904, 64);
				cpy(at((cx.fp as u64 + 59904), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v12, 64);
				v231 = ld_u64(((cx.fp as u64 + 59904)) as *const u8, iota(0), 64);
				v232 = (((cx.fp as u64 + 59904).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v234 = (((v232.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v234)) {
					(v237, v238, v239, v240, v241, v242, v243) = (0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
					'l34: loop {
						'b49: {
							v244 = add_r(splat(v237 as u32), v94);
							v246 = clt_r(v244, splat(v234 as u32));
							v247 = bic_r(v12, v246);
							v248 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v249 = fla(cx.fp as u64 + 54324, 64);
							v250 = ld_u32(((cx.fp as u64 + 54324)) as *const u8, iota(0), 64);
							v251 = mul_r(splat(4u32 as u32), v244);
							v255 = lda_u32(add64(v248, cat_w(add_r(v250, v251), R([vdupq_n_u32(0); 1]))), v246);
							v257 = bsl_r(v247, splat(0u32 as u32), bsl_r(v246, v255, v238));
							v258 = fla(cx.fp as u64 + 58880, 8);
							v259 = and_r(v94, splat(15));
							v260 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-4))));
							v261 = v95.checked_div(16u32).unwrap_or(0);
							if ((v261 <= 1u32)) {
								v272 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(16 * r), v.0[r]); } }
								(v277, v278, v279) = (v257, 1u32, v239);
								'l40: loop {
									v280 = { let v = words1(v277); let l = words1(splat(v278 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v281 = iota(cx.lid0 % 32);
									v283 = cge_r(v281, splat(v278 as u32));
									v284 = bic_r(v12, v283);
									v286 = bsl_r(v284, v277, bsl_r(v283, v280, v279));
									v288 = cge_r(v259, splat(v278 as u32));
									v290 = bsl_r(v288, add_r(v277, v286), v277);
									v291 = v278.wrapping_shl(1u32 as u32);
									if ((v291 < 16u32)) {
										(v277, v278, v279) = (v290, v291, v286);
										continue 'l40;
									} else {
										v295 = { let v = words1(v290); let l = words1(splat(15u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v295; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(16 * r), v.0[r]); } }
										v297 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v290, v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v300 = fla(cx.fp as u64 + 61700, 8);
										v301 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
										v302 = (((cx.fp as u64 + 61952).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v302 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v304 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v12, 8);
										(v307, v308, v309, v310) = (v286, v240, v241, v242);
										break 'b49;
									}
								}
							} else {
								v275 = fla(cx.fp as u64 + 61952, 4);
								(v317, v318, v319) = (v257, 1u32, v240);
								'l41: loop {
									v320 = { let v = words1(v317); let l = words1(splat(v318 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v321 = iota(cx.lid0 % 32);
									v323 = cge_r(v321, splat(v318 as u32));
									v324 = bic_r(v12, v323);
									v326 = bsl_r(v324, v317, bsl_r(v323, v320, v319));
									v328 = cge_r(v259, splat(v318 as u32));
									v330 = bsl_r(v328, add_r(v317, v326), v317);
									v331 = v318.wrapping_shl(1u32 as u32);
									if ((v331 < 16u32)) {
										(v317, v318, v319) = (v330, v331, v326);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v330; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(16 * r), v.0[r]); } }
											v337 = ceq_r(v259, splat(15u32 as u32));
											v338 = any(&v337);
											if v338 {
												v342 = add64(splat64(v45 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v343 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
												{ let i = words1(v260); stj_u32(v337, v343, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v261 <= 16u32)) {
												v351 = clt_r(v259, splat(v261 as u32));
												v352 = bic_r(v12, v351);
												v356 = ld_u32(base_on(&v351, 0u64.wrapping_add((v45 as u64))), ix_on(v351, v259), 4);
												v358 = bsl_r(v352, splat(0u32 as u32), bsl_r(v351, v356, v241));
												(v368, v369, v370) = (v358, 1u32, v242);
												'l70: loop {
													v371 = { let v = words1(v368); let l = words1(splat(v369 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v373 = cge_r(v321, splat(v369 as u32));
													v374 = bic_r(v12, v373);
													v376 = bsl_r(v374, v368, bsl_r(v373, v371, v370));
													v378 = cge_r(v259, splat(v369 as u32));
													v380 = bsl_r(v378, add_r(v368, v376), v368);
													v381 = v369.wrapping_shl(1u32 as u32);
													if ((v381 < 16u32)) {
														(v368, v369, v370) = (v380, v381, v376);
														continue 'l70;
													} else {
														v385 = fla(cx.fp as u64 + 61696, 8);
														v386 = sub_r(v380, v358);
														v388 = { let v = words1(v386); let l = words1(and_r(v260, splat(15u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v388, v389), v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v393 = fla(cx.fp as u64 + 61700, 8);
														v394 = { let v = words1(v380); let l = words1(splat(15u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
																		v420 = v45.wrapping_add((((v416 as u64)).wrapping_mul(4u64)));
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
														(((v45.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v425);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v400 = fla(cx.fp as u64 + 61696, 8);
												v404 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v260, 4);
												v405 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v404, v405), v257), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v409 = fla(cx.fp as u64 + 61700, 8);
												v413 = (((v45.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v413 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v361, v362) = (v241, v242);
												break 'b81;
											}
										}
										v364 = fla(cx.fp as u64 + 61696, 8);
										v365 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v12, 8);
										(v307, v308, v309, v310) = (v239, v326, v361, v362);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v311 = fla(cx.fp as u64 + 62976, 8);
							v312 = fla(cx.fp as u64 + 59136, 8);
							cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 62976), iota(0), 8), &v12, 8);
							cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v12, 8);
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
						v452 = (((cx.fp as u64 + 58884).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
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
				v267 = bic_r(v12, v266);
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
					v500 = i496c78faaa78519f(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v267, v197, v121, 1u32, ((v498 as u32)), v264);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v12, 64);
				v504 = fla(cx.fp as u64 + 56320, 104);
				cpy(at((cx.fp as u64 + 56320), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v12, 104);
				v506 = fla(cx.fp as u64 + 63488, 64);
				cpy(at((cx.fp as u64 + 63488), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v12, 64);
				v508 = ld_u64(((cx.fp as u64 + 63488)) as *const u8, iota(0), 64);
				v509 = (((cx.fp as u64 + 63488).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v511 = (((v509.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v514 = v511.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v514)) {
					(v517, v518, v519, v520, v521, v522) = (0u32, splat64(v57 as u64), splat(v47 as u32), splat(v47 as u32), splat64(v57 as u64), 0u64);
					'l52: loop {
						v523 = add_r(splat(v517 as u32), v94);
						v525 = clt_r(v523, splat(v514 as u32));
						v526 = bic_r(v12, v525);
						v527 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
						v528 = fla(cx.fp as u64 + 56332, 104);
						v529 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
						v530 = mul_r(splat(8u32 as u32), v523);
						v534 = lda_u64(add64(v527, cat_w(add_r(v529, v530), R([vdupq_n_u32(0); 1]))), v525);
						v536 = bsl_w(v526, splat64(0u64 as u64), bsl_w(v525, v534, v518));
						v537 = fla(cx.fp as u64 + 61696, 16);
						v538 = and_r(v94, splat(15));
						v539 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-4))));
						v540 = v95.checked_div(16u32).unwrap_or(0);
						(v546, v547, v548, v549) = (v536, 1u32, v519, v520);
						'l57: loop {
							v550 = lo::<1, 2>(v546);
							v551 = { let v = words1(v550); let l = words1(splat(v547 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v552 = iota(cx.lid0 % 32);
							v554 = cge_r(v552, splat(v547 as u32));
							v555 = bic_r(v12, v554);
							v557 = bsl_r(v555, v550, bsl_r(v554, v551, v548));
							v559 = lo::<1, 2>(shr64(v546, (32u64 as u32) % 64));
							v560 = { let v = words1(v559); let l = words1(splat(v547 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v562 = bsl_r(v555, v559, bsl_r(v554, v560, v549));
							v564 = shl64(cat_w(v562, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v566 = orr_r(v564, cat_w(v557, R([vdupq_n_u32(0); 1])));
							v568 = cge_r(v538, splat(v547 as u32));
							v570 = bsl_w(v568, add64(v546, v566), v546);
							v571 = v547.wrapping_shl(1u32 as u32);
							if ((v571 < 16u32)) {
								(v546, v547, v548, v549) = (v570, v571, v557, v562);
								continue 'l57;
							} else {
								'b80: {
									v576 = ceq_r(v538, splat(15u32 as u32));
									v577 = any(&v576);
									if v577 {
										v579 = mul_r(splat(2u32 as u32), v539);
										v582 = add64(splat64(v46 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v579); stj_u32(v576, (lo::<1, 2>(v570)), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v585 = add_r(v579, splat(1u32 as u32));
										v588 = add64(splat64(v46 as u64), mul64(cat_w(v585, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v585); stj_u32(v576, (lo::<1, 2>(shr64(v570, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v606 = (((v46.wrapping_add((((v601.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v608 = ((v606 as u64)).wrapping_shl(32u64 as u32);
											v612 = (((v46.wrapping_add((((v601 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v614 = (v608 | ((v612 as u64)));
											v616 = clt_r(splat(v597 as u32), v539);
											v617 = bic_r(v12, v616);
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
									cpy(at((cx.fp as u64 + 66560), iota(0), 16), at((cx.fp as u64 + 66048), iota(0), 16), &v12, 16);
									v637 = fla(cx.fp as u64 + 62208, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v12, 16);
									cpy(at((cx.fp as u64 + 61696), iota(0), 16), at((cx.fp as u64 + 62208), iota(0), 16), &v12, 16);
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
								v659 = (((cx.fp as u64 + 61704).wrapping_add(first(&v12) as u64 * 16)) as *const u64).read_unaligned();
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

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e248e4f6fed51c(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: u32, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: i32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v74: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v101: R<1>;
	let mut v116: bool;
	let mut v112: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v127: i32;
	let mut v144: R<1>;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v18 = (l64(a0)[first(&v4)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a3)[first(&v4)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a5)[first(&v4)] as u64);
		v29 = eq64(a5, splat64(v27 as u64));
		v30 = bic_r(v4, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, splat(a1 as u32), a2);
			v36 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
			v37 = and_r(v4, v36);
			v38 = bic_r(v4, v37);
			v39 = any(&v38);
			if v39 {
				v46 = lda_u32(add64(a3, splat64(336u64 as u64)), v38);
				v48 = lda_u32(add64(a3, splat64(332u64 as u64)), v38);
				v50 = clt_r(v46, v48);
				v51 = bic_r(v38, v50);
				v52 = bsl_r(v51, v48, v46);
				(v55, v56, v57, v58, v59) = (v38, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v37);
				'l6: loop {
					'b11: {
						v60 = any(&v55);
						if v60 {
							v68 = clt_r(v56, v52);
							v69 = and_r(v55, v68);
							v70 = any(&v69);
							if v70 {
								'b16: {
									v74 = lda_u64(add64(a3, splat64(600u64 as u64)), v69);
									v80 = lda_u32(add64(a3, add64(v74, cat_w(mul_r(splat(4u32 as u32), v56), R([vdupq_n_u32(0); 1])))), v69);
									v81 = bsl_r(v69, v80, v57);
									v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v83 = v82;
									v84 = and_r(v69, v83);
									v85 = any(&v84);
									if v85 {
										v88 = i7d97610481e03b40(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v84, a0, a1, a2, a3, v56, a4);
										v89 = bsl_r(v84, v88, v82);
										v92 = v89;
										break 'b16;
									} else {
										v92 = v82;
										break 'b16;
									}
								}
								v93 = v92;
								v94 = and_r(v69, v93);
								v95 = bsl_r(v94, splat(0u32 as u32), v58);
								v96 = orr_r(v59, v94);
								v97 = bic_r(v69, v96);
								v98 = any(&v97);
								if v98 {
									v101 = bsl_r(v97, add_r(v56, splat(1u32 as u32)), v56);
									(v55, v56, v57, v58, v59) = (v97, v101, v81, v95, v96);
									continue 'l6;
								} else {
									(v62, v63) = (v96, v95);
									break 'b11;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b11;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b11;
						}
					}
					v64 = bic_r(v38, v62);
					v65 = any(&v64);
					if v65 {
						'b22: {
							v105 = ne64(a5, splat64(0u64 as u64));
							v106 = and_r(v64, v105);
							v107 = any(&v106);
							if v107 {
								(v114, v115) = (v106, splat(0u32 as u32));
								'l21: loop {
									'b27: {
										v116 = any(&v114);
										if v116 {
											v132 = clt_r(v115, splat(a4 as u32));
											v133 = and_r(v114, v132);
											v134 = any(&v133);
											if v134 {
												v137 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v133, a0, splat(a1 as u32), a2, v115);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v133, a5, a6, v115, v137);
												v139 = bic_r(v133, v62);
												v140 = any(&v139);
												if v140 {
													v144 = bsl_r(v139, add_r(v115, splat(1u32 as u32)), v115);
													(v114, v115) = (v139, v144);
													continue 'l21;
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
									v118 = bic_r(v106, v62);
									v119 = ((-1i64 as i32) as u32);
									v121 = lda_u64(add64(a5, splat64(600u64 as u64)), v118);
									v126 = add64(a5, add64(v121, cat_w(mul_r(splat(4u32 as u32), a6), R([vdupq_n_u32(0); 1]))));
									v127 = (v119 as i32);
									sta_u32(v126, v118, splat(v127 as u32));
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v118, a5, a6, splat(v127 as u32));
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
						v112 = bsl_r(v64, splat(1u32 as u32), v63);
						v43 = v112;
						break 'b5;
					} else {
						v43 = v63;
						break 'b5;
					}
				}
			} else {
				v43 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i4729da2a5dea7ff0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, a1, a2, v22, a4, v27, a6);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e3f54d6fc0f936(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i18d5dd779241a891(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea2cbef1a93e8c1c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v179: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: R<1>;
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
			v34 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v35 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
				i980db000d105f057(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v37, v40, splat(0u32 as u32), splat(0u32 as u32));
				v51 = fla(cx.fp as u64 + 22016, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 22016), iota(0), 32), &v1, 32);
				break 'b5;
			} else {
				i71e89c14963d7615(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v42, v40, 0u32, 0u32);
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
				v97 = lda_u32(add64(v79, cat_w(add_r(add_r(v85, mul_r(add_r(mul_r(add_r(mul_r(v81, v87), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
				v101 = add64(v78, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1])));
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
				v137 = lda_u32(add64(v119, cat_w(add_r(add_r(v125, mul_r(add_r(mul_r(add_r(mul_r(v121, v127), v35), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v116);
				v139 = cgt_r(v106, splat(0u32 as u32));
				v140 = and_r(v116, v139);
				v141 = bic_r(v116, v139);
				v142 = any(&v140);
				if v142 {
					v146 = iabab0df28a3e861b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v36, sub_r(v106, splat(1u32 as u32)));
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
							v164 = iabab0df28a3e861b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v160, a0, v36, v153);
							v165 = ceq_r(v153, splat(0u32 as u32));
							v168 = orr_r(v165, ne64(v164, v154));
							v169 = and_r(v160, v168);
							v170 = any(&v169);
							if v170 {
								v173 = lda_u64(v37, v169);
								sta_u32(add64(v173, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 1]))), v169, v153);
								v179 = lda_u64(v37, v169);
								sta_u64(add64(v179, cat_w(add_r(v72, mul_r(splat(8u32 as u32), v155)), R([vdupq_n_u32(0); 1]))), v169, v164);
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
		i6f25645b9be67da6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1);
		return ;
	}
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea2d131ac00c5bce(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, false);
					v31 = fla(cx.fp as u64 + 54272, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 54272), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v11, a1, a2, false);
					v35 = fla(cx.fp as u64 + 54272, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 54272), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 37888, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 37888, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v61 = (((v40 as u64)) as *const u32).read_unaligned();
			v62 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v61 as u32));
			v63 = fla(cx.fp as u64 + 34816, 64);
			cpy(at((cx.fp as u64 + 34816), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v65 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 64);
			v67 = lda_u32(add64(v65, splat64(8u64 as u64)), v2);
			v69 = cne_r(v67, splat(0u32 as u32));
			v70 = bic_r(v2, v69);
			v71 = any(&v70);
			if v71 {
				'b14: {
					v73 = fla(cx.fp as u64 + 25088, 280);
					v74 = (l64(v22)[first(&v70)] as u64);
					v76 = eq64(v22, splat64(v74 as u64));
					v77 = bic_r(v70, v76);
					v78 = (l64(v62)[first(&v70)] as u64);
					v80 = eq64(v62, splat64(v78 as u64));
					v81 = bic_r(v70, v80);
					v82 = orr_r(v77, v81);
					v83 = any(&v82);
					if v83 {
						id9a80c87a1727abc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v70, v22, v62);
						v87 = fla(cx.fp as u64 + 58880, 280);
						cpy(at((cx.fp as u64 + 25088), iota(0), 280), at((cx.fp as u64 + 58880), iota(0), 280), &v70, 280);
						break 'b14;
					} else {
						i58e2c3bfe44824bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v70, v74, v78);
						v91 = (cx.fp as u64 + 58880);
						cpy(at((cx.fp as u64 + 25088), iota(0), 280), [(v91 as u64); 16], &v70, 280);
						break 'b14;
					}
				}
				v94 = fla(cx.fp as u64 + 34816, 280);
				cpy(at((cx.fp as u64 + 34816), iota(0), 280), at((cx.fp as u64 + 25088), iota(0), 280), &v70, 280);
				v96 = fla(cx.fp as u64 + 34828, 280);
				v97 = ld_u32(((cx.fp as u64 + 34828)) as *const u8, iota(0), 280);
				v98 = fla(cx.fp as u64 + 34840, 280);
				v99 = ld_u32(((cx.fp as u64 + 34840)) as *const u8, iota(0), 280);
				v100 = mul_r(v97, v99);
				v101 = fla(cx.fp as u64 + 34832, 280);
				v102 = ld_u32(((cx.fp as u64 + 34832)) as *const u8, iota(0), 280);
				v103 = fla(cx.fp as u64 + 34844, 280);
				v104 = ld_u32(((cx.fp as u64 + 34844)) as *const u8, iota(0), 280);
				v106 = add_r(v100, mul_r(v102, v104));
				v107 = fla(cx.fp as u64 + 34836, 280);
				v108 = ld_u32(((cx.fp as u64 + 34836)) as *const u8, iota(0), 280);
				v109 = fla(cx.fp as u64 + 34848, 280);
				v110 = ld_u32(((cx.fp as u64 + 34848)) as *const u8, iota(0), 280);
				v113 = bsl_r(v70, add_r(v106, mul_r(v108, v110)), splat(0u32 as u32));
				v28 = v113;
				break 'b5;
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i1dc58fd523330f1a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea608c86bb6d0027(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v56: bool;
	let mut v66: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			'b8: {
				v21 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v25 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v27 = and_r(clt_r(a2, v21), splat(1));
				v34 = cne_r(and_r(and_r(v27, and_r(clt_r(splat(a3 as u32), v25), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
				v35 = and_r(v3, v34);
				v36 = bic_r(v3, v34);
				v37 = any(&v35);
				if v37 {
					'b9: {
						v43 = if4f896c7e82efe25(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, a0, a1, a2, a3);
						v44 = bsl_r(v35, v43, splat(0u32 as u32));
						v45 = ie4d4d786bf72db8b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, a0, a1, a3);
						v49 = cne_r(and_r(ceq_r(v45, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v50 = and_r(v35, v49);
						v51 = bic_r(v35, v49);
						v52 = any(&v50);
						if v52 {
							v58 = lo::<1, 2>(a4);
							v59 = cat_w(v44, R([vdupq_n_u32(0); 1]));
							i8d33703a3d43d389(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v50, a0, v59, cat_w(v58, R([vdupq_n_u32(0); 1])));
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
							i0910280dc824f528(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v51, a0, cat_w(v44, R([vdupq_n_u32(0); 1])), a4);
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
				v78 = i59c6c8d74d4a2f3d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v36, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), 1u32);
				v79 = bsl_r(v36, splat(0u32 as u32), v55);
				v41 = v79;
				break 'b5;
			} else {
				v41 = v55;
				break 'b5;
			}
		} else {
			v39 = i9bad41e48e8d9ba8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3, a4);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea9cab5d507ca95e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v150: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u64;
	v36 = k;
	v81 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3 as u64)) as *const u32).read_unaligned();
	v85 = (cx.fp as u64 + 7936);
	v86 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v88 = (cx.fp as u64 + 37376);
	{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v86 as u64) as *mut u8, 176); }
	{ let f = [(v86 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v85 as u64) as *mut u8, 176); }
	v91 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v95 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v81) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v83) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v113 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(16u32) as u32), a28);
			v118 = (((v109.wrapping_add((((0u32.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v113, splat(v118 as u32));
			v120 = v119;
			v121 = bic_r(v36, v120);
			v122 = any(&v121);
			if v122 {
				'b8: {
					v125 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v126 = (v125 != 0u32);
					if v126 {
						v141 = splat(if v126 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v137 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v121, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v141 = v139;
						break 'b8;
					}
				}
				v142 = bsl_r(v121, v141, v119);
				v129 = v142;
				break 'b7;
			} else {
				v129 = v119;
				break 'b7;
			}
		}
		v130 = v129;
		v131 = and_r(v36, v130);
		v132 = bic_r(v36, v131);
		v133 = any(&v132);
		if v133 {
			v145 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v145);
			i4409db83efe9329f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v146, v102.wrapping_add(16u64), 16u32);
			v150 = (((v102.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v150.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v156 = v99.wrapping_add(8u64);
				v157 = (((v156 as u64)) as *const u32).read_unaligned();
				v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v157);
				(((v158.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v161 = (((v156 as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v161);
				(((v162.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v165 = (((v156 as u64)) as *const u32).read_unaligned();
				v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v165);
				(((v166.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v169 = (((v156 as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v169);
				(((v170.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v173 = (((v156 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v173);
				(((v174.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v177 = (((v156 as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v177);
				(((v178.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v181 = (((v156 as u64)) as *const u32).read_unaligned();
				v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v181);
				(((v182.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v185 = (((v156 as u64)) as *const u32).read_unaligned();
				v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v185);
				(((v186.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v189 = (((v156 as u64)) as *const u32).read_unaligned();
				v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v189);
				(((v190.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v193 = (((v156 as u64)) as *const u32).read_unaligned();
				v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v193);
				(((v194.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v197 = (((v156 as u64)) as *const u32).read_unaligned();
				v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v197);
				(((v198.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v201 = (((v156 as u64)) as *const u32).read_unaligned();
				v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v201);
				(((v202.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = (((v156 as u64)) as *const u32).read_unaligned();
				v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v205);
				(((v206.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v209 = (((v156 as u64)) as *const u32).read_unaligned();
				v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v209);
				(((v210.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v213 = (((v156 as u64)) as *const u32).read_unaligned();
				v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v213);
				(((v214.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v217 = (((v156 as u64)) as *const u32).read_unaligned();
				v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v217);
				(((v218.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v221 = (((v156 as u64)) as *const u32).read_unaligned();
				v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v221);
				(((v222.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v225 = (((v156 as u64)) as *const u32).read_unaligned();
				v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v225);
				(((v226.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v229 = (((v156 as u64)) as *const u32).read_unaligned();
				v230 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v229);
				(((v230.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v233 = (((v156 as u64)) as *const u32).read_unaligned();
				v234 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v233);
				(((v234.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v237 = (((v156 as u64)) as *const u32).read_unaligned();
				v238 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v237);
				(((v238.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v241 = (((v156 as u64)) as *const u32).read_unaligned();
				v242 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v241);
				(((v242.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v245 = (((v156 as u64)) as *const u32).read_unaligned();
				v246 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v245);
				(((v246.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v249 = (((v156 as u64)) as *const u32).read_unaligned();
				v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v249);
				(((v250.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v253 = (((v156 as u64)) as *const u32).read_unaligned();
				v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v253);
				(((v254.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v257 = (((v156 as u64)) as *const u32).read_unaligned();
				v258 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v257);
				(((v258.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v261 = (((v156 as u64)) as *const u32).read_unaligned();
				v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v261);
				(((v262.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v265 = (((v156 as u64)) as *const u32).read_unaligned();
				v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v265);
				(((v266.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v269 = (((v156 as u64)) as *const u32).read_unaligned();
				v270 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v269);
				(((v270.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v273 = (((v156 as u64)) as *const u32).read_unaligned();
				v274 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v273);
				(((v274.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v277 = (((v156 as u64)) as *const u32).read_unaligned();
				v278 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v277);
				(((v278.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v281 = (((v156 as u64)) as *const u32).read_unaligned();
				v282 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v281);
				(((v282.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v285 = (((v156 as u64)) as *const u32).read_unaligned();
				v286 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v285);
				v287 = (((v85 as u64)) as *const u64).read_unaligned();
				v288 = (((v156 as u64)) as *const u32).read_unaligned();
				v289 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v287, v288);
				v291 = (((v289.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v286, v291);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea9eeb5bde8641ec(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = i0a952b8a28d1e430(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = i0a952b8a28d1e430(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa5b3e0d64761d3(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i4a317ffb95112d62(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaf3097a8430c6e1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(v41, v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1])));
							v78 = ceq_r(v41, splat(3u32 as u32));
							v79 = and_r(v69, v78);
							v80 = bic_r(v69, v78);
							v81 = bsl_r(v79, splat(0u32 as u32), v42);
							v82 = any(&v80);
							if v82 {
								v85 = lda_u32(v29, v80);
								v86 = bsl_r(v80, v85, v43);
								v91 = bsl_r(v80, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, a1), v41))), v44);
								v94 = lda_u32(add64(a0, cat_w(v91, R([vdupq_n_u32(0); 1]))), v80);
								v95 = bsl_r(v80, v94, v81);
								(v98, v99, v100) = (v95, v86, v91);
								break 'b13;
							} else {
								(v98, v99, v100) = (v81, v43, v44);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v98);
						if v70 {
							v104 = bsl_r(v69, add_r(v41, splat(1u32 as u32)), v41);
							(v40, v41, v42, v43, v44) = (v69, v104, v98, v99, v100);
							continue 'l3;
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
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i1e7d79eab7a3b002(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb2cc95d47946562(cx: Cx) {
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
	ia395136ec4ebbc5e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb62985cb94680ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					ie9601eca27612266(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v95, 104);
				v166 = fla(cx.fp as u64 + 44288, 352);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					i4c92c282cde5d128(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				} else {
					ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v150, v167, v136, v176);
					v188 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v188 as u64); 16], &v95, 352);
					break 'b19;
				}
			}
			i82da9623b008792f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v166, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `text_ok`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb745a93df2ed586(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 768, 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla(cx.fp as u64 + 1024, 4);
						v35 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = ia942deb0852058fa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb8552a96620ec39(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i77fda4e273c9ab3e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebab039f3fe9a447(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	v5 = k;
	v46 = (l64(a3)[first(&v5)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v5, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 37888);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v5, v60);
		v62 = bic_r(v5, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v81 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v83 = bsl_w(v62, add64(splat64(a4 as u64), v81), splat64(a4 as u64));
				v85 = bsl_w(v62, add64(splat64(a5 as u64), v81), splat64(a5 as u64));
				v88 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v89 = lda_u32(a3, v62);
				v94 = lda_u32(add64(v83, mul64(cat_w(add_r(splat(0u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v95 = cge_r(v88, v94);
				v96 = v95;
				v97 = bic_r(v62, v96);
				v98 = any(&v97);
				if v98 {
					v102 = lda_u32(add64(v85, splat64(360u64 as u64)), v97);
					v103 = cne_r(v102, splat(0u32 as u32));
					v104 = v103;
					v105 = bic_r(v97, v104);
					v107 = lda_u32(add64(v85, splat64(364u64 as u64)), v105);
					v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
					v113 = v110;
					break 'b7;
				} else {
					v113 = v95;
					break 'b7;
				}
			}
			v114 = v113;
			v115 = and_r(v62, v114);
			v116 = orr_r(v61, v115);
			v117 = bic_r(v62, v116);
			v118 = any(&v117);
			if v118 {
				v121 = lda_u32(add64(v75, splat64(4u64 as u64)), v117);
				v122 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v117, v52, v121);
				v123 = mul_r(splat(8u32 as u32), v88);
				v129 = lda_u32(add64(v122, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v123, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v117);
				v131 = ceq_r(v129, splat(1u32 as u32));
				v132 = and_r(v117, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add64(v122, splat64(372u64 as u64));
					v142 = lda_u32(add64(v122, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v123, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v132);
					{ let a = l64(v136); let xs = words1(sub_r(splat(4294967295u32 as u32), v142)); let ys = [0; 16]; let b = bits(&v132); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
		i23f0ddd7af049b52(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_is_statement`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec00f003658494c8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = cne_r(a1, splat(0u32 as u32));
				v13 = v12;
				v14 = and_r(v0, v13);
				v15 = any(&v14);
				if v15 {
					v21 = add64(a0, splat64(8u64 as u64));
					v22 = lda_u64(v21, v14);
					v23 = add64(a0, splat64(32u64 as u64));
					v24 = lda_u64(v21, v14);
					v25 = i73590c07ccb19578(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v14, v22, v23, v24, a1);
					v27 = bsl_r(v14, ceq_r(v25, splat(0u32 as u32)), v12);
					v30 = v27;
					break 'b6;
				} else {
					v30 = v12;
					break 'b6;
				}
			}
			v31 = v30;
			v32 = and_r(v0, v31);
			v33 = any(&v32);
			if v33 {
				v35 = i463bfd845d9171a1(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v32, a0, a1);
				v36 = bsl_r(v32, v35, v30);
				v19 = v36;
				break 'b5;
			} else {
				v19 = v30;
				break 'b5;
			}
		} else {
			v17 = ib2ea162295443bcf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec05a74bc8d4f823(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7c362e682ba76f7e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

