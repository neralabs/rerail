//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81e82ce8977acbed(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u32;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v136: u32;
	let mut v137: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v140: bool;
	let mut v148: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v156: u32;
	let mut v150: i32;
	let mut v152: R<1>;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v226: u32;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v227: R<2>;
	let mut v228: u64;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: u32;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v238: R<2>;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v241: R<2>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v424: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: u32;
	let mut v448: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v438: R<2>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v456: R<2>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v463: R<1>;
	let mut v459: R<2>;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: R<1>;
	let mut v642: R<2>;
	let mut v643: u64;
	let mut v644: R<1>;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v647: u32;
	let mut v653: R<2>;
	let mut v654: u64;
	let mut v655: R<1>;
	let mut v656: u32;
	let mut v657: R<1>;
	let mut v658: u32;
	let mut v664: R<2>;
	let mut v665: u64;
	let mut v668: R<2>;
	let mut v669: u64;
	let mut v672: R<2>;
	let mut v673: u64;
	let mut v674: R<2>;
	let mut v675: R<1>;
	let mut v676: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: bool;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: u32;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v410: R<1>;
	let mut v479: R<1>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v686: R<2>;
	let mut v687: u64;
	let mut v689: u32;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v419: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: bool;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: u32;
	let mut v628: R<1>;
	let mut v699: R<2>;
	let mut v701: u32;
	let mut v702: u64;
	let mut v704: R<2>;
	let mut v705: u64;
	let mut v707: u32;
	let mut v708: R<2>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: u64;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v391: u32;
	let mut v366: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v375: R<2>;
	let mut v379: u32;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: u32;
	let mut v636: u32;
	let mut v637: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v554: R<1>;
	let mut v721: R<2>;
	let mut v725: u64;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v382: u32;
	let mut v383: u32;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v730: u64;
	let mut v731: u32;
	let mut v732: bool;
	let mut v386: u64;
	let mut v387: u32;
	let mut v389: u32;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v609: u32;
	let mut v584: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v593: R<2>;
	let mut v597: u32;
	let mut v740: R<1>;
	let mut v736: u32;
	let mut v738: R<1>;
	let mut v402: u32;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v600: u32;
	let mut v601: u32;
	let mut v742: i32;
	let mut v604: u64;
	let mut v605: u32;
	let mut v607: u32;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v620: u32;
	let mut v754: R<2>;
	let mut v758: u64;
	let mut v750: u32;
	let mut v751: bool;
	let mut v769: R<1>;
	let mut v765: u32;
	let mut v767: R<1>;
	let mut v771: i32;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v780: R<2>;
	let mut v784: u64;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = 0u32;
		v51 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v75 >= v80)) {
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
	v85 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v86 = iota(cx.lid0);
	v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v88 = (cx.fp as u64 + 16896);
	v89 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v91 = (cx.fp as u64 + 101376);
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v94);
			v102 = v10.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v11.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v13.wrapping_add(v111);
			v113 = v14.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v41.wrapping_add(0u64);
					v124 = (((v112.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = (v114 >= v124);
					if v125 {
						v139 = splat(if v125 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v136 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v137 = (v136 != 0u32);
							if v137 {
								v148 = splat(if v137 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v144 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v146 = bsl_r(v116, splat(if ((v144 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
								v148 = v146;
								break 'b24;
							}
						}
						v150 = (words1(and_r(v148, splat(1)))[first(&v116)] as i32);
						v152 = bsl_r(v116, splat(if ((v150 != 0)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
						v139 = v152;
						break 'b17;
					}
				}
				'b27: {
					v140 = (words1(v139)[first(&v116)] != 0);
					if v140 {
						v156 = 1u32;
						break 'b27;
					} else {
						v156 = 0u32;
						break 'b27;
					}
				}
				(((v119 as u64)) as *mut u32).write_unaligned(v156);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v130 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = fla(cx.fp as u64 + 29184, 208);
				v161 = fla(cx.fp as u64 + 35840, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v102, v105, false);
				v163 = fla(cx.fp as u64 + 103936, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 103936), &v8, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v8, 208);
				v166 = fla(cx.fp as u64 + 42496, 64);
				v167 = v102.wrapping_add(4u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v168);
				v170 = fla(cx.fp as u64 + 29388, 208);
				v171 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v172 = (((cx.fp as u64 + 29388).wrapping_add(first(&v8) as u64 * 208)) as *const u32).read_unaligned();
				v173 = fla(cx.fp as u64 + 44544, 64);
				v175 = splat(if ((v169 == v169)) { u32::MAX } else { 0 });
				v176 = bic_r(v8, v175);
				v177 = any(&v176);
				if v177 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, splat64(v169 as u64), splat(v172 as u32));
					v180 = fla(cx.fp as u64 + 87552, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 87552), &v8, 64);
					break 'b28;
				} else {
					if0673af4fd783d13(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v169, v172);
					v184 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v184 as u64); 8], &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v8, 64);
				v188 = (((v167 as u64)) as *const u32).read_unaligned();
				v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v188);
				v190 = fla(cx.fp as u64 + 84480, 64);
				cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v8, 64);
				v192 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v193 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v194 = fla(cx.fp as u64 + 84508, 64);
				v195 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v196 = (((cx.fp as u64 + 84508).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v197 = fla(cx.fp as u64 + 84492, 64);
				v198 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v199 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v199)) {
					(v202, v203, v204, v205, v206, v207, v208) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l31: loop {
						'b49: {
							v209 = add_r(splat(v202 as u32), v86);
							v211 = clt_r(v209, splat(v199 as u32));
							v212 = bic_r(v8, v211);
							v214 = add_r(splat(v196 as u32), mul_r(splat(4u32 as u32), v209));
							v216 = add64(splat64(v193 as u64), cat_w(v214, R([vdupq_n_u32(0); 1])));
							v217 = ld_u32(base_on(&v211, 0u64.wrapping_add((v193 as u64))), ix_on(v211, v214), 1);
							v219 = bsl_r(v212, splat(0u32 as u32), bsl_r(v211, v217, v203));
							v220 = fla(cx.fp as u64 + 91136, 8);
							v221 = and_r(v86, splat(7));
							v222 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-3))));
							v223 = v87.checked_div(8u32).unwrap_or(0);
							if ((v223 <= 1u32)) {
								v238 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
								(v243, v244, v245) = (v219, 1u32, v204);
								'l37: loop {
									v246 = { let v = words1(v243); let l = words1(splat(v244 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v247 = iota(cx.lid0 % 32);
									v249 = cge_r(v247, splat(v244 as u32));
									v250 = bic_r(v8, v249);
									v252 = bsl_r(v250, v243, bsl_r(v249, v246, v245));
									v254 = cge_r(v221, splat(v244 as u32));
									v256 = bsl_r(v254, add_r(v243, v252), v243);
									v257 = v244.wrapping_shl(1u32 as u32);
									if ((v257 < 8u32)) {
										(v243, v244, v245) = (v256, v257, v252);
										continue 'l37;
									} else {
										v261 = { let v = words1(v256); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v261; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
										v263 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v256, v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v266 = fla(cx.fp as u64 + 93956, 8);
										v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
										v268 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v268 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v270 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v273, v274, v275, v276) = (v252, v205, v206, v207);
										break 'b49;
									}
								}
							} else {
								v241 = fla(cx.fp as u64 + 94208, 4);
								(v283, v284, v285) = (v219, 1u32, v205);
								'l38: loop {
									v286 = { let v = words1(v283); let l = words1(splat(v284 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v287 = iota(cx.lid0 % 32);
									v289 = cge_r(v287, splat(v284 as u32));
									v290 = bic_r(v8, v289);
									v292 = bsl_r(v290, v283, bsl_r(v289, v286, v285));
									v294 = cge_r(v221, splat(v284 as u32));
									v296 = bsl_r(v294, add_r(v283, v292), v283);
									v297 = v284.wrapping_shl(1u32 as u32);
									if ((v297 < 8u32)) {
										(v283, v284, v285) = (v296, v297, v292);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v296; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
											v303 = ceq_r(v221, splat(7u32 as u32));
											v304 = any(&v303);
											if v304 {
												v308 = add64(splat64(v41 as u64), mul64(cat_w(v222, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v309 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(v222); stj_u32(v303, v309, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v223 <= 8u32)) {
												v317 = clt_r(v221, splat(v223 as u32));
												v318 = bic_r(v8, v317);
												v322 = ld_u32(base_on(&v317, 0u64.wrapping_add((v41 as u64))), ix_on(v317, v221), 4);
												v324 = bsl_r(v318, splat(0u32 as u32), bsl_r(v317, v322, v206));
												(v334, v335, v336) = (v324, 1u32, v207);
												'l73: loop {
													v337 = { let v = words1(v334); let l = words1(splat(v335 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v339 = cge_r(v287, splat(v335 as u32));
													v340 = bic_r(v8, v339);
													v342 = bsl_r(v340, v334, bsl_r(v339, v337, v336));
													v344 = cge_r(v221, splat(v335 as u32));
													v346 = bsl_r(v344, add_r(v334, v342), v334);
													v347 = v335.wrapping_shl(1u32 as u32);
													if ((v347 < 8u32)) {
														(v334, v335, v336) = (v346, v347, v342);
														continue 'l73;
													} else {
														v351 = fla(cx.fp as u64 + 93952, 8);
														v352 = sub_r(v346, v324);
														v354 = { let v = words1(v352); let l = words1(and_r(v222, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v355 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v354, v355), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v359 = fla(cx.fp as u64 + 93956, 8);
														v360 = { let v = words1(v346); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v360, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v327, v328) = (v324, v342);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v117 {
														'b94: {
															if v117 {
																if ((0u32 < v223)) {
																	(v382, v383) = (0u32, 0u32);
																	'l101: loop {
																		v386 = v41.wrapping_add((((v382 as u64)).wrapping_mul(4u64)));
																		v387 = (((v386 as u64)) as *const u32).read_unaligned();
																		(((v386 as u64)) as *mut u32).write_unaligned(v383);
																		v389 = v383.wrapping_add(v387);
																		if v117 {
																			v402 = v382.wrapping_add(1u32);
																			if v117 {
																				if ((v402 < v223)) {
																					(v382, v383) = (v402, v389);
																					continue 'l101;
																				} else {
																					v391 = v389;
																					break 'b94;
																				}
																			} else {
																				v391 = v389;
																				break 'b94;
																			}
																		} else {
																			v391 = v389;
																			break 'b94;
																		}
																	}
																} else {
																	v391 = 0u32;
																	break 'b94;
																}
															} else {
																v391 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v391);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v366 = fla(cx.fp as u64 + 93952, 8);
												v370 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v222, 4);
												v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v370, v371), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v375 = fla(cx.fp as u64 + 93956, 8);
												v379 = (((v41.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v379 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v327, v328) = (v206, v207);
												break 'b91;
											}
										}
										v330 = fla(cx.fp as u64 + 93952, 8);
										v331 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v273, v274, v275, v276) = (v204, v292, v327, v328);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v277 = fla(cx.fp as u64 + 95232, 8);
							v278 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v281 = any(&v211);
							if v281 {
								v410 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v214); stj_u32(v211, add_r(splat(v208 as u32), v410), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v415 = fla(cx.fp as u64 + 91140, 8);
						v416 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v417 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v418 = v208.wrapping_add(v417);
						v419 = v202.wrapping_add(v87);
						if ((v419 < v199)) {
							(v202, v203, v204, v205, v206, v207, v208) = (v419, v219, v273, v274, v275, v276, v418);
							continue 'l31;
						} else {
							v226 = v418;
							break 'b32;
						}
					}
				} else {
					v226 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v227 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v228 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v229 = fla(cx.fp as u64 + 84512, 64);
				v230 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 84512).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v232 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v424, v425, v426, v427, v428, v429, v430) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l39: loop {
						'b67: {
							v431 = add_r(splat(v424 as u32), v86);
							v433 = clt_r(v431, splat(v233 as u32));
							v434 = bic_r(v8, v433);
							v436 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v431));
							v438 = add64(splat64(v228 as u64), cat_w(v436, R([vdupq_n_u32(0); 1])));
							v439 = ld_u32(base_on(&v433, 0u64.wrapping_add((v228 as u64))), ix_on(v433, v436), 1);
							v441 = bsl_r(v434, splat(0u32 as u32), bsl_r(v433, v439, v425));
							v442 = fla(cx.fp as u64 + 91136, 8);
							v443 = and_r(v86, splat(7));
							v444 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-3))));
							v445 = v87.checked_div(8u32).unwrap_or(0);
							if ((v445 <= 1u32)) {
								v456 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
								(v461, v462, v463) = (v441, 1u32, v426);
								'l52: loop {
									v464 = { let v = words1(v461); let l = words1(splat(v462 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v465 = iota(cx.lid0 % 32);
									v467 = cge_r(v465, splat(v462 as u32));
									v468 = bic_r(v8, v467);
									v470 = bsl_r(v468, v461, bsl_r(v467, v464, v463));
									v472 = cge_r(v443, splat(v462 as u32));
									v474 = bsl_r(v472, add_r(v461, v470), v461);
									v475 = v462.wrapping_shl(1u32 as u32);
									if ((v475 < 8u32)) {
										(v461, v462, v463) = (v474, v475, v470);
										continue 'l52;
									} else {
										v479 = { let v = words1(v474); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v479; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
										v481 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v474, v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v484 = fla(cx.fp as u64 + 93956, 8);
										v485 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
										v486 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v486 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v488 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v491, v492, v493, v494) = (v470, v427, v428, v429);
										break 'b67;
									}
								}
							} else {
								v459 = fla(cx.fp as u64 + 94208, 4);
								(v501, v502, v503) = (v441, 1u32, v427);
								'l53: loop {
									v504 = { let v = words1(v501); let l = words1(splat(v502 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v505 = iota(cx.lid0 % 32);
									v507 = cge_r(v505, splat(v502 as u32));
									v508 = bic_r(v8, v507);
									v510 = bsl_r(v508, v501, bsl_r(v507, v504, v503));
									v512 = cge_r(v443, splat(v502 as u32));
									v514 = bsl_r(v512, add_r(v501, v510), v501);
									v515 = v502.wrapping_shl(1u32 as u32);
									if ((v515 < 8u32)) {
										(v501, v502, v503) = (v514, v515, v510);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v514; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
											v521 = ceq_r(v443, splat(7u32 as u32));
											v522 = any(&v521);
											if v522 {
												v526 = add64(splat64(v41 as u64), mul64(cat_w(v444, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v527 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(v444); stj_u32(v521, v527, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v445 <= 8u32)) {
												v535 = clt_r(v443, splat(v445 as u32));
												v536 = bic_r(v8, v535);
												v540 = ld_u32(base_on(&v535, 0u64.wrapping_add((v41 as u64))), ix_on(v535, v443), 4);
												v542 = bsl_r(v536, splat(0u32 as u32), bsl_r(v535, v540, v428));
												(v552, v553, v554) = (v542, 1u32, v429);
												'l97: loop {
													v555 = { let v = words1(v552); let l = words1(splat(v553 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v557 = cge_r(v505, splat(v553 as u32));
													v558 = bic_r(v8, v557);
													v560 = bsl_r(v558, v552, bsl_r(v557, v555, v554));
													v562 = cge_r(v443, splat(v553 as u32));
													v564 = bsl_r(v562, add_r(v552, v560), v552);
													v565 = v553.wrapping_shl(1u32 as u32);
													if ((v565 < 8u32)) {
														(v552, v553, v554) = (v564, v565, v560);
														continue 'l97;
													} else {
														v569 = fla(cx.fp as u64 + 93952, 8);
														v570 = sub_r(v564, v542);
														v572 = { let v = words1(v570); let l = words1(and_r(v444, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v573 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v572, v573), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v577 = fla(cx.fp as u64 + 93956, 8);
														v578 = { let v = words1(v564); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v578, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v545, v546) = (v542, v560);
														break 'b111;
													}
												}
											} else {
												'b106: {
													if v117 {
														'b114: {
															if v117 {
																if ((0u32 < v445)) {
																	(v600, v601) = (0u32, 0u32);
																	'l118: loop {
																		v604 = v41.wrapping_add((((v600 as u64)).wrapping_mul(4u64)));
																		v605 = (((v604 as u64)) as *const u32).read_unaligned();
																		(((v604 as u64)) as *mut u32).write_unaligned(v601);
																		v607 = v601.wrapping_add(v605);
																		if v117 {
																			v620 = v600.wrapping_add(1u32);
																			if v117 {
																				if ((v620 < v445)) {
																					(v600, v601) = (v620, v607);
																					continue 'l118;
																				} else {
																					v609 = v607;
																					break 'b114;
																				}
																			} else {
																				v609 = v607;
																				break 'b114;
																			}
																		} else {
																			v609 = v607;
																			break 'b114;
																		}
																	}
																} else {
																	v609 = 0u32;
																	break 'b114;
																}
															} else {
																v609 = 0u32;
																break 'b114;
															}
														}
														(((v41.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v609);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v584 = fla(cx.fp as u64 + 93952, 8);
												v588 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v444, 4);
												v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v588, v589), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v593 = fla(cx.fp as u64 + 93956, 8);
												v597 = (((v41.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v597 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v545, v546) = (v428, v429);
												break 'b111;
											}
										}
										v548 = fla(cx.fp as u64 + 93952, 8);
										v549 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v491, v492, v493, v494) = (v426, v510, v545, v546);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v495 = fla(cx.fp as u64 + 95232, 8);
							v496 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v499 = any(&v433);
							if v499 {
								v628 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v436); stj_u32(v433, add_r(splat(v430 as u32), v628), |j| ((0u64.wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v633 = fla(cx.fp as u64 + 91140, 8);
						v634 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v635 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v636 = v430.wrapping_add(v635);
						v637 = v424.wrapping_add(v87);
						if ((v637 < v233)) {
							(v424, v425, v426, v427, v428, v429, v430) = (v637, v441, v491, v492, v493, v494, v636);
							continue 'l39;
						} else {
							v448 = v636;
							break 'b40;
						}
					}
				} else {
					v448 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v449 = cne_r(v86, splat(0u32 as u32));
				v450 = v449;
				v451 = bic_r(v8, v450);
				v452 = any(&v451);
				if v452 {
					v642 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v643 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v644 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
					v645 = (((cx.fp as u64 + 84508).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v646 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v647 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v643.wrapping_add(((v645.wrapping_add(4u32.wrapping_mul(v647)) as u64))) as u64)) as *mut u32).write_unaligned(v226);
					v653 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v654 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v655 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
					v656 = (((cx.fp as u64 + 84512).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v657 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v658 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v654.wrapping_add(((v656.wrapping_add(4u32.wrapping_mul(v658)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					v664 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v665 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v665.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v226);
					v668 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v669 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v669.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v448);
					v672 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v673 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v674 = fla(cx.fp as u64 + 84528, 64);
					v675 = ld_u32(((cx.fp as u64 + 84528)) as *const u8, iota(0), 64);
					v676 = (((cx.fp as u64 + 84528).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v673.wrapping_add(((v676.wrapping_add(4u32.wrapping_mul(v226)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v452 {
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v451, 64);
					v686 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v687 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v689 = (((v687.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v691 = bsl_r(v451, splat(if ((v689 != 0u32)) { u32::MAX } else { 0 }), v449);
					v694 = v691;
					break 'b70;
				} else {
					v694 = v449;
					break 'b70;
				}
			}
			v695 = v694;
			v696 = bic_r(v8, v695);
			v697 = any(&v696);
			if v697 {
				'b100: {
					v699 = fla(cx.fp as u64 + 46848, 104);
					v701 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v702 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v88, v701);
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v696, 64);
					v704 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v705 = (((cx.fp as u64 + 84480).wrapping_add(first(&v696) as u64 * 64)) as *const u64).read_unaligned();
					v707 = (((v705.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v708 = fla(cx.fp as u64 + 50176, 104);
					v710 = splat(if ((v702 == v702)) { u32::MAX } else { 0 });
					v711 = bic_r(v696, v710);
					v712 = (l64(v160)[first(&v696)] as u64);
					v714 = eq64(v160, splat64(v712 as u64));
					v715 = bic_r(v696, v714);
					v716 = orr_r(v711, v715);
					v717 = any(&v716);
					if v717 {
						i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, splat64(v702 as u64), v160, splat(v707 as u32));
						v721 = fla(cx.fp as u64 + 110080, 104);
						cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 110080), &v696, 104);
						break 'b100;
					} else {
						i8cd61860242afed6(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v702, v712, v707);
						v725 = (cx.fp as u64 + 110080);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v725 as u64); 8], &v696, 104);
						break 'b100;
					}
				}
				'b115: {
					cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v696, 104);
					i848f8e43d51f47f2(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v166, v189, v699, 2u32, v113);
					v730 = v113.wrapping_add(360u64);
					v731 = (((v730 as u64)) as *const u32).read_unaligned();
					v732 = (v731 != 0u32);
					if v732 {
						v740 = splat(if v732 { u32::MAX } else { 0 });
						break 'b115;
					} else {
						v736 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v738 = bsl_r(v696, splat(if ((v736 != 0u32)) { u32::MAX } else { 0 }), splat(if v732 { u32::MAX } else { 0 }));
						v740 = v738;
						break 'b115;
					}
				}
				'b127: {
					v742 = (words1(and_r(v740, splat(1)))[first(&v696)] as i32);
					if ((!((v742 != 0)))) {
						'b130: {
							v746 = fla(cx.fp as u64 + 53504, 472);
							v747 = any(&v715);
							if v747 {
								ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
								v754 = fla(cx.fp as u64 + 121344, 472);
								cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 121344), &v696, 472);
								break 'b130;
							} else {
								i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
								v758 = (cx.fp as u64 + 121344);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), [(v758 as u64); 8], &v696, 472);
								break 'b130;
							}
						}
						iee99657205eb12ac(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v189, v746, v113);
						break 'b127;
					} else {
						break 'b127;
					}
				}
				'b135: {
					v750 = (((v730 as u64)) as *const u32).read_unaligned();
					v751 = (v750 != 0u32);
					if v751 {
						v769 = splat(if v751 { u32::MAX } else { 0 });
						break 'b135;
					} else {
						v765 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v767 = bsl_r(v696, splat(if ((v765 != 0u32)) { u32::MAX } else { 0 }), splat(if v751 { u32::MAX } else { 0 }));
						v769 = v767;
						break 'b135;
					}
				}
				v771 = (words1(and_r(v769, splat(1)))[first(&v696)] as i32);
				if ((!((v771 != 0)))) {
					'b140: {
						v775 = fla(cx.fp as u64 + 68608, 472);
						v776 = any(&v715);
						if v776 {
							ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
							v780 = fla(cx.fp as u64 + 121344, 472);
							cpyb((cx.fp as u64 + 68608), (cx.fp as u64 + 121344), &v696, 472);
							break 'b140;
						} else {
							i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
							v784 = (cx.fp as u64 + 121344);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), [(v784 as u64); 8], &v696, 472);
							break 'b140;
						}
					}
					i95e2cb86a60498f0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v189, v775, v113);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81f85c02ca0a4733(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v17: i32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v39: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v67: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v98: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v100: R<1>;
	let mut v136: R<1>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v17 = 0i32;
		v18 = (l64(a0)[first(&v4)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			(v34, v35, v36) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v53 = lda_u32(add64(a1, splat64(56u64 as u64)), v34);
						v55 = clt_r(v35, v53);
						v56 = and_r(v34, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, a1, a2, v35);
							v62 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, 0u64, 0u32, v36, v60);
							v63 = bsl_w(v56, v62, v36);
							if v57 {
								v67 = bsl_r(v56, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36) = (v56, v67, v63);
								continue 'l3;
							} else {
								v39 = v63;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v39, 24301u64);
				v41 = lda_u64(a0, v4);
				v43 = lda_u64(add64(v41, splat64(616u64 as u64)), v4);
				v45 = add64(v41, v43);
				v46 = lda_u64(a0, v4);
				v48 = lda_u32(add64(v46, splat64(632u64 as u64)), v4);
				v50 = and_r((lo::<1, 2>(v40)), v48);
				(v70, v71, v72, v73, v74) = (v4, v50, splat(v11 as u32), splat(v17 as u32), v8);
				'l12: loop {
					'b16: {
						v78 = { let a = l64(add64(v45, mul64(cat_w(v71, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v70); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v79 = bsl_r(v70, v78, v72);
						v81 = ceq_r(v79, splat(0u32 as u32));
						v82 = and_r(v70, v81);
						v83 = bsl_r(v82, splat((0i64 as i32) as u32), v73);
						v84 = orr_r(v74, v82);
						v85 = bic_r(v70, v84);
						v86 = any(&v85);
						if v86 {
							(v95, v96, v97) = (v85, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v98 = any(&v95);
									if v98 {
										v106 = lda_u32(add64(a1, splat64(56u64 as u64)), v95);
										v109 = and_r(clt_r(v96, v106), v97);
										v110 = and_r(v95, v109);
										v111 = any(&v110);
										if v111 {
											v114 = lda_u64(a0, v110);
											v116 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v110, v114, sub_r(v79, splat(1u32 as u32)), v96);
											v117 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v110, a1, a2, v96);
											v119 = bsl_r(v110, eq64(v116, v117), v97);
											v120 = bic_r(v110, v84);
											v121 = any(&v120);
											if v121 {
												v125 = bsl_r(v120, add_r(v96, splat(1u32 as u32)), v96);
												(v95, v96, v97) = (v120, v125, v119);
												continue 'l15;
											} else {
												v100 = v119;
												break 'b23;
											}
										} else {
											v100 = v97;
											break 'b23;
										}
									} else {
										v100 = v97;
										break 'b23;
									}
								}
								v101 = v100;
								v102 = and_r(v85, v101);
								v103 = any(&v102);
								if v103 {
									v128 = lda_u64(a0, v102);
									v129 = if5e2d9be170ab347(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v102, v128, v71);
									v130 = bsl_r(v102, v129, v83);
									v131 = orr_r(v84, v102);
									(v90, v91) = (v131, v130);
									break 'b16;
								} else {
									(v90, v91) = (v84, v83);
									break 'b16;
								}
							}
						} else {
							(v90, v91) = (v84, v83);
							break 'b16;
						}
					}
					v92 = bic_r(v70, v90);
					v93 = any(&v92);
					if v93 {
						v136 = bsl_r(v92, and_r(add_r(v71, splat(1u32 as u32)), v48), v71);
						if v93 {
							(v70, v71, v72, v73, v74) = (v92, v136, v79, v91, v90);
							continue 'l12;
						} else {
							v32 = v91;
							break 'b4;
						}
					} else {
						v32 = v91;
						break 'b4;
					}
				}
			}
		} else {
			v30 = ia780776e990c4696(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, v22, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81fead056982eef3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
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
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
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
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v224: R<2>;
	let mut v228: u64;
	let mut v233: R<1>;
	let mut v235: u32;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v287: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v312: bool;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v459: u32;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v371: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v379: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v502: R<1>;
	let mut v508: R<1>;
	let mut v514: R<1>;
	let mut v520: R<1>;
	let mut v522: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v528: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v546: R<2>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v403: u32;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v381: R<1>;
	let mut v383: u32;
	let mut v385: R<2>;
	let mut v390: R<2>;
	let mut v391: i32;
	let mut v395: R<1>;
	let mut v420: bool;
	let mut v416: R<1>;
	let mut v555: R<1>;
	let mut v557: R<2>;
	let mut v562: R<1>;
	let mut v568: R<1>;
	let mut v585: R<1>;
	let mut v589: R<1>;
	let mut v590: R<2>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v411: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v573: u32;
	let mut v574: u64;
	let mut v575: R<2>;
	let mut v577: R<1>;
	let mut v595: bool;
	let mut v440: u32;
	let mut v441: R<2>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v422: R<1>;
	let mut v425: R<2>;
	let mut v583: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v448: R<1>;
	let mut v607: u32;
	let mut v608: R<2>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v628: R<1>;
	let mut v631: R<1>;
	let mut v637: R<1>;
	let mut v639: R<2>;
	let mut v644: R<2>;
	let mut v645: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v651: u32;
	let mut v652: u64;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v668: u32;
	let mut v669: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v673: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 49664);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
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
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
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
				v174 = i879e570bba20ec17(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
				v175 = if3550eb71f0a25c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b17: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), v198, splat(v171 as u32));
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = fla(cx.fp as u64 + 23552, 48);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = fla(cx.fp as u64 + 25088, 48);
						v214 = splat(if ((v208 == v208)) { u32::MAX } else { 0 });
						v215 = bic_r(v187, v214);
						v217 = splat(if ((v211 == v211)) { u32::MAX } else { 0 });
						v218 = bic_r(v187, v217);
						v219 = orr_r(v215, v218);
						v220 = any(&v219);
						if v220 {
							i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, splat64(v208 as u64), splat64(v211 as u64), 5u32, v173, 2u32);
							v224 = fla(cx.fp as u64 + 35840, 48);
							cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 35840), &v187, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
							v228 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v228 as u64); 8], &v187, 48);
							break 'b17;
						}
					}
					'b22: {
						cpyb((cx.fp as u64 + 23552), (cx.fp as u64 + 25088), &v187, 48);
						v233 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v235 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v238 = add_r(add_r(splat(v235 as u32), mul_r(splat(128u32 as u32), v233)), splat(8u32 as u32));
						v241 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v238), 1);
						v242 = cne_r(v241, splat(0u32 as u32));
						v243 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
						v245 = cne_r(v243, splat(4294967295u32 as u32));
						v246 = and_r(v187, v245);
						v247 = any(&v246);
						if v247 {
							v249 = i50bb2028de88e1c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v246, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v171, v173);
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
									v269 = cat_w(v268, R([vdupq_n_u32(0); 1]));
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
										v292 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v283, v76, v291);
										(v310, v311) = (v283, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v312 = any(&v310);
												if v312 {
													v320 = clt_r(v311, v204);
													v321 = and_r(v310, v320);
													v322 = any(&v321);
													if v322 {
														v325 = (words1(v311)[first(&v321)] as u32);
														v326 = ibc5823ca82587d60(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v325);
														ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, v292, v200, v311, v326);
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
													v336 = ifd47d41151130bbb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, splat64(v76 as u64), splat64(v137 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, v292, v200, v204, v336);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v341 = eq64(v269, splat64((0i64 as i64) as u64));
											v342 = bic_r(v314, v341);
											v344 = bsl_r(v342, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v346 = lda_u64(add64(v292, splat64(600u64 as u64)), v314);
											v351 = add64(v292, add64(v346, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
											v352 = v344;
											sta_u32(v351, v314, v352);
											i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v314, v292, v200, v352);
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
										v356 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
										v357 = add_r(splat(5u32 as u32), v356);
										v361 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v307, v357), 4);
										v362 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v361);
										v364 = lt64s(splat64((0i64 as i64) as u64), v269);
										v365 = and_r(v307, v364);
										v366 = any(&v365);
										if v366 {
											(v377, v378) = (v365, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v379 = any(&v377);
													if v379 {
														v398 = clt_r(v378, v204);
														v399 = and_r(v377, v398);
														v400 = any(&v399);
														if v400 {
															v403 = (words1(v378)[first(&v399)] as u32);
															v404 = ibc5823ca82587d60(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v399, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v403);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v399, v362, v300, v378, v404);
															v406 = bic_r(v399, v306);
															v407 = any(&v406);
															if v407 {
																v411 = bsl_r(v406, add_r(v378, splat(1u32 as u32)), v378);
																(v377, v378) = (v406, v411);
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
												v381 = bic_r(v365, v306);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v381, v362, v300, v204, v269);
												v383 = ((-1i64 as i32) as u32);
												v385 = lda_u64(add64(v362, splat64(600u64 as u64)), v381);
												v390 = add64(v362, add64(v385, cat_w(mul_r(splat(4u32 as u32), v300), R([vdupq_n_u32(0); 1]))));
												v391 = (v383 as i32);
												sta_u32(v390, v381, splat(v391 as u32));
												i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v381, v362, v300, splat(v391 as u32));
												v395 = bsl_r(v381, add_r(v300, splat(1u32 as u32)), v300);
												v371 = v395;
												break 'b48;
											}
										} else {
											v371 = v300;
											break 'b48;
										}
									}
									'b63: {
										v373 = lt64s(splat64((0i64 as i64) as u64), v278);
										v374 = and_r(v307, v373);
										v375 = any(&v374);
										if v375 {
											(v418, v419) = (v374, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v420 = any(&v418);
													if v420 {
														v435 = clt_r(v419, v204);
														v436 = and_r(v418, v435);
														v437 = any(&v436);
														if v437 {
															v440 = (words1(v419)[first(&v436)] as u32);
															v441 = ibc5823ca82587d60(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v436, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v440);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v436, v362, v371, v419, v441);
															v443 = bic_r(v436, v306);
															v444 = any(&v443);
															if v444 {
																v448 = bsl_r(v443, add_r(v419, splat(1u32 as u32)), v419);
																(v418, v419) = (v443, v448);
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
												v422 = bic_r(v374, v306);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v362, v371, v204, v278);
												v425 = lda_u64(add64(v362, splat64(600u64 as u64)), v422);
												sta_u32(add64(v362, add64(v425, cat_w(mul_r(splat(4u32 as u32), v371), R([vdupq_n_u32(0); 1])))), v422, splat((1i64 as i32) as u32));
												i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v422, v362, v371, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v416 = orr_r(v306, v307);
									v258 = v416;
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
						v452 = ceq_r(v200, splat(268435455u32 as u32));
						v453 = and_r(v259, v452);
						v454 = orr_r(v258, v453);
						v455 = bic_r(v259, v454);
						v456 = any(&v455);
						if v456 {
							'b42: {
								v459 = (((v153 as u64)) as *const u32).read_unaligned();
								v463 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v459 as u32), v104), splat(2u32 as u32))));
								v466 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v455, v463), 1);
								v468 = v466;
								v469 = v242;
								v470 = and_r(v455, v469);
								v471 = fla(cx.fp as u64 + 23584, 48);
								v472 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v474 = and_r(v242, cne_r(v472, splat(0u32 as u32)));
								v475 = v474;
								v476 = and_r(v455, v475);
								v477 = any(&v476);
								if v477 {
									v480 = fla(cx.fp as u64 + 27392, 128);
									v481 = i02388a5a14d6656b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v476, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v480);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v484 = v468;
								v486 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v487 = and_r(v455, v486);
								v488 = any(&v487);
								if v488 {
									'b64: {
										v490 = (((v206 as u64)) as *const u32).read_unaligned();
										v491 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, v76, v490);
										v492 = i8a303bf913cd2140(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v174);
										v493 = mul_r(splat(8u32 as u32), v200);
										v496 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(0u32 as u32))));
										{ let i = words1(v496); stj_u32(v487, v174, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v502 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(1u32 as u32))));
										{ let i = words1(v502); stj_u32(v487, v492, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v508 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(2u32 as u32))));
										{ let i = words1(v508); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v514 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(3u32 as u32))));
										{ let i = words1(v514); stj_u32(v487, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v520 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(4u32 as u32))));
										v522 = add64(splat64(v491 as u64), cat_w(v520, R([vdupq_n_u32(0); 1])));
										v523 = and_r(v487, v475);
										v524 = bic_r(v487, v475);
										v525 = any(&v523);
										if v525 {
											v532 = mul_r(splat(8u32 as u32), v174);
											v535 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v532, splat(2u32 as u32))));
											v538 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v523, v535), 1);
											v541 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v532, splat(1u32 as u32))));
											v544 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v523, v541), 1);
											v546 = id1c0f2146ce7f6f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, v76, v538, v492, sub_r(v544, splat(1u32 as u32)));
											v547 = lo::<1, 2>(v546);
											v550 = v547;
											break 'b64;
										} else {
											v550 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words1(v520); stj_u32(v487, bsl_r(v524, splat(0u32 as u32), v550), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(5u32 as u32))));
										v557 = add64(splat64(v491 as u64), cat_w(v555, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v555); stj_u32(v487, bsl_r(v524, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v562 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(6u32 as u32))));
										{ let i = words1(v562); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v568 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(7u32 as u32))));
										{ let i = words1(v568); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v525 {
											v573 = (((v209 as u64)) as *const u32).read_unaligned();
											v574 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, v76, v573);
											v575 = fla(cx.fp as u64 + 27392, 128);
											v577 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											ib3fb15d6fe07759f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v574 as u64), v175, v575, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v577, add_r(v200, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v583 = orr_r(v454, v487);
									v528 = v583;
									break 'b58;
								} else {
									v528 = v454;
									break 'b58;
								}
							}
							v529 = bic_r(v455, v528);
							v530 = any(&v529);
							if v530 {
								v585 = add_r(splat(5u32 as u32), v175);
								v589 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v529, v585), 4);
								v590 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v529, v76, v589);
								(v593, v594) = (v529, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v595 = any(&v593);
										if v595 {
											v602 = clt_r(v594, v204);
											v603 = and_r(v593, v602);
											v604 = any(&v603);
											if v604 {
												v607 = (words1(v594)[first(&v603)] as u32);
												v608 = ibc5823ca82587d60(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v603, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v607);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v603, v590, v200, v594, v608);
												v610 = bic_r(v603, v528);
												v611 = any(&v610);
												if v611 {
													v615 = bsl_r(v610, add_r(v594, splat(1u32 as u32)), v594);
													(v593, v594) = (v610, v615);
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
										v597 = and_r(v529, v469);
										v598 = bic_r(v529, v469);
										v599 = any(&v597);
										if v599 {
											v618 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
											v619 = idc0ec219552c0662(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v199, v618, v171, v173);
											v622 = v619;
											break 'b89;
										} else {
											v622 = splat(v43 as u32);
											break 'b89;
										}
									}
									'b92: {
										v623 = bsl_r(v598, splat(4294967295u32 as u32), v622);
										if v599 {
											v628 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v623), splat(2u32 as u32))));
											v631 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v597, v628), 1);
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, v590, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v631), R([vdupq_n_u32(0); 1])));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									'b95: {
										v637 = v484;
										v639 = lda_u64(add64(v590, splat64(600u64 as u64)), v529);
										v644 = add64(v590, add64(v639, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
										v645 = v637;
										sta_u32(v644, v529, v645);
										i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v529, v590, v200, v645);
										v648 = and_r(v529, v475);
										v649 = any(&v648);
										if v649 {
											v651 = (((v209 as u64)) as *const u32).read_unaligned();
											v652 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v648, v76, v651);
											v653 = fla(cx.fp as u64 + 27392, 128);
											v654 = i8a303bf913cd2140(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v648, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v174);
											v655 = cne_r(v654, splat(4294967295u32 as u32));
											v656 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											ib3fb15d6fe07759f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v648, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v652 as u64), v175, v653, v204, v655, orr_r(v656, add_r(v200, splat(1u32 as u32))));
											break 'b95;
										} else {
											break 'b95;
										}
									}
									v664 = and_r(v474, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v665 = and_r(v529, v664);
									v666 = any(&v665);
									if v666 {
										v668 = (((v209 as u64)) as *const u32).read_unaligned();
										v669 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v665, v76, v668);
										v670 = (((v206 as u64)) as *const u32).read_unaligned();
										v671 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v665, v76, v670);
										v673 = (((v671.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										if2089b7461c2d26c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v665, splat64(v669 as u64), splat(v673 as u32), v175, v590, v200);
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

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81fee70c63afbb74(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v207: u32;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v218: u32;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v203: R<1>;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: u32;
	let mut v224: u32;
	let mut v229: u64;
	let mut v230: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v242: u64;
	let mut v243: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v368: u64;
	let mut v369: R<2>;
	let mut v370: u64;
	let mut v373: u64;
	let mut v374: R<2>;
	let mut v375: u64;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v338: bool;
	let mut v357: R<1>;
	let mut v340: u32;
	let mut v341: R<1>;
	let mut v346: R<1>;
	let mut v348: R<2>;
	let mut v353: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 41984);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148, v149, v150) = (v126, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v151 = any(&v144);
						if v151 {
							v158 = clt_r(v145, splat(v137 as u32));
							v159 = and_r(v144, v158);
							v160 = any(&v159);
							if v160 {
								'b23: {
									v164 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v165 = bsl_r(v159, splat(v164 as u32), v146);
									v170 = bsl_r(v159, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v165, v145), splat(3u32 as u32)))), v147);
									v173 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v159, v170), 1);
									v176 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
									v177 = and_r(v159, v176);
									v178 = bic_r(v159, v177);
									v179 = bic_r(v178, v125);
									v180 = any(&v179);
									if v180 {
										v183 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v179, splat64(v132 as u64), splat64(v135 as u64), v145, v141);
										v184 = v183;
										v185 = and_r(v179, v184);
										v186 = bic_r(v179, v184);
										v187 = and_r(v173, splat(268435455u32 as u32));
										v189 = bsl_r(v185, add_r(v148, v187), v148);
										v191 = bsl_r(v186, add_r(v149, v187), v149);
										v193 = bsl_r(v186, add_r(v150, splat(1u32 as u32)), v150);
										(v196, v197, v198) = (v189, v191, v193);
										break 'b23;
									} else {
										(v196, v197, v198) = (v148, v149, v150);
										break 'b23;
									}
								}
								v199 = bic_r(v159, v125);
								v200 = any(&v199);
								if v200 {
									v203 = bsl_r(v199, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148, v149, v150) = (v199, v203, v165, v170, v196, v197, v198);
									continue 'l13;
								} else {
									(v153, v154, v155) = (v197, v196, v198);
									break 'b18;
								}
							} else {
								(v153, v154, v155) = (v149, v148, v150);
								break 'b18;
							}
						} else {
							(v153, v154, v155) = (v149, v148, v150);
							break 'b18;
						}
					}
					if v127 {
						'b28: {
							v207 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v207 != 0u32)) {
								v218 = 0u32;
								break 'b28;
							} else {
								v213 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v213);
								v216 = (((v214.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v218 = v216;
								break 'b28;
							}
						}
						v219 = v77.wrapping_add(28u64);
						v220 = (((v219 as u64)) as *const u32).read_unaligned();
						v221 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v220);
						v223 = (((v221.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v224 = 4u32.wrapping_mul(v140);
						v229 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v224 as u32), add_r(splat(v218 as u32), v153))), R([vdupq_n_u32(0); 1])))[first(&v126)] as u64);
						v230 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v229);
						v232 = splat(if ((!v230)) { u32::MAX } else { 0 });
						v233 = and_r(v126, v232);
						v234 = orr_r(v125, v233);
						v235 = bic_r(v126, v234);
						v236 = any(&v235);
						if v236 {
							v242 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v224 as u32), add_r(splat(v223 as u32), v154))), R([vdupq_n_u32(0); 1])))[first(&v235)] as u64);
							v243 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v235, v88, 7u32, v242);
							v245 = splat(if ((!v243)) { u32::MAX } else { 0 });
							v246 = and_r(v235, v245);
							v247 = orr_r(v234, v246);
							v248 = bic_r(v235, v247);
							v249 = any(&v248);
							if v249 {
								v253 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v63, v253);
								v255 = (((v219 as u64)) as *const u32).read_unaligned();
								v256 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v63, v255);
								v258 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v63, v258);
								(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v248, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v223 as u32), splat(v43 as u32), splat(v43 as u32), splat(v218 as u32));
								'l33: loop {
									'b38: {
										v272 = any(&v262);
										if v272 {
											v278 = clt_r(v263, splat(v137 as u32));
											v279 = and_r(v262, v278);
											v280 = any(&v279);
											if v280 {
												'b45: {
													v283 = v135.wrapping_add(324u64);
													v284 = (((v283 as u64)) as *const u32).read_unaligned();
													v285 = bsl_r(v279, splat(v284 as u32), v264);
													v290 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v285, v263), splat(3u32 as u32)))), v265);
													v293 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v279, v290), 1);
													v296 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v293.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
													v297 = and_r(v279, v296);
													v298 = bic_r(v279, v297);
													v299 = bic_r(v298, v247);
													v300 = any(&v299);
													if v300 {
														'b46: {
															v303 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v299, splat64(v132 as u64), splat64(v135 as u64), v263, v141);
															v304 = v303;
															v305 = and_r(v299, v304);
															v306 = bic_r(v299, v304);
															v307 = any(&v305);
															if v307 {
																v319 = (((v283 as u64)) as *const u32).read_unaligned();
																v320 = bsl_r(v305, splat(v319 as u32), v266);
																v325 = bsl_r(v305, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v320, v263), splat(3u32 as u32)))), v267);
																v327 = add64(splat64(v135 as u64), cat_w(v325, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v325); stj_u32(v305, orr_r(splat(268435456u32 as u32), v268), |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v332 = bsl_r(v305, add_r(v268, and_r(v293, splat(268435455u32 as u32))), v268);
																(v335, v336, v337) = (v320, v325, v332);
																break 'b46;
															} else {
																(v335, v336, v337) = (v266, v267, v268);
																break 'b46;
															}
														}
														v338 = any(&v306);
														if v338 {
															v340 = (((v283 as u64)) as *const u32).read_unaligned();
															v341 = bsl_r(v306, splat(v340 as u32), v269);
															v346 = bsl_r(v306, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v341, v263), splat(3u32 as u32)))), v270);
															v348 = add64(splat64(v135 as u64), cat_w(v346, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v346); stj_u32(v306, orr_r(splat(268435456u32 as u32), v271), |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v353 = bsl_r(v306, add_r(v271, and_r(v293, splat(268435455u32 as u32))), v271);
															(v310, v311, v312, v313, v314, v315) = (v335, v336, v337, v341, v346, v353);
															break 'b45;
														} else {
															(v310, v311, v312, v313, v314, v315) = (v335, v336, v337, v269, v270, v271);
															break 'b45;
														}
													} else {
														(v310, v311, v312, v313, v314, v315) = (v266, v267, v268, v269, v270, v271);
														break 'b45;
													}
												}
												v316 = bic_r(v279, v247);
												v317 = any(&v316);
												if v317 {
													v357 = bsl_r(v316, add_r(v263, splat(1u32 as u32)), v263);
													(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v316, v357, v285, v290, v310, v311, v312, v313, v314, v315);
													continue 'l33;
												} else {
													(v274, v275) = (v315, v312);
													break 'b38;
												}
											} else {
												(v274, v275) = (v271, v268);
												break 'b38;
											}
										} else {
											(v274, v275) = (v271, v268);
											break 'b38;
										}
									}
									if v249 {
										(((v254.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v274)[last(&v248)] as u32));
										(((v254.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
										(((v256.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v275)[last(&v248)] as u32));
										(((v256.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
										v368 = v259.wrapping_add(336u64);
										v369 = cat_w(v155, R([vdupq_n_u32(0); 1]));
										v370 = (((v368 as u64)) as *const u64).read_unaligned();
										(((v368 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v370 as u64), v369))[last(&v248)] as u64));
										v373 = v259.wrapping_add(328u64);
										v374 = cat_w(v153, R([vdupq_n_u32(0); 1]));
										v375 = (((v373 as u64)) as *const u64).read_unaligned();
										(((v373 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v375 as u64), v374))[last(&v248)] as u64));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82141349528a2365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82186be646496ddc(cx: Cx) {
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
	i695a08adbd592be5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i822c9ec235008135(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ie8761b2a2af58519(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8238a1fbb0f6a8ce(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82707bd2c1e110d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	v1 = k;
	v8 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = ia33283cf07538227(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8274eb387664b699(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25088, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28416, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		} else {
			ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		}
	}
	'b9: {
		cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
		v68 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
		v72 = cne_r(v70, splat(0u32 as u32));
		v73 = bic_r(v2, v72);
		v74 = any(&v73);
		if v74 {
			v76 = fla(cx.fp as u64 + 25188, 104);
			v77 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v79 = cne_r(v77, splat(0u32 as u32));
			v80 = and_r(v73, v79);
			v81 = bic_r(v73, v79);
			v82 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
			v83 = fla(cx.fp as u64 + 25148, 104);
			v84 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
			v88 = lda_u32(add64(v82, cat_w(add_r(v84, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v80);
			v90 = bsl_r(v73, bsl_r(v81, splat(0u32 as u32), v88), splat(0u32 as u32));
			v93 = v90;
			break 'b9;
		} else {
			v93 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v93;
}

