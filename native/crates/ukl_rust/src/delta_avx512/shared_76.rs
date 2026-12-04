//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae117463e801e435(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v41: u32;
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
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v41 = 0u32;
		v51 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v91 = (cx.fp as u64 + 101376);
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v13, v11, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v13, v11, v94);
			v102 = v9.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v10.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v12.wrapping_add(v111);
			v113 = v13.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v40.wrapping_add(0u64);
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
		v130 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = fla(cx.fp as u64 + 29184, 208);
				v161 = fla(cx.fp as u64 + 35840, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v88, v102, v105, true);
				v163 = fla(cx.fp as u64 + 103936, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 103936), &v7, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v7, 208);
				v166 = fla(cx.fp as u64 + 42496, 64);
				v167 = v102.wrapping_add(4u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v88, v168);
				v170 = fla(cx.fp as u64 + 29388, 208);
				v171 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v172 = (((cx.fp as u64 + 29388).wrapping_add(first(&v7) as u64 * 208)) as *const u32).read_unaligned();
				v173 = fla(cx.fp as u64 + 44544, 64);
				v175 = splat(if ((v169 == v169)) { u32::MAX } else { 0 });
				v176 = bic_r(v7, v175);
				v177 = any(&v176);
				if v177 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, splat64(v169 as u64), splat(v172 as u32));
					v180 = fla(cx.fp as u64 + 87552, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 87552), &v7, 64);
					break 'b28;
				} else {
					id5b9d69bea2466c0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v169, v172);
					v184 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v184 as u64); 16], &v7, 64);
					break 'b28;
				}
			}
			'b32: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v7, 64);
				v188 = (((v167 as u64)) as *const u32).read_unaligned();
				v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v88, v188);
				v190 = fla(cx.fp as u64 + 84480, 64);
				cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v7, 64);
				v192 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v193 = (((cx.fp as u64 + 84480).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v194 = fla(cx.fp as u64 + 84508, 64);
				v195 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v196 = (((cx.fp as u64 + 84508).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v197 = fla(cx.fp as u64 + 84492, 64);
				v198 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v199 = (((cx.fp as u64 + 84492).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v199)) {
					(v202, v203, v204, v205, v206, v207, v208) = (0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), 0u32);
					'l31: loop {
						'b49: {
							v209 = add_r(splat(v202 as u32), v86);
							v211 = clt_r(v209, splat(v199 as u32));
							v212 = bic_r(v7, v211);
							v214 = add_r(splat(v196 as u32), mul_r(splat(4u32 as u32), v209));
							v216 = add64(splat64(v193 as u64), cat_w(v214, R([vdupq_n_u32(0); 1])));
							v217 = ld_u32(base_on(&v211, 0u64.wrapping_add((v193 as u64))), ix_on(v211, v214), 1);
							v219 = bsl_r(v212, splat(0u32 as u32), bsl_r(v211, v217, v203));
							v220 = fla(cx.fp as u64 + 91136, 8);
							v221 = and_r(v86, splat(15));
							v222 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
							v223 = v87.checked_div(16u32).unwrap_or(0);
							if ((v223 <= 1u32)) {
								v238 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
								(v243, v244, v245) = (v219, 1u32, v204);
								'l37: loop {
									v246 = { let v = words1(v243); let l = words1(splat(v244 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v247 = iota(cx.lid0 % 32);
									v249 = cge_r(v247, splat(v244 as u32));
									v250 = bic_r(v7, v249);
									v252 = bsl_r(v250, v243, bsl_r(v249, v246, v245));
									v254 = cge_r(v221, splat(v244 as u32));
									v256 = bsl_r(v254, add_r(v243, v252), v243);
									v257 = v244.wrapping_shl(1u32 as u32);
									if ((v257 < 16u32)) {
										(v243, v244, v245) = (v256, v257, v252);
										continue 'l37;
									} else {
										v261 = { let v = words1(v256); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v261; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
										v263 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v256, v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v266 = fla(cx.fp as u64 + 93956, 8);
										v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
										v268 = (((cx.fp as u64 + 94208).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v268 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v270 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v7, 8);
										(v273, v274, v275, v276) = (v252, v205, v206, v207);
										break 'b49;
									}
								}
							} else {
								v241 = fla(cx.fp as u64 + 94208, 4);
								(v283, v284, v285) = (v219, 1u32, v205);
								'l38: loop {
									v286 = { let v = words1(v283); let l = words1(splat(v284 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v287 = iota(cx.lid0 % 32);
									v289 = cge_r(v287, splat(v284 as u32));
									v290 = bic_r(v7, v289);
									v292 = bsl_r(v290, v283, bsl_r(v289, v286, v285));
									v294 = cge_r(v221, splat(v284 as u32));
									v296 = bsl_r(v294, add_r(v283, v292), v283);
									v297 = v284.wrapping_shl(1u32 as u32);
									if ((v297 < 16u32)) {
										(v283, v284, v285) = (v296, v297, v292);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v296; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
											v303 = ceq_r(v221, splat(15u32 as u32));
											v304 = any(&v303);
											if v304 {
												v308 = add64(splat64(v40 as u64), mul64(cat_w(v222, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v309 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(v222); stj_u32(v303, v309, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v223 <= 16u32)) {
												v317 = clt_r(v221, splat(v223 as u32));
												v318 = bic_r(v7, v317);
												v322 = ld_u32(base_on(&v317, 0u64.wrapping_add((v40 as u64))), ix_on(v317, v221), 4);
												v324 = bsl_r(v318, splat(0u32 as u32), bsl_r(v317, v322, v206));
												(v334, v335, v336) = (v324, 1u32, v207);
												'l73: loop {
													v337 = { let v = words1(v334); let l = words1(splat(v335 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v339 = cge_r(v287, splat(v335 as u32));
													v340 = bic_r(v7, v339);
													v342 = bsl_r(v340, v334, bsl_r(v339, v337, v336));
													v344 = cge_r(v221, splat(v335 as u32));
													v346 = bsl_r(v344, add_r(v334, v342), v334);
													v347 = v335.wrapping_shl(1u32 as u32);
													if ((v347 < 16u32)) {
														(v334, v335, v336) = (v346, v347, v342);
														continue 'l73;
													} else {
														v351 = fla(cx.fp as u64 + 93952, 8);
														v352 = sub_r(v346, v324);
														v354 = { let v = words1(v352); let l = words1(and_r(v222, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v355 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v354, v355), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v359 = fla(cx.fp as u64 + 93956, 8);
														v360 = { let v = words1(v346); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
																		v386 = v40.wrapping_add((((v382 as u64)).wrapping_mul(4u64)));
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
														(((v40.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v391);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v366 = fla(cx.fp as u64 + 93952, 8);
												v370 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v222, 4);
												v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v370, v371), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v375 = fla(cx.fp as u64 + 93956, 8);
												v379 = (((v40.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v379 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v327, v328) = (v206, v207);
												break 'b91;
											}
										}
										v330 = fla(cx.fp as u64 + 93952, 8);
										v331 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v7, 8);
										(v273, v274, v275, v276) = (v204, v292, v327, v328);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v277 = fla(cx.fp as u64 + 95232, 8);
							v278 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v7, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v7, 8);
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
						v417 = (((cx.fp as u64 + 91140).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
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
				v228 = (((cx.fp as u64 + 84480).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v229 = fla(cx.fp as u64 + 84512, 64);
				v230 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 84512).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v232 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 84492).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v424, v425, v426, v427, v428, v429, v430) = (0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), 0u32);
					'l39: loop {
						'b67: {
							v431 = add_r(splat(v424 as u32), v86);
							v433 = clt_r(v431, splat(v233 as u32));
							v434 = bic_r(v7, v433);
							v436 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v431));
							v438 = add64(splat64(v228 as u64), cat_w(v436, R([vdupq_n_u32(0); 1])));
							v439 = ld_u32(base_on(&v433, 0u64.wrapping_add((v228 as u64))), ix_on(v433, v436), 1);
							v441 = bsl_r(v434, splat(0u32 as u32), bsl_r(v433, v439, v425));
							v442 = fla(cx.fp as u64 + 91136, 8);
							v443 = and_r(v86, splat(15));
							v444 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
							v445 = v87.checked_div(16u32).unwrap_or(0);
							if ((v445 <= 1u32)) {
								v456 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
								(v461, v462, v463) = (v441, 1u32, v426);
								'l52: loop {
									v464 = { let v = words1(v461); let l = words1(splat(v462 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v465 = iota(cx.lid0 % 32);
									v467 = cge_r(v465, splat(v462 as u32));
									v468 = bic_r(v7, v467);
									v470 = bsl_r(v468, v461, bsl_r(v467, v464, v463));
									v472 = cge_r(v443, splat(v462 as u32));
									v474 = bsl_r(v472, add_r(v461, v470), v461);
									v475 = v462.wrapping_shl(1u32 as u32);
									if ((v475 < 16u32)) {
										(v461, v462, v463) = (v474, v475, v470);
										continue 'l52;
									} else {
										v479 = { let v = words1(v474); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v479; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
										v481 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v474, v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v484 = fla(cx.fp as u64 + 93956, 8);
										v485 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
										v486 = (((cx.fp as u64 + 94208).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v486 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v488 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v7, 8);
										(v491, v492, v493, v494) = (v470, v427, v428, v429);
										break 'b67;
									}
								}
							} else {
								v459 = fla(cx.fp as u64 + 94208, 4);
								(v501, v502, v503) = (v441, 1u32, v427);
								'l53: loop {
									v504 = { let v = words1(v501); let l = words1(splat(v502 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v505 = iota(cx.lid0 % 32);
									v507 = cge_r(v505, splat(v502 as u32));
									v508 = bic_r(v7, v507);
									v510 = bsl_r(v508, v501, bsl_r(v507, v504, v503));
									v512 = cge_r(v443, splat(v502 as u32));
									v514 = bsl_r(v512, add_r(v501, v510), v501);
									v515 = v502.wrapping_shl(1u32 as u32);
									if ((v515 < 16u32)) {
										(v501, v502, v503) = (v514, v515, v510);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v514; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
											v521 = ceq_r(v443, splat(15u32 as u32));
											v522 = any(&v521);
											if v522 {
												v526 = add64(splat64(v40 as u64), mul64(cat_w(v444, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v527 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(v444); stj_u32(v521, v527, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v445 <= 16u32)) {
												v535 = clt_r(v443, splat(v445 as u32));
												v536 = bic_r(v7, v535);
												v540 = ld_u32(base_on(&v535, 0u64.wrapping_add((v40 as u64))), ix_on(v535, v443), 4);
												v542 = bsl_r(v536, splat(0u32 as u32), bsl_r(v535, v540, v428));
												(v552, v553, v554) = (v542, 1u32, v429);
												'l97: loop {
													v555 = { let v = words1(v552); let l = words1(splat(v553 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v557 = cge_r(v505, splat(v553 as u32));
													v558 = bic_r(v7, v557);
													v560 = bsl_r(v558, v552, bsl_r(v557, v555, v554));
													v562 = cge_r(v443, splat(v553 as u32));
													v564 = bsl_r(v562, add_r(v552, v560), v552);
													v565 = v553.wrapping_shl(1u32 as u32);
													if ((v565 < 16u32)) {
														(v552, v553, v554) = (v564, v565, v560);
														continue 'l97;
													} else {
														v569 = fla(cx.fp as u64 + 93952, 8);
														v570 = sub_r(v564, v542);
														v572 = { let v = words1(v570); let l = words1(and_r(v444, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v573 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v572, v573), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v577 = fla(cx.fp as u64 + 93956, 8);
														v578 = { let v = words1(v564); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
																		v604 = v40.wrapping_add((((v600 as u64)).wrapping_mul(4u64)));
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
														(((v40.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v609);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v584 = fla(cx.fp as u64 + 93952, 8);
												v588 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v444, 4);
												v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v588, v589), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v593 = fla(cx.fp as u64 + 93956, 8);
												v597 = (((v40.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v597 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v545, v546) = (v428, v429);
												break 'b111;
											}
										}
										v548 = fla(cx.fp as u64 + 93952, 8);
										v549 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v7, 8);
										(v491, v492, v493, v494) = (v426, v510, v545, v546);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v495 = fla(cx.fp as u64 + 95232, 8);
							v496 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v7, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v7, 8);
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
						v635 = (((cx.fp as u64 + 91140).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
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
				v451 = bic_r(v7, v450);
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
			v696 = bic_r(v7, v695);
			v697 = any(&v696);
			if v697 {
				'b100: {
					v699 = fla(cx.fp as u64 + 46848, 104);
					v701 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v702 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v88, v701);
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
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, splat64(v702 as u64), v160, splat(v707 as u32));
						v721 = fla(cx.fp as u64 + 110080, 104);
						cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 110080), &v696, 104);
						break 'b100;
					} else {
						i5f3ae0846958dcbb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v702, v712, v707);
						v725 = (cx.fp as u64 + 110080);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v725 as u64); 16], &v696, 104);
						break 'b100;
					}
				}
				'b115: {
					cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v696, 104);
					i666e4c9893f74d9d(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v166, v189, v699, 3u32, v113);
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
								i13561de56cdddcbe(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
								v754 = fla(cx.fp as u64 + 121344, 472);
								cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 121344), &v696, 472);
								break 'b130;
							} else {
								ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
								v758 = (cx.fp as u64 + 121344);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), [(v758 as u64); 16], &v696, 472);
								break 'b130;
							}
						}
						id427c17c48cd0070(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v189, v746, v113);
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
							i13561de56cdddcbe(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
							v780 = fla(cx.fp as u64 + 121344, 472);
							cpyb((cx.fp as u64 + 68608), (cx.fp as u64 + 121344), &v696, 472);
							break 'b140;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
							v784 = (cx.fp as u64 + 121344);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), [(v784 as u64); 16], &v696, 472);
							break 'b140;
						}
					}
					i0de3bccd8d6d58ac(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v189, v775, v113);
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

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae27b1d38b4cdad5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5dcce57b70f379(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i52ce91cde0dd2371(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i615d6de9f5a33011(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5f64a15fc9c2ba(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: u64;
	let mut v74: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v45 = bsl_w(v32, bsl_w(v43, v40, splat64(a2 as u64)), splat64(a2 as u64));
		v47 = eq64(v45, splat64(0u64 as u64));
		v48 = and_r(v32, v47);
		v49 = orr_r(v31, v48);
		v50 = bic_r(v32, v49);
		v51 = any(&v50);
		if v51 {
			v54 = a0.wrapping_add(40u64);
			v56 = mul64(mul64(splat64(2u64 as u64), v40), v45);
			v58 = sub64(v56, mul64(v45, v45));
			v59 = (((v54 as u64)) as *const u64).read_unaligned();
			(((v54 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v59 as u64), v58))[last(&v50)] as u64));
			v62 = lo::<1, 2>(v45);
			v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v50, v28), 4);
			{ let i = words1(v28); stj_u32(v50, sub_r(v63, v62), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v66 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v50, v28), 4);
			v68 = ceq_r(v66, splat(0u32 as u32));
			v69 = and_r(v50, v68);
			v70 = any(&v69);
			if v70 {
				v73 = a0.wrapping_add(32u64);
				v74 = (((v73 as u64)) as *const u64).read_unaligned();
				(((v73 as u64)) as *mut u64).write_unaligned(v74.wrapping_sub(1u64));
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
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae7d473fddb82ad1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v8, a1, a2);
			v25 = splat64(v13 as u64);
			break 'b3;
		} else {
			v15 = (cx.fp as u64 + 7680);
			v16 = (cx.fp as u64 + 7168);
			v17 = (cx.fp as u64 + 7424);
			v18 = (cx.fp as u64 + 10240);
			i2b15e531daa9f3c1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, a1, v16, v17);
			v20 = (cx.fp as u64 + 29184);
			{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v18 as u64) as *mut u8, 80); }
			{ let f = [(v18 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v15 as u64) as *mut u8, 80); }
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = i11206131682068a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, v10, v27, a2);
				v25 = v28;
				break 'b3;
			} else {
				v30 = (((v16 as u64)) as *const u32).read_unaligned();
				v31 = i2605b12f409a094f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v15, v30, a2);
				v25 = v31;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea6d20af65c16a7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v25: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = clt_r(v18, splat(v13 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v36 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v30, v18), 1);
					v37 = v36;
					v38 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, v37);
					v39 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v30, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v19);
					v45 = orr_r(v20, v42);
					v46 = bic_r(v30, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v46, v51, v44, v45);
						continue 'l1;
					} else {
						(v23, v24) = (v45, v44);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v1, v23);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeae9c1d7fadb819(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: u64;
	let mut v80: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v89: u32;
	let mut v96: u64;
	let mut v98: u64;
	let mut v107: u64;
	let mut v99: u64;
	let mut v108: u64;
	let mut v111: u64;
	let mut v121: u64;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v179: u64;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = i1ffcc9174145f099(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v61 as u32)) & v37))), v55);
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = iaadeb0b4a9a29a4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = (((a0.wrapping_add(((v75 as u64))) as u64)) as *const u32).read_unaligned();
						v85 = (v84 as u64);
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = (((v84 as i32)) as u64);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v179 = if any(&v4) { (((((v175 as u64)).wrapping_shl(32u64 as u32)) | v85)) } else { 0u64 };
											v121 = v179;
											break 'b15;
										} else {
											v121 = 0u64;
											break 'b15;
										}
									}
								}
							}
							v122 = if any(&v4) { v121 } else { 0u64 };
							v107 = v122;
							break 'b12;
						}
					}
					v108 = if any(&v4) { v107 } else { 0u64 };
					v98 = v108;
					break 'b11;
				} else {
					v96 = (((a0.wrapping_add(((v75 as u64))) as u64)) as *const u64).read_unaligned();
					v98 = v96;
					break 'b11;
				}
			}
			v99 = if any(&v4) { v98 } else { 0u64 };
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeafdec4065a955c(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 1]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<1, 2>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaed54a46d31d539d(cx: Cx) {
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
	i530e555ce17a75ab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef2f9e7b7d3d837(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef662c2f7ef02a5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ia2a113a7f575165f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1be4872c6e249aac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf2034066b6e93e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u64, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v31: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	'b3: {
		v1 = k;
		v9 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a2.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v19.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v23 == 0u32)) {
			v31 = splat(0u32 as u32);
			break 'b3;
		} else {
			v27 = v23.wrapping_sub(1u32);
			v28 = idda98ac68ce6d201(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a3, a4, a5);
			v29 = and_r(v28, splat(v27 as u32));
			(v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), v29, splat(v9 as u32), v11);
			'l4: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(v34, splat(v27 as u32));
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35));
								v55 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v52), 1);
								v57 = ceq_r(v55, splat(0u32 as u32));
								v58 = and_r(v47, v57);
								v59 = bsl_r(v58, splat(0u32 as u32), v36);
								v60 = orr_r(v37, v58);
								v61 = bic_r(v47, v60);
								v62 = any(&v61);
								if v62 {
									'b15: {
										v67 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v55.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v68 = v67;
										v69 = and_r(v61, v68);
										v70 = any(&v69);
										if v70 {
											v79 = i4b905fe5b70b79c1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a3, v55, splat64(a4 as u64), a5);
											v80 = bsl_r(v69, v79, v67);
											v83 = v80;
											break 'b15;
										} else {
											v83 = v67;
											break 'b15;
										}
									}
									v84 = v83;
									v85 = and_r(v61, v84);
									v86 = bsl_r(v85, v55, v59);
									v87 = orr_r(v60, v85);
									v88 = bic_r(v61, v87);
									v91 = bsl_r(v88, and_r(add_r(v35, splat(1u32 as u32)), splat(v27 as u32)), v35);
									(v73, v74, v75) = (v87, v91, v86);
									break 'b14;
								} else {
									(v73, v74, v75) = (v60, v35, v59);
									break 'b14;
								}
							}
							v76 = bic_r(v47, v73);
							v77 = any(&v76);
							if v77 {
								v94 = bsl_r(v76, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36, v37) = (v76, v94, v74, v75, v73);
								continue 'l4;
							} else {
								(v40, v41) = (v73, v75);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf37db43bc7da322(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = iab615aa08b383605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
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
						v39 = fla(cx.fp as u64 + 7168, 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words1(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64 + 7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
			v54 = fla(cx.fp as u64 + 7168, 32);
			v55 = fla(cx.fp as u64 + 8192, 12);
			v56 = i5fbaefa2f90135e3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
				v76 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla(cx.fp as u64 + 8196, 12);
				v78 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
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

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf50a313f1e82a51(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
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
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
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

/// `merge_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf8d8d4448ec7596(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ia3aa7c76c528820f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i163ae269e2f3fd03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb448053266864c(cx: Cx, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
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
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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
	}
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib015c013d25d6b3a(cx: Cx) {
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
	i9d80e319fc6451f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib03c3cba1d020b36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v208: u64;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(16u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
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
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v119, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					} else {
						i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					} else {
						i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v119, 352);
						break 'b18;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v208 as u64); 16], &v119, 352);
						break 'b18;
					}
				}
				i9078a0f3767f7cb7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ic80aa43b3f4f3c9c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

