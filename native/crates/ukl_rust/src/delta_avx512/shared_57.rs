//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i928a35c403ecd010(cx: Cx) {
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
	let mut v41: u64;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<1>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v242: bool;
	let mut v244: R<2>;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v247: R<2>;
	let mut v287: R<1>;
	let mut v288: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v265: R<1>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v274: R<2>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v407: R<2>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v410: R<2>;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: u32;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v333: R<1>;
	let mut v334: u32;
	let mut v428: R<1>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: u32;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: u32;
	let mut v439: R<2>;
	let mut v442: bool;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v388: u32;
	let mut v363: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v372: R<2>;
	let mut v376: u32;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v571: u32;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v583: R<1>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<1>;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<1>;
	let mut v608: R<1>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v612: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v379: u32;
	let mut v380: u32;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v621: R<2>;
	let mut v622: R<1>;
	let mut v623: u32;
	let mut v624: R<1>;
	let mut v625: R<2>;
	let mut v626: R<1>;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v629: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v489: R<1>;
	let mut v490: u32;
	let mut v383: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v642: bool;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: u32;
	let mut v399: u32;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v544: u32;
	let mut v519: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v528: R<2>;
	let mut v532: u32;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v486: R<2>;
	let mut v535: u32;
	let mut v536: u32;
	let mut v658: bool;
	let mut v539: u64;
	let mut v540: u32;
	let mut v542: u32;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v555: u32;
	let mut v667: u64;
	let mut v668: u32;
	let mut v669: u32;
	let mut v670: R<2>;
	let mut v671: u32;
	let mut v673: R<1>;
	let mut v677: R<1>;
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
		v41 = (cx.tg as u64 + 0);
		v52 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v92 = (cx.fp as u64 + 65024);
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, v13, v11, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, v13, v11, v95);
			v103 = v9.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v10.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v12.wrapping_add(v112);
			v114 = v13.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v41.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words1(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words1(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 216);
				v162 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, v89, v103, v106, false);
				v164 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v7, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v7, 216);
				v167 = fla(cx.fp as u64 + 43008, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, v89, v169);
				v171 = fla(cx.fp as u64 + 29396, 216);
				v172 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v173 = fla(cx.fp as u64 + 45056, 64);
				v175 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v176 = bic_r(v7, v175);
				v177 = any(&v176);
				if v177 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, splat64(v170 as u64), v172);
					v180 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v7, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, v170, v172);
					v184 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v7, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v7, 64);
			v188 = (((v168 as u64)) as *const u32).read_unaligned();
			v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v7, v89, v188);
			v190 = fla(cx.fp as u64 + 48128, 216);
			cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v7, 216);
			v192 = fla(cx.fp as u64 + 55040, 64);
			cpy(at((cx.fp as u64 + 55040), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v7, 64);
			v194 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v195 = fla(cx.fp as u64 + 55068, 64);
			v196 = ld_u32(((cx.fp as u64 + 55068)) as *const u8, iota(0), 64);
			v197 = 4u32.wrapping_mul(v115);
			v201 = lda_u32(add64(v194, cat_w(add_r(v196, splat(v197 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			v202 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v203 = fla(cx.fp as u64 + 55072, 64);
			v204 = ld_u32(((cx.fp as u64 + 55072)) as *const u8, iota(0), 64);
			v208 = lda_u32(add64(v202, cat_w(add_r(v204, splat(v197 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			(v210, v211, v212) = (0u32, v201, v208);
			'l29: loop {
				'b38: {
					v215 = add_r(splat(v115.wrapping_mul(64u32).wrapping_add(v210) as u32), v87);
					v217 = clt_r(add_r(splat(v210 as u32), v87), splat(64u32 as u32));
					v218 = v217;
					v219 = fla(cx.fp as u64 + 48340, 216);
					v220 = ld_u32(((cx.fp as u64 + 48340)) as *const u8, iota(0), 216);
					v223 = and_r(v217, clt_r(v215, v220));
					v224 = bic_r(v7, v223);
					v225 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
					v226 = fla(cx.fp as u64 + 55064, 64);
					v227 = ld_u32(((cx.fp as u64 + 55064)) as *const u8, iota(0), 64);
					v228 = mul_r(splat(4u32 as u32), v215);
					v232 = lda_u32(add64(v225, cat_w(add_r(v227, v228), R([vdupq_n_u32(0); 1]))), v223);
					v233 = bsl_r(v224, splat((0i64 as i32) as u32), v232);
					v234 = fla(cx.fp as u64 + 59648, 8);
					v236 = cne_r(v233, splat((0i64 as i32) as u32));
					v237 = bic_r(v7, v236);
					v238 = bsl_r(v237, splat(0u32 as u32), splat(1u32 as u32));
					v239 = and_r(v87, splat(15));
					v240 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-4))));
					v241 = v88.checked_div(16u32).unwrap_or(0);
					v242 = (v241 <= 1u32);
					if v242 {
						v244 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(16 * r), v.0[r]); } }
						(v249, v250) = (v238, 1u32);
						'l32: loop {
							v251 = { let v = words1(v249); let l = words1(splat(v250 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v252 = iota(cx.lid0 % 32);
							v254 = cge_r(v252, splat(v250 as u32));
							v255 = bic_r(v7, v254);
							v256 = bsl_r(v255, v249, v251);
							v258 = cge_r(v239, splat(v250 as u32));
							v260 = bsl_r(v258, add_r(v249, v256), v249);
							v261 = v250.wrapping_shl(1u32 as u32);
							if ((v261 < 16u32)) {
								(v249, v250) = (v260, v261);
								continue 'l32;
							} else {
								v265 = { let v = words1(v260); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v265; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(16 * r), v.0[r]); } }
								v267 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v260, v238), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v270 = fla(cx.fp as u64 + 64260, 8);
								v271 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
								v272 = (((cx.fp as u64 + 64512).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v272 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v274 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v7, 8);
								break 'b38;
							}
						}
					} else {
						v247 = fla(cx.fp as u64 + 64512, 4);
						(v287, v288) = (v238, 1u32);
						'l33: loop {
							v289 = { let v = words1(v287); let l = words1(splat(v288 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v290 = iota(cx.lid0 % 32);
							v292 = cge_r(v290, splat(v288 as u32));
							v293 = bic_r(v7, v292);
							v294 = bsl_r(v293, v287, v289);
							v296 = cge_r(v239, splat(v288 as u32));
							v298 = bsl_r(v296, add_r(v287, v294), v287);
							v299 = v288.wrapping_shl(1u32 as u32);
							if ((v299 < 16u32)) {
								(v287, v288) = (v298, v299);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<1> = v298; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(16 * r), v.0[r]); } }
									v305 = ceq_r(v239, splat(15u32 as u32));
									v306 = any(&v305);
									if v306 {
										v310 = add64(splat64(v41 as u64), mul64(cat_w(v240, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v311 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
										{ let i = words1(v240); stj_u32(v305, v311, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v241 <= 16u32)) {
										v319 = clt_r(v239, splat(v241 as u32));
										v320 = bic_r(v7, v319);
										v324 = ld_u32(base_on(&v319, 0u64.wrapping_add((v41 as u64))), ix_on(v319, v239), 4);
										v325 = bsl_r(v320, splat(0u32 as u32), v324);
										(v333, v334) = (v325, 1u32);
										'l52: loop {
											v335 = { let v = words1(v333); let l = words1(splat(v334 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v337 = cge_r(v290, splat(v334 as u32));
											v338 = bic_r(v7, v337);
											v339 = bsl_r(v338, v333, v335);
											v341 = cge_r(v239, splat(v334 as u32));
											v343 = bsl_r(v341, add_r(v333, v339), v333);
											v344 = v334.wrapping_shl(1u32 as u32);
											if ((v344 < 16u32)) {
												(v333, v334) = (v343, v344);
												continue 'l52;
											} else {
												v348 = fla(cx.fp as u64 + 64256, 8);
												v349 = sub_r(v343, v325);
												v351 = { let v = words1(v349); let l = words1(and_r(v240, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v352 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v351, v352), v238), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v356 = fla(cx.fp as u64 + 64260, 8);
												v357 = { let v = words1(v343); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v357, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v118 {
												'b69: {
													if v118 {
														if ((0u32 < v241)) {
															(v379, v380) = (0u32, 0u32);
															'l75: loop {
																v383 = v41.wrapping_add((((v379 as u64)).wrapping_mul(4u64)));
																v384 = (((v383 as u64)) as *const u32).read_unaligned();
																(((v383 as u64)) as *mut u32).write_unaligned(v380);
																v386 = v380.wrapping_add(v384);
																if v118 {
																	v399 = v379.wrapping_add(1u32);
																	if v118 {
																		if ((v399 < v241)) {
																			(v379, v380) = (v399, v386);
																			continue 'l75;
																		} else {
																			v388 = v386;
																			break 'b69;
																		}
																	} else {
																		v388 = v386;
																		break 'b69;
																	}
																} else {
																	v388 = v386;
																	break 'b69;
																}
															}
														} else {
															v388 = 0u32;
															break 'b69;
														}
													} else {
														v388 = 0u32;
														break 'b69;
													}
												}
												(((v41.wrapping_add((((v241 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v388);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v363 = fla(cx.fp as u64 + 64256, 8);
										v367 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v240, 4);
										v368 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v367, v368), v238), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v372 = fla(cx.fp as u64 + 64260, 8);
										v376 = (((v41.wrapping_add((((v241 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v376 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b66;
									}
								}
								v329 = fla(cx.fp as u64 + 64256, 8);
								v330 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v7, 8);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v277 = fla(cx.fp as u64 + 65536, 8);
					v278 = fla(cx.fp as u64 + 59904, 8);
					cpy(at((cx.fp as u64 + 59904), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v7, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 59904), iota(0), 8), &v7, 8);
					v281 = fla(cx.fp as u64 + 60160, 8);
					v282 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v233.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v283 = v282;
					v284 = bic_r(v7, v283);
					v285 = bsl_r(v284, splat(0u32 as u32), splat(1u32 as u32));
					if v242 {
						v407 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(16 * r), v.0[r]); } }
						(v412, v413) = (v285, 1u32);
						'l44: loop {
							v414 = { let v = words1(v412); let l = words1(splat(v413 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v415 = iota(cx.lid0 % 32);
							v417 = cge_r(v415, splat(v413 as u32));
							v418 = bic_r(v7, v417);
							v419 = bsl_r(v418, v412, v414);
							v421 = cge_r(v239, splat(v413 as u32));
							v423 = bsl_r(v421, add_r(v412, v419), v412);
							v424 = v413.wrapping_shl(1u32 as u32);
							if ((v424 < 16u32)) {
								(v412, v413) = (v423, v424);
								continue 'l44;
							} else {
								v428 = { let v = words1(v423); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v428; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(16 * r), v.0[r]); } }
								v430 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v423, v285), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v433 = fla(cx.fp as u64 + 64260, 8);
								v434 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
								v435 = (((cx.fp as u64 + 64512).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v435 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v7, 8);
								break 'b55;
							}
						}
					} else {
						v410 = fla(cx.fp as u64 + 64512, 4);
						(v444, v445) = (v285, 1u32);
						'l45: loop {
							v446 = { let v = words1(v444); let l = words1(splat(v445 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v447 = iota(cx.lid0 % 32);
							v449 = cge_r(v447, splat(v445 as u32));
							v450 = bic_r(v7, v449);
							v451 = bsl_r(v450, v444, v446);
							v453 = cge_r(v239, splat(v445 as u32));
							v455 = bsl_r(v453, add_r(v444, v451), v444);
							v456 = v445.wrapping_shl(1u32 as u32);
							if ((v456 < 16u32)) {
								(v444, v445) = (v455, v456);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<1> = v455; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(16 * r), v.0[r]); } }
									v462 = ceq_r(v239, splat(15u32 as u32));
									v463 = any(&v462);
									if v463 {
										v467 = add64(splat64(v41 as u64), mul64(cat_w(v240, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v468 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
										{ let i = words1(v240); stj_u32(v462, v468, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v241 <= 16u32)) {
										v476 = clt_r(v239, splat(v241 as u32));
										v477 = bic_r(v7, v476);
										v481 = ld_u32(base_on(&v476, 0u64.wrapping_add((v41 as u64))), ix_on(v476, v239), 4);
										v482 = bsl_r(v477, splat(0u32 as u32), v481);
										(v489, v490) = (v482, 1u32);
										'l79: loop {
											v491 = { let v = words1(v489); let l = words1(splat(v490 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v493 = cge_r(v447, splat(v490 as u32));
											v494 = bic_r(v7, v493);
											v495 = bsl_r(v494, v489, v491);
											v497 = cge_r(v239, splat(v490 as u32));
											v499 = bsl_r(v497, add_r(v489, v495), v489);
											v500 = v490.wrapping_shl(1u32 as u32);
											if ((v500 < 16u32)) {
												(v489, v490) = (v499, v500);
												continue 'l79;
											} else {
												v504 = fla(cx.fp as u64 + 64256, 8);
												v505 = sub_r(v499, v482);
												v507 = { let v = words1(v505); let l = words1(and_r(v240, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v508 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v507, v508), v285), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v512 = fla(cx.fp as u64 + 64260, 8);
												v513 = { let v = words1(v499); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v513, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v118 {
												'b98: {
													if v118 {
														if ((0u32 < v241)) {
															(v535, v536) = (0u32, 0u32);
															'l102: loop {
																v539 = v41.wrapping_add((((v535 as u64)).wrapping_mul(4u64)));
																v540 = (((v539 as u64)) as *const u32).read_unaligned();
																(((v539 as u64)) as *mut u32).write_unaligned(v536);
																v542 = v536.wrapping_add(v540);
																if v118 {
																	v555 = v535.wrapping_add(1u32);
																	if v118 {
																		if ((v555 < v241)) {
																			(v535, v536) = (v555, v542);
																			continue 'l102;
																		} else {
																			v544 = v542;
																			break 'b98;
																		}
																	} else {
																		v544 = v542;
																		break 'b98;
																	}
																} else {
																	v544 = v542;
																	break 'b98;
																}
															}
														} else {
															v544 = 0u32;
															break 'b98;
														}
													} else {
														v544 = 0u32;
														break 'b98;
													}
												}
												(((v41.wrapping_add((((v241 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v544);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v519 = fla(cx.fp as u64 + 64256, 8);
										v523 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v240, 4);
										v524 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v523, v524), v285), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v528 = fla(cx.fp as u64 + 64260, 8);
										v532 = (((v41.wrapping_add((((v241 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v532 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b95;
									}
								}
								v486 = fla(cx.fp as u64 + 64256, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v7, 8);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v439 = fla(cx.fp as u64 + 60416, 8);
					cpy(at((cx.fp as u64 + 60416), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v7, 8);
					cpy(at((cx.fp as u64 + 60160), iota(0), 8), at((cx.fp as u64 + 60416), iota(0), 8), &v7, 8);
					v442 = any(&v236);
					if v442 {
						'b76: {
							v563 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 8);
							v564 = add_r(v211, v563);
							v565 = ld_u32(((cx.fp as u64 + 60160)) as *const u8, iota(0), 8);
							v566 = add_r(v212, v565);
							v567 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v568 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v569 = fla(cx.fp as u64 + 55056, 64);
							v570 = ld_u32(((cx.fp as u64 + 55056)) as *const u8, iota(0), 64);
							v571 = (((cx.fp as u64 + 55056).wrapping_add(first(&v236) as u64 * 64)) as *const u32).read_unaligned();
							v572 = fla(cx.fp as u64 + 55060, 64);
							v573 = ld_u32(((cx.fp as u64 + 55060)) as *const u8, iota(0), 64);
							v575 = lda_u32(add64(v568, splat64(16u64 as u64)), v236);
							v577 = cne_r(v575, splat(0u32 as u32));
							v578 = bic_r(v236, v577);
							v583 = lda_u32(add64(v567, cat_w(add_r(bsl_r(v578, splat(v571 as u32), v573), v228), R([vdupq_n_u32(0); 1]))), v236);
							v584 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v585 = fla(cx.fp as u64 + 55076, 64);
							v586 = ld_u32(((cx.fp as u64 + 55076)) as *const u8, iota(0), 64);
							v587 = mul_r(splat(4u32 as u32), v564);
							sta_u32(add64(v584, cat_w(add_r(v586, v587), R([vdupq_n_u32(0); 1]))), v236, v583);
							v592 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v593 = fla(cx.fp as u64 + 55080, 64);
							v594 = ld_u32(((cx.fp as u64 + 55080)) as *const u8, iota(0), 64);
							v597 = add64(v592, cat_w(add_r(v594, v587), R([vdupq_n_u32(0); 1])));
							v598 = bic_r(v236, v283);
							sta_u32(v597, v236, bsl_r(v598, splat(4294967295u32 as u32), splat(1u32 as u32)));
							v601 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v602 = fla(cx.fp as u64 + 55088, 64);
							v603 = ld_u32(((cx.fp as u64 + 55088)) as *const u8, iota(0), 64);
							sta_u32(add64(v601, cat_w(add_r(v603, v587), R([vdupq_n_u32(0); 1]))), v236, v566);
							v608 = and_r(v236, v283);
							v609 = fla(cx.fp as u64 + 48312, 216);
							v610 = ld_u64(((cx.fp as u64 + 48312)) as *const u8, iota(0), 216);
							v612 = lda_u32(add64(v610, splat64(12u64 as u64)), v608);
							v615 = and_r(v282, cne_r(v612, splat(0u32 as u32)));
							v616 = and_r(v236, v615);
							v617 = bic_r(v236, v615);
							v618 = any(&v616);
							if v618 {
								v632 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
								v633 = fla(cx.fp as u64 + 55100, 64);
								v634 = ld_u32(((cx.fp as u64 + 55100)) as *const u8, iota(0), 64);
								sta_u32(add64(v632, cat_w(add_r(v634, mul_r(splat(4u32 as u32), v566)), R([vdupq_n_u32(0); 1]))), v616, v583);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v642 = any(&v617);
						if v642 {
							v644 = and_r(v617, v283);
							v645 = any(&v644);
							if v645 {
								v648 = fla(cx.fp as u64 + 62464, 216);
								cpy(at((cx.fp as u64 + 62464), iota(0), 216), at((cx.fp as u64 + 48128), iota(0), 216), &v644, 216);
								v650 = fla(cx.fp as u64 + 62648, 216);
								v651 = ld_u64(((cx.fp as u64 + 62648)) as *const u8, iota(0), 216);
								v653 = lda_u32(add64(v651, splat64(0u64 as u64)), v644);
								(v656, v657) = (v644, splat(0u32 as u32));
								'l101: loop {
									v658 = any(&v656);
									if v658 {
										v661 = clt_r(v657, v653);
										v662 = and_r(v656, v661);
										v663 = any(&v662);
										if v663 {
											v667 = (((v189.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v668 = (v667 as u32);
											v669 = (words1(v657)[first(&v662)] as u32);
											v670 = i2c886ef15265ed74(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v662, v190, v583, splat(v669 as u32));
											v671 = v668.wrapping_add(40u32);
											v673 = iea608c86bb6d0027(Cx { fp: cx.fp.wrapping_add(64512), ..cx }, v662, splat64(v189 as u64), splat(v671 as u32), v566, v669, v670);
											if v663 {
												v677 = bsl_r(v662, add_r(v657, splat(1u32 as u32)), v657);
												(v656, v657) = (v662, v677);
												continue 'l101;
											} else {
												break 'b72;
											}
										} else {
											break 'b72;
										}
									} else {
										break 'b72;
									}
								}
							} else {
								break 'b72;
							}
						} else {
							break 'b72;
						}
					} else {
						break 'b72;
					}
				}
				v621 = fla(cx.fp as u64 + 59652, 8);
				v622 = ld_u32(((cx.fp as u64 + 59652)) as *const u8, iota(0), 8);
				v623 = (((cx.fp as u64 + 59652).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v624 = add_r(v211, splat(v623 as u32));
				v625 = fla(cx.fp as u64 + 60164, 8);
				v626 = ld_u32(((cx.fp as u64 + 60164)) as *const u8, iota(0), 8);
				v627 = (((cx.fp as u64 + 60164).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v628 = add_r(v212, splat(v627 as u32));
				v629 = v210.wrapping_add(v88);
				if ((v629 < 64u32)) {
					(v210, v211, v212) = (v629, v624, v628);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i928bc5b099814c59(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a1, splat(4u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a1, splat(12u32 as u32));
			v29 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ic75b357c9a7b31de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, v13, a0.wrapping_add(208u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92bee7c33b05e47d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = if8c9776161fab6a4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i145969500c2e57a5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = ia2afda4e5bcd221c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i70ca0e97bc3f078e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92c6280c38ba91d4(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i4949cb7037398ce6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v61);
	return;
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92decb9c05ac114d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(splat(v16 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `po_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92f710609a56b7fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: u64, a7: bool, a8: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v23: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u64;
	let mut v48: u64;
	let mut v46: u64;
	let mut v52: u32;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v58: u32;
	let mut v64: bool;
	let mut v83: bool;
	let mut v66: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v104: bool;
	let mut v601: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v121: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v608: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v612: u64;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v258: R<1>;
	let mut v622: u32;
	let mut v623: R<1>;
	let mut v625: R<2>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v240: R<1>;
	let mut v279: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v281: R<1>;
	let mut v634: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v330: bool;
	let mut v208: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: u32;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: u32;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v321: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<2>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v559: R<2>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v560: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v516: R<1>;
	let mut v562: u32;
	let mut v563: R<1>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v569: u32;
	let mut v571: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v582: u32;
	let mut v583: R<1>;
	let mut v585: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v597: R<1>;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v451: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v461: R<1>;
	let mut v452: R<1>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v463: R<1>;
	let mut v490: R<1>;
	'b3: {
		v7 = k;
		v23 = R([vdupq_n_u32(0); 1]);
		v34 = false;
		v36 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if ((v38 == 64u32)) {
			v48 = 18446744073709551615u64;
			break 'b3;
		} else {
			v46 = 1u64.wrapping_shl(((v38 as u64)) as u32).wrapping_sub(1u64);
			v48 = v46;
			break 'b3;
		}
	}
	'b7: {
		if a7 {
			v52 = 0u32;
			'l6: loop {
				(((a6.wrapping_add(((v36.wrapping_add(88u32).wrapping_add(v52) as u64))) as u64)) as *mut u8).write_unaligned(0u8);
				v58 = v36.wrapping_add(152u32);
				(((a6.wrapping_add(((v58.wrapping_add(4u32.wrapping_mul(v52)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v64 = any(&v7);
				if v64 {
					v66 = v52.wrapping_add(1u32);
					if v64 {
						if ((v66 < 64u32)) {
							v52 = v66;
							continue 'l6;
						} else {
							(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					} else {
						(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b7;
					}
				} else {
					(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
		} else {
			(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b7;
		}
	}
	'l7: loop {
		'b16: {
			v83 = any(&v74);
			if v83 {
				v89 = ne64(v75, splat64(v48 as u64));
				v90 = and_r(v74, v89);
				v91 = any(&v90);
				if v91 {
					(v96, v97, v98, v99, v100, v101, v102, v103) = (v90, splat(0u32 as u32), v75, v76, v77, v78, v79, splat(if false { u32::MAX } else { 0 }));
					'l19: loop {
						'b29: {
							v104 = any(&v96);
							if v104 {
								v116 = clt_r(v97, splat(v38 as u32));
								v117 = and_r(v96, v116);
								v118 = any(&v117);
								if v118 {
									'b40: {
										v121 = cat_w(v97, R([vdupq_n_u32(0); 1]));
										v125 = ne64(and_r(shrv64(v98, and_r(lo::<1, 2>(v121), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v126 = and_r(v117, v125);
										v127 = bic_r(v117, v126);
										v128 = bic_r(v127, v99);
										v129 = any(&v128);
										if v129 {
											'b46: {
												v132 = fla(cx.fp as u64 + 13056, 4);
												v133 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v128, splat64(a0 as u64), splat64(a1 as u64), v97, v98, v132);
												v134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(16 * r))));
												v135 = ceq_r(v134, splat(0u32 as u32));
												v136 = v135;
												v137 = bic_r(v128, v136);
												v138 = any(&v137);
												if v138 {
													v150 = i4d481a5e86aef43e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v137, a0, a1, v97, v98);
													v152 = bsl_r(v137, ceq_r(v150, R([vdupq_n_u32(0); 1])), v135);
													v155 = v152;
													break 'b46;
												} else {
													v155 = v135;
													break 'b46;
												}
											}
											v156 = v155;
											v157 = and_r(v128, v156);
											v158 = orr_r(v126, v157);
											v159 = bic_r(v128, v158);
											v160 = bic_r(v159, v99);
											v161 = any(&v160);
											if v161 {
												v163 = fla(cx.fp as u64 + 13312, 48);
												v164 = fla(cx.fp as u64 + 14848, 48);
												i0fccaa79ad2ae87e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v160, a0, a1, v97, v98);
												v166 = fla(cx.fp as u64 + 34304, 48);
												cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v160, 48);
												cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v160, 48);
												v169 = fla(cx.fp as u64 + 13356, 48);
												v170 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
												v172 = ceq_r(v170, splat(0u32 as u32));
												v173 = and_r(v160, v172);
												v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v100);
												v175 = orr_r(v99, v173);
												v176 = bic_r(v160, v158);
												v177 = bic_r(v176, v175);
												v178 = any(&v177);
												if v178 {
													'b71: {
														v181 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v177, v163, v101, v102);
														v182 = bsl_w(v177, v181, v101);
														v183 = fla(cx.fp as u64 + 13320, 48);
														v184 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
														v185 = ge64(splat64(4294967295u64 as u64), v102);
														v188 = and_r(v185, ge64(splat64(4294967295u64 as u64), v184));
														v189 = and_r(v177, v188);
														v191 = shr64(mul64(v102, v184), (16u64 as u32) % 64);
														v192 = bic_r(v177, v158);
														v193 = bic_r(v192, v189);
														v194 = any(&v193);
														if v194 {
															v198 = ge64(v102, v184);
															v199 = bic_r(v193, v198);
															v200 = bsl_w(v199, v184, v102);
															v201 = bsl_w(v199, v102, v184);
															v203 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v193, shr64(v200, (16u64 as u32) % 64), v201);
															v204 = bsl_w(v193, v203, v191);
															v207 = v204;
															break 'b71;
														} else {
															v207 = v191;
															break 'b71;
														}
													}
													'b82: {
														v208 = bsl_w(v177, v207, v102);
														if a7 {
															v210 = v36.wrapping_add(88u32);
															v211 = add_r(splat(v210 as u32), v97);
															v213 = add64(splat64(a6 as u64), cat_w(v211, R([vdupq_n_u32(0); 1])));
															v214 = fla(cx.fp as u64 + 13352, 48);
															v215 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
															{ let i = words1(v211); stj_u8(v177, and_r(v215, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v218 = v36.wrapping_add(152u32);
															v220 = add_r(splat(v218 as u32), mul_r(splat(4u32 as u32), v97));
															v222 = add64(splat64(a6 as u64), cat_w(v220, R([vdupq_n_u32(0); 1])));
															v223 = fla(cx.fp as u64 + 13336, 48);
															v224 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															v226 = lt64(splat64(4294967295u64 as u64), v224);
															v227 = bic_r(v177, v226);
															v228 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															{ let i = words1(v220); stj_u32(v177, bsl_r(v227, (lo::<1, 2>(v228)), splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b82;
														} else {
															break 'b82;
														}
													}
													v236 = bsl_w(v177, orr_r(v98, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v121), splat(63)))), v98);
													v237 = bsl_r(v177, splat(if true { u32::MAX } else { 0 }), v103);
													(v141, v142, v143, v144, v145, v146) = (v175, v236, v174, v182, v208, v237);
													break 'b40;
												} else {
													(v141, v142, v143, v144, v145, v146) = (v175, v98, v174, v101, v102, v103);
													break 'b40;
												}
											} else {
												(v141, v142, v143, v144, v145, v146) = (v99, v98, v100, v101, v102, v103);
												break 'b40;
											}
										} else {
											(v141, v142, v143, v144, v145, v146) = (v99, v98, v100, v101, v102, v103);
											break 'b40;
										}
									}
									v147 = bic_r(v117, v141);
									v148 = any(&v147);
									if v148 {
										v240 = bsl_r(v147, add_r(v97, splat(1u32 as u32)), v97);
										(v96, v97, v98, v99, v100, v101, v102, v103) = (v147, v240, v142, v141, v143, v144, v145, v146);
										continue 'l19;
									} else {
										(v106, v107, v108, v109, v110, v111) = (v141, v146, v142, v143, v144, v145);
										break 'b29;
									}
								} else {
									(v106, v107, v108, v109, v110, v111) = (v99, v103, v98, v100, v101, v102);
									break 'b29;
								}
							} else {
								(v106, v107, v108, v109, v110, v111) = (v99, v103, v98, v100, v101, v102);
								break 'b29;
							}
						}
						'b43: {
							v112 = bic_r(v90, v106);
							v113 = any(&v112);
							if v113 {
								v243 = v107;
								v244 = and_r(v112, v243);
								v245 = bic_r(v112, v244);
								v246 = bic_r(v245, v106);
								v247 = any(&v246);
								if v247 {
									v260 = fla(cx.fp as u64 + 13056, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v262 = fla(cx.fp as u64 + 13064, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v264 = fla(cx.fp as u64 + 13072, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v266 = fla(cx.fp as u64 + 13080, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v268 = fla(cx.fp as u64 + 13088, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v270 = fla(cx.fp as u64 + 13096, 48);
									{ let i = words1(iota(0)); stj_u32(v246, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v272 = fla(cx.fp as u64 + 13100, 48);
									{ let i = words1(iota(0)); stj_u32(v246, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v276, v277, v278) = (v246, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l49: loop {
										'b61: {
											v279 = any(&v276);
											if v279 {
												v283 = clt_r(v277, splat(v38 as u32));
												v286 = and_r(v283, ceq_r(v278, R([vdupq_n_u32(0); 1])));
												v287 = and_r(v276, v286);
												v288 = any(&v287);
												if v288 {
													'b72: {
														v294 = eq64(and_r(shrv64(v108, and_r(lo::<1, 2>(cat_w(v277, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v295 = v294;
														v296 = and_r(v287, v295);
														v297 = any(&v296);
														if v297 {
															v300 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v296, a0, a1, v277);
															v301 = bsl_r(v296, v300, v294);
															v304 = v301;
															break 'b72;
														} else {
															v304 = v294;
															break 'b72;
														}
													}
													'b83: {
														v305 = v304;
														v306 = and_r(v287, v305);
														v307 = any(&v306);
														if v307 {
															v309 = i4d481a5e86aef43e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v306, a0, a1, v277, v108);
															v310 = bsl_r(v306, v309, v304);
															v313 = v310;
															break 'b83;
														} else {
															v313 = v304;
															break 'b83;
														}
													}
													v314 = v313;
													v315 = and_r(v287, v314);
													v316 = bsl_r(v315, splat(if true { u32::MAX } else { 0 }), v278);
													v317 = bic_r(v287, v106);
													v318 = any(&v317);
													if v318 {
														v321 = bsl_r(v317, add_r(v277, splat(1u32 as u32)), v277);
														(v276, v277, v278) = (v317, v321, v316);
														continue 'l49;
													} else {
														v281 = v316;
														break 'b61;
													}
												} else {
													v281 = v278;
													break 'b61;
												}
											} else {
												v281 = v278;
												break 'b61;
											}
										}
										(v324, v325, v326, v327, v328, v329) = (v246, splat(0u32 as u32), v106, v109, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
										'l68: loop {
											'b81: {
												v330 = any(&v324);
												if v330 {
													v340 = clt_r(v325, splat(64u32 as u32));
													v341 = and_r(v324, v340);
													v342 = any(&v341);
													if v342 {
														'b90: {
															v346 = ceq_r(a3, splat(2u32 as u32));
															v347 = and_r(v341, v346);
															v348 = bic_r(v341, v346);
															v349 = v36.wrapping_add(24u32);
															v350 = add_r(splat(v349 as u32), v325);
															v353 = ld_u8(base_on(&v347, 0u64.wrapping_add((v40 as u64))), ix_on(v347, v350), 1);
															v355 = bsl_r(v348, v325, v353);
															v356 = cge_r(v355, splat(v38 as u32));
															v361 = orr_r(v356, ne64(and_r(shrv64(v108, and_r(lo::<1, 2>(cat_w(v355, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v362 = v361;
															v363 = bic_r(v341, v362);
															v364 = any(&v363);
															if v364 {
																v367 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v363, a0, a1, v355);
																v369 = bsl_r(v363, ceq_r(v367, R([vdupq_n_u32(0); 1])), v361);
																v372 = v369;
																break 'b90;
															} else {
																v372 = v361;
																break 'b90;
															}
														}
														'b99: {
															v373 = v372;
															v374 = and_r(v341, v373);
															v375 = bic_r(v341, v374);
															v376 = bic_r(v375, v326);
															v377 = any(&v376);
															if v377 {
																'b101: {
																	v379 = v281;
																	v380 = and_r(v376, v379);
																	v381 = any(&v380);
																	if v381 {
																		v391 = i4d481a5e86aef43e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v380, a0, a1, v355, v108);
																		v393 = bsl_r(v380, ceq_r(v391, R([vdupq_n_u32(0); 1])), v281);
																		v396 = v393;
																		break 'b101;
																	} else {
																		v396 = v281;
																		break 'b101;
																	}
																}
																v397 = v396;
																v398 = and_r(v376, v397);
																v399 = orr_r(v374, v398);
																v400 = bic_r(v376, v399);
																v401 = bic_r(v400, v326);
																v402 = any(&v401);
																if v402 {
																	v404 = fla(cx.fp as u64 + 15616, 48);
																	v405 = fla(cx.fp as u64 + 17152, 48);
																	i0fccaa79ad2ae87e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v401, a0, a1, v355, v108);
																	v407 = fla(cx.fp as u64 + 34304, 48);
																	cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v401, 48);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v401, 48);
																	v410 = fla(cx.fp as u64 + 15660, 48);
																	v411 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																	v413 = ceq_r(v411, splat(0u32 as u32));
																	v414 = and_r(v401, v413);
																	v415 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v327);
																	v416 = orr_r(v326, v414);
																	v417 = bic_r(v401, v399);
																	v418 = bic_r(v417, v416);
																	v419 = any(&v418);
																	if v419 {
																		'b115: {
																			v422 = fla(cx.fp as u64 + 18688, 4);
																			v423 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v418, splat64(a0 as u64), splat64(a1 as u64), v355, v108, v422);
																			v424 = cne_r(v423, splat(0u32 as u32));
																			v425 = and_r(v424, splat(1));
																			v427 = ceq_r(v328, splat(4294967295u32 as u32));
																			v428 = bic_r(v418, v427);
																			v429 = any(&v428);
																			if v429 {
																				'b118: {
																					v433 = cne_r(a3, splat(1u32 as u32));
																					v434 = bic_r(v428, v433);
																					v435 = any(&v434);
																					if v435 {
																						'b123: {
																							v445 = and_r(v424, ceq_r(v329, R([vdupq_n_u32(0); 1])));
																							v446 = v445;
																							v447 = bic_r(v434, v446);
																							v448 = any(&v447);
																							if v448 {
																								'b124: {
																									v455 = ceq_r(v425, and_r(v329, splat(1)));
																									v456 = v455;
																									v457 = and_r(v447, v456);
																									v458 = any(&v457);
																									if v458 {
																										v465 = fla(cx.fp as u64 + 19968, 48);
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v457, 48);
																										v467 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v468 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v457, v467, 65536u64);
																										v469 = fla(cx.fp as u64 + 19976, 48);
																										v470 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v471 = add64(v468, v470);
																										v473 = lt64(v471, v468);
																										v474 = bic_r(v457, v473);
																										v475 = bsl_w(v474, v471, splat64(18446744073709551615u64 as u64));
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v457, 48);
																										v477 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v478 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v457, v477, 65536u64);
																										v479 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v480 = add64(v478, v479);
																										v482 = lt64(v480, v478);
																										v483 = bic_r(v457, v482);
																										v486 = bsl_r(v457, lt64(v475, bsl_w(v483, v480, splat64(18446744073709551615u64 as u64))), v455);
																										v489 = v486;
																										break 'b124;
																									} else {
																										v489 = v455;
																										break 'b124;
																									}
																								}
																								v490 = bsl_r(v447, v489, v445);
																								v461 = v490;
																								break 'b123;
																							} else {
																								v461 = v445;
																								break 'b123;
																							}
																						}
																						v463 = bsl_r(v434, and_r(v461, splat(1)), splat((0i64 as i32) as u32));
																						v451 = v463;
																						break 'b118;
																					} else {
																						v451 = splat((0i64 as i32) as u32);
																						break 'b118;
																					}
																				}
																				v452 = bsl_r(v428, v451, splat((1i64 as i32) as u32));
																				v438 = v452;
																				break 'b115;
																			} else {
																				v438 = splat((1i64 as i32) as u32);
																				break 'b115;
																			}
																		}
																		v440 = cne_r(v438, R([vdupq_n_u32(0); 1]));
																		v441 = and_r(v418, v440);
																		v442 = any(&v441);
																		if v442 {
																			v492 = bsl_r(v441, v355, v328);
																			v493 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v493, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v495 = fla(cx.fp as u64 + 15624, 48);
																			v496 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v496, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v498 = fla(cx.fp as u64 + 15632, 48);
																			v499 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v499, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v501 = fla(cx.fp as u64 + 15640, 48);
																			v502 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v502, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v504 = fla(cx.fp as u64 + 15648, 48);
																			v505 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v505, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v507 = fla(cx.fp as u64 + 15656, 48);
																			v508 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v441, v508, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v510 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v441, v510, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v512 = bsl_r(v441, v424, v329);
																			(v384, v385, v386, v387) = (v416, v415, v492, v512);
																			break 'b99;
																		} else {
																			(v384, v385, v386, v387) = (v416, v415, v328, v329);
																			break 'b99;
																		}
																	} else {
																		(v384, v385, v386, v387) = (v416, v415, v328, v329);
																		break 'b99;
																	}
																} else {
																	(v384, v385, v386, v387) = (v326, v327, v328, v329);
																	break 'b99;
																}
															} else {
																(v384, v385, v386, v387) = (v326, v327, v328, v329);
																break 'b99;
															}
														}
														v388 = bic_r(v341, v384);
														v389 = any(&v388);
														if v389 {
															v516 = bsl_r(v388, add_r(v325, splat(1u32 as u32)), v325);
															(v324, v325, v326, v327, v328, v329) = (v388, v516, v384, v385, v386, v387);
															continue 'l68;
														} else {
															(v332, v333, v334, v335) = (v384, v386, v385, v387);
															break 'b81;
														}
													} else {
														(v332, v333, v334, v335) = (v326, v328, v327, v329);
														break 'b81;
													}
												} else {
													(v332, v333, v334, v335) = (v326, v328, v327, v329);
													break 'b81;
												}
											}
											v336 = bic_r(v246, v332);
											v337 = any(&v336);
											if v337 {
												v520 = ceq_r(v333, splat(4294967295u32 as u32));
												v521 = and_r(v336, v520);
												v522 = bsl_r(v521, splat(if false { u32::MAX } else { 0 }), v334);
												v523 = orr_r(v332, v521);
												v524 = bic_r(v336, v244);
												v525 = bic_r(v524, v523);
												v526 = any(&v525);
												if v526 {
													'b100: {
														v530 = ceq_r(v335, R([vdupq_n_u32(0); 1]));
														v531 = and_r(v525, v530);
														v533 = bsl_r(v531, add_r(v80, splat(1u32 as u32)), v80);
														v534 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v525, v260, v110, v111);
														v535 = bsl_w(v525, v534, v110);
														v536 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
														v537 = ge64(splat64(4294967295u64 as u64), v111);
														v540 = and_r(v537, ge64(splat64(4294967295u64 as u64), v536));
														v541 = and_r(v525, v540);
														v543 = shr64(mul64(v111, v536), (16u64 as u32) % 64);
														v544 = bic_r(v525, v244);
														v545 = bic_r(v544, v541);
														v546 = any(&v545);
														if v546 {
															v550 = ge64(v111, v536);
															v551 = bic_r(v545, v550);
															v552 = bsl_w(v551, v536, v111);
															v553 = bsl_w(v551, v111, v536);
															v555 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v545, shr64(v552, (16u64 as u32) % 64), v553);
															v556 = bsl_w(v545, v555, v543);
															v559 = v556;
															break 'b100;
														} else {
															v559 = v543;
															break 'b100;
														}
													}
													'b108: {
														v560 = bsl_w(v525, v559, v111);
														if a7 {
															v562 = v36.wrapping_add(88u32);
															v563 = add_r(splat(v562 as u32), v333);
															v565 = add64(splat64(a6 as u64), cat_w(v563, R([vdupq_n_u32(0); 1])));
															v566 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
															{ let i = words1(v563); stj_u8(v525, and_r(v566, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v569 = v36.wrapping_add(152u32);
															v571 = add_r(splat(v569 as u32), mul_r(splat(4u32 as u32), v333));
															v573 = add64(splat64(a6 as u64), cat_w(v571, R([vdupq_n_u32(0); 1])));
															v574 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															v576 = lt64(splat64(4294967295u64 as u64), v574);
															v577 = bic_r(v525, v576);
															v578 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															{ let i = words1(v571); stj_u32(v525, bsl_r(v577, (lo::<1, 2>(v578)), splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v582 = v36.wrapping_add(24u32);
															v583 = add_r(splat(v582 as u32), v81);
															v585 = add64(splat64(a6 as u64), cat_w(v583, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v583); stj_u8(v525, and_r(v333, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v591 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v333, R([vdupq_n_u32(0); 1]))), splat(63)));
													v593 = bsl_w(v525, orr_r(v82, v591), v82);
													v595 = bsl_w(v525, orr_r(v108, v591), v108);
													v597 = bsl_r(v525, add_r(v81, splat(1u32 as u32)), v81);
													(v250, v251, v252, v253, v254, v255, v256, v257) = (v523, v595, v522, v535, v560, v533, v597, v593);
													break 'b43;
												} else {
													(v250, v251, v252, v253, v254, v255, v256, v257) = (v523, v108, v522, v110, v111, v80, v81, v82);
													break 'b43;
												}
											} else {
												(v250, v251, v252, v253, v254, v255, v256, v257) = (v332, v108, v334, v110, v111, v80, v81, v82);
												break 'b43;
											}
										}
									}
								} else {
									(v250, v251, v252, v253, v254, v255, v256, v257) = (v106, v108, v109, v110, v111, v80, v81, v82);
									break 'b43;
								}
							} else {
								(v250, v251, v252, v253, v254, v255, v256, v257) = (v106, v108, v109, v110, v111, v80, v81, v82);
								break 'b43;
							}
						}
						v258 = bic_r(v90, v250);
						(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v258, v251, v250, v252, v253, v254, v255, v256, v257);
						continue 'l7;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b26: {
			v85 = bic_r(v7, v76);
			v86 = any(&v85);
			if v86 {
				'b32: {
					if a7 {
						if v86 {
							(v610, v611) = (0u32, v81);
							'l37: loop {
								'b50: {
									v612 = (v610 as u64);
									v616 = eq64(and_r(shr64(v82, (v612 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v617 = and_r(v85, v616);
									v618 = any(&v617);
									if v618 {
										v622 = v36.wrapping_add(24u32);
										v623 = add_r(splat(v622 as u32), v611);
										v625 = add64(splat64(a6 as u64), cat_w(v623, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v623); stj_u8(v617, splat(((v610 as u8)) as u32), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v629 = bsl_r(v617, add_r(v611, splat(1u32 as u32)), v611);
										v632 = v629;
										break 'b50;
									} else {
										v632 = v611;
										break 'b50;
									}
								}
								if v86 {
									v634 = v610.wrapping_add(1u32);
									if v86 {
										if ((v634 < 64u32)) {
											(v610, v611) = (v634, v632);
											continue 'l37;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(((a4 as u64)) as *mut u64).write_unaligned((l64(v78)[last(&v85)] as u64));
				(((a5 as u64)) as *mut u32).write_unaligned((words1(v80)[last(&v85)] as u32));
				(((a8 as u64)) as *mut u32).write_unaligned((words1(v81)[last(&v85)] as u32));
				v608 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v77);
				v601 = v608;
				break 'b26;
			} else {
				v601 = v77;
				break 'b26;
			}
		}
		return v601;
	}
}

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92fa3ce3e4219db1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v194: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<1>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a2)[first(&v4)] as u64);
		v28 = eq64(a2, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a3)[first(&v4)] as u64);
		v33 = eq64(a3, splat64(v31 as u64));
		v34 = bic_r(v4, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a4)[first(&v4)] as u64);
		v38 = eq64(a4, splat64(v36 as u64));
		v39 = bic_r(v4, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			(v48, v49, v50) = (v4, v10, splat(if v16 { u32::MAX } else { 0 }));
			'l3: loop {
				(v52, v53, v54, v55, v56) = (v48, splat(0u32 as u32), v49, v50, splat(if false { u32::MAX } else { 0 }));
				'l5: loop {
					'b10: {
						v57 = any(&v52);
						if v57 {
							v72 = lda_u32(add64(a1, splat64(52u64 as u64)), v52);
							v74 = clt_r(v53, v72);
							v75 = and_r(v52, v74);
							v76 = any(&v75);
							if v76 {
								'b17: {
									v79 = lda_u64(a2, v75);
									v80 = cat_w(v53, R([vdupq_n_u32(0); 1]));
									v84 = ne64(and_r(shrv64(v79, and_r(lo::<1, 2>(v80), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
									v85 = and_r(v75, v84);
									v86 = bic_r(v75, v85);
									v87 = bic_r(v86, v54);
									v88 = any(&v87);
									if v88 {
										'b18: {
											v91 = lda_u64(a2, v87);
											v92 = fla(cx.fp as u64 + 10240, 4);
											v93 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v87, a0, a1, v53, v91, v92);
											v94 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(16 * r))));
											v95 = ceq_r(v94, splat(0u32 as u32));
											v96 = v95;
											v97 = bic_r(v87, v96);
											v98 = any(&v97);
											if v98 {
												v107 = lda_u64(a2, v97);
												v108 = i55d0110974efa630(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v97, a0, a1, v53, v107);
												v110 = bsl_r(v97, ceq_r(v108, R([vdupq_n_u32(0); 1])), v95);
												v113 = v110;
												break 'b18;
											} else {
												v113 = v95;
												break 'b18;
											}
										}
										v114 = v113;
										v115 = and_r(v87, v114);
										v116 = orr_r(v85, v115);
										v117 = bic_r(v87, v116);
										v118 = bic_r(v117, v54);
										v119 = any(&v118);
										if v119 {
											'b25: {
												v121 = fla(cx.fp as u64 + 10496, 48);
												v122 = lda_u64(a2, v118);
												v123 = fla(cx.fp as u64 + 12032, 48);
												v124 = (l64(a0)[first(&v118)] as u64);
												v126 = eq64(a0, splat64(v124 as u64));
												v127 = bic_r(v118, v126);
												v128 = (l64(a1)[first(&v118)] as u64);
												v130 = eq64(a1, splat64(v128 as u64));
												v131 = bic_r(v118, v130);
												v132 = orr_r(v127, v131);
												v133 = any(&v132);
												if v133 {
													i8487a996847a1b2f(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v118, a0, a1, v53, v122);
													v137 = fla(cx.fp as u64 + 28672, 48);
													cpy(at((cx.fp as u64 + 12032), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v118, 48);
													break 'b25;
												} else {
													i0fccaa79ad2ae87e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v118, v124, v128, v53, v122);
													v141 = fla(cx.fp as u64 + 28672, 48);
													cpy(at((cx.fp as u64 + 12032), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v118, 48);
													break 'b25;
												}
											}
											cpy(at((cx.fp as u64 + 10496), iota(0), 48), at((cx.fp as u64 + 12032), iota(0), 48), &v118, 48);
											v145 = fla(cx.fp as u64 + 10540, 48);
											v146 = ld_u32(((cx.fp as u64 + 10540)) as *const u8, iota(0), 48);
											v148 = ceq_r(v146, splat(0u32 as u32));
											v149 = and_r(v118, v148);
											v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v55);
											v151 = orr_r(v54, v149);
											v152 = bic_r(v118, v116);
											v153 = bic_r(v152, v151);
											v154 = any(&v153);
											if v154 {
												'b30: {
													v156 = lda_u64(a3, v153);
													v157 = lda_u64(a4, v153);
													v158 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v153, v121, v156, v157);
													sta_u64(a3, v153, v158);
													v160 = lda_u64(a4, v153);
													v161 = fla(cx.fp as u64 + 10504, 48);
													v162 = ld_u64(((cx.fp as u64 + 10504)) as *const u8, iota(0), 48);
													v163 = ge64(splat64(4294967295u64 as u64), v160);
													v166 = and_r(v163, ge64(splat64(4294967295u64 as u64), v162));
													v167 = and_r(v153, v166);
													v169 = shr64(mul64(v160, v162), (16u64 as u32) % 64);
													v170 = bic_r(v153, v116);
													v171 = bic_r(v170, v167);
													v172 = any(&v171);
													if v172 {
														v176 = ge64(v160, v162);
														v177 = bic_r(v171, v176);
														v178 = bsl_w(v177, v162, v160);
														v179 = bsl_w(v177, v160, v162);
														v181 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v171, shr64(v178, (16u64 as u32) % 64), v179);
														v182 = bsl_w(v171, v181, v169);
														v185 = v182;
														break 'b30;
													} else {
														v185 = v169;
														break 'b30;
													}
												}
												sta_u64(a4, v153, v185);
												v187 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v80), splat(63)));
												v188 = lda_u64(a2, v153);
												sta_u64(a2, v153, orr_r(v188, v187));
												v191 = bsl_r(v153, splat(if true { u32::MAX } else { 0 }), v56);
												(v101, v102, v103) = (v151, v150, v191);
												break 'b17;
											} else {
												(v101, v102, v103) = (v151, v150, v56);
												break 'b17;
											}
										} else {
											(v101, v102, v103) = (v54, v55, v56);
											break 'b17;
										}
									} else {
										(v101, v102, v103) = (v54, v55, v56);
										break 'b17;
									}
								}
								v104 = bic_r(v75, v101);
								v105 = any(&v104);
								if v105 {
									v194 = bsl_r(v104, add_r(v53, splat(1u32 as u32)), v53);
									(v52, v53, v54, v55, v56) = (v104, v194, v101, v102, v103);
									continue 'l5;
								} else {
									(v59, v60, v61) = (v101, v103, v102);
									break 'b10;
								}
							} else {
								(v59, v60, v61) = (v54, v56, v55);
								break 'b10;
							}
						} else {
							(v59, v60, v61) = (v54, v56, v55);
							break 'b10;
						}
					}
					v62 = bic_r(v48, v59);
					v64 = ceq_r(v60, R([vdupq_n_u32(0); 1]));
					v65 = and_r(v62, v64);
					v66 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v61);
					v67 = orr_r(v59, v65);
					v68 = bic_r(v48, v67);
					v69 = any(&v68);
					if v69 {
						(v48, v49, v50) = (v68, v67, v66);
						continue 'l3;
					} else {
						v46 = v66;
						break 'b4;
					}
				}
			}
		} else {
			v44 = i467c715a009ec5e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, v26, v31, v36);
			v46 = v44;
			break 'b4;
		}
	}
	return v46;
}

/// `member_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9314fa1e20faccd3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b5: {
		v3 = k;
		v11 = (l64(a0)[first(&v3)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a2, splat(0u32 as u32));
			v19 = and_r(v3, v18);
			v20 = bic_r(v3, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v20), R([vdupq_n_u32(0); 1]));
					v29 = v28;
					v30 = and_r(v20, v29);
					v31 = bic_r(v20, v29);
					v32 = lda_u64(a0, v30);
					v39 = lda_u64(add64(v32, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v30);
					v41 = and_r(ne64(v39, splat64(0u64 as u64)), splat(1));
					v42 = any(&v31);
					if v42 {
						v45 = i58ab2e9d8d167b8d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2);
						v47 = bsl_r(v31, and_r(v45, splat(1)), v41);
						v50 = v47;
						break 'b8;
					} else {
						v50 = v41;
						break 'b8;
					}
				}
				v52 = bsl_r(v20, cne_r(v50, R([vdupq_n_u32(0); 1])), splat(if false { u32::MAX } else { 0 }));
				v25 = v52;
				break 'b5;
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = i552befc97a658626(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `plan_order_patterns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93639be95d6da31d(cx: Cx) {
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
	i3e8ff597922d090b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_mark_groups`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937a21a4c1646933(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v209: u32;
	let mut v67: u32;
	let mut v113: u32;
	let mut v82: u32;
	let mut v203: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v109: u32;
	let mut v117: u32;
	let mut v91: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b11: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v53 = any(&v1);
						if v53 {
							if ((0u32 < v44)) {
								(v58, v59, v60) = (0u32, 0u32, 0u32);
								'l14: loop {
									'b26: {
										v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v67 == 6u32)) {
											v82 = 1u32;
											break 'b26;
										} else {
											v82 = v59;
											break 'b26;
										}
									}
									'b35: {
										if ((v67 == 1u32)) {
											v86 = (v60 | 1u32.wrapping_shl(v58 as u32));
											v89 = v86;
											break 'b35;
										} else {
											v89 = v60;
											break 'b35;
										}
									}
									if v53 {
										v91 = v58.wrapping_add(1u32);
										if v53 {
											if ((v91 < v44)) {
												(v58, v59, v60) = (v91, v82, v89);
												continue 'l14;
											} else {
												(v70, v71) = (v82, v89);
												break 'b11;
											}
										} else {
											(v70, v71) = (v82, v89);
											break 'b11;
										}
									} else {
										(v70, v71) = (v82, v89);
										break 'b11;
									}
								}
							} else {
								(v70, v71) = (0u32, 0u32);
								break 'b11;
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b11;
						}
					}
					'b23: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v109 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v109 < 8u32)) {
												v117 = v109;
												break 'b40;
											} else {
												v117 = 8u32;
												break 'b40;
											}
										}
										if v53 {
											if ((1u32 <= v117)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l49: loop {
													'b54: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v113 = v121;
																	break 'b23;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													}
													'b61: {
														if v53 {
															'b64: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i042f65d905acc77c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i5659b862d0c5a37a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i042f65d905acc77c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b64;
																					} else {
																						v184 = v121;
																						break 'b64;
																					}
																				} else {
																					v184 = v121;
																					break 'b64;
																				}
																			} else {
																				v184 = v121;
																				break 'b64;
																			}
																		} else {
																			v184 = v121;
																			break 'b64;
																		}
																	} else {
																		v184 = v121;
																		break 'b64;
																	}
																} else {
																	v184 = v121;
																	break 'b64;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b61;
														} else {
															(v155, v156) = (v119, v121);
															break 'b61;
														}
													}
													if v53 {
														v194 = v120.wrapping_add(1u32);
														if v53 {
															if ((v194 <= v117)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l49;
															} else {
																v113 = v156;
																break 'b23;
															}
														} else {
															v113 = v156;
															break 'b23;
														}
													} else {
														v113 = v156;
														break 'b23;
													}
												}
											} else {
												v113 = 0u32;
												break 'b23;
											}
										} else {
											v113 = 0u32;
											break 'b23;
										}
									} else {
										v113 = 0u32;
										break 'b23;
									}
								} else {
									v113 = 0u32;
									break 'b23;
								}
							} else {
								v113 = 0u32;
								break 'b23;
							}
						} else {
							v113 = 0u32;
							break 'b23;
						}
					}
					if v53 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v113.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
						continue 'l3;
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

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9396a7b51992598c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93fea3a2f8022e85(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 512, 64);
	v9 = (!63u32);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a0.wrapping_add(((((623u32 & v9)) as u64))) as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 520, 64);
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 524, 64);
	{ let i = words1(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 528, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla(cx.fp as u64 + 532, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla(cx.fp as u64 + 536, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64 + 536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla(cx.fp as u64 + 540, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64 + 540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla(cx.fp as u64 + 544, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64 + 544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla(cx.fp as u64 + 548, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64 + 548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla(cx.fp as u64 + 552, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64 + 552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla(cx.fp as u64 + 556, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64 + 556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla(cx.fp as u64 + 560, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64 + 560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla(cx.fp as u64 + 564, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64 + 564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla(cx.fp as u64 + 568, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64 + 568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla(cx.fp as u64 + 572, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64 + 572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla(cx.fp as u64 + 3072, 64);
	cpy(at((cx.fp as u64 + 3072), iota(0), 64), at((cx.fp as u64 + 512), iota(0), 64), &v1, 64);
	return ;
}

