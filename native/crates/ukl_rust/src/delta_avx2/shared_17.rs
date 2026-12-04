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
pub(super) unsafe fn i294878e44be98405(cx: Cx) {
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
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: u64;
	let mut v130: u32;
	let mut v131: bool;
	let mut v145: R<1>;
	let mut v142: u32;
	let mut v143: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v146: bool;
	let mut v154: R<1>;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v162: u32;
	let mut v156: i32;
	let mut v158: R<1>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v235: u32;
	let mut v236: u32;
	let mut v256: u32;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v264: R<2>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v267: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v462: R<2>;
	let mut v463: u64;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v472: R<2>;
	let mut v473: u64;
	let mut v477: u64;
	let mut v479: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: u32;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: u32;
	let mut v294: R<2>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v496: u32;
	let mut v497: u64;
	let mut v516: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: bool;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: u32;
	let mut v520: R<2>;
	let mut v521: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v538: R<1>;
	let mut v540: R<2>;
	let mut v541: u32;
	let mut v635: R<2>;
	let mut v636: u64;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v639: u32;
	let mut v643: u64;
	let mut v644: u64;
	let mut v646: R<2>;
	let mut v647: u64;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v429: R<2>;
	let mut v430: R<1>;
	let mut v431: u32;
	let mut v432: u32;
	let mut v433: u32;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: u32;
	let mut v549: R<1>;
	let mut v552: R<2>;
	let mut v555: R<1>;
	let mut v558: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v404: u32;
	let mut v379: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v388: R<2>;
	let mut v392: u32;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v395: u32;
	let mut v396: u32;
	let mut v567: u32;
	let mut v568: R<2>;
	let mut v569: u64;
	let mut v593: R<2>;
	let mut v594: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v402: u32;
	let mut v570: u32;
	let mut v575: u32;
	let mut v577: u64;
	let mut v581: u32;
	let mut v583: u64;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v588: R<2>;
	let mut v589: u64;
	let mut v590: u32;
	let mut v596: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v607: bool;
	let mut v415: u32;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v617: R<2>;
	let mut v618: u64;
	let mut v619: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: u64;
	let mut v629: u64;
	let mut v630: u32;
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
		v57 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v41 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v41.wrapping_add((((v42 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v41.wrapping_add((((v42.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v41.wrapping_add((((v42.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v92 = iota(cx.lid0);
	v93 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v94 = (cx.fp as u64 + 16896);
	v95 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v14, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40);
	v97 = (cx.fp as u64 + 71680);
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v19, v17, v91);
	if ((v100 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v104 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v19, v17, v100);
			v108 = v15.wrapping_add((((v100.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v111 = v16.wrapping_add(((v100.wrapping_mul(v59) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = v18.wrapping_add(v117);
			v119 = v19.wrapping_add(v117);
			v120 = v91.wrapping_sub(v104);
			v122 = ceq_r(v92, splat(0u32 as u32));
			v123 = any(&v122);
			if v123 {
				'b17: {
					v125 = v46.wrapping_add(0u64);
					v130 = (((v118.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = (v120 >= v130);
					if v131 {
						v145 = splat(if v131 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v142 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v143 = (v142 != 0u32);
							if v143 {
								v154 = splat(if v143 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v150 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v152 = bsl_r(v122, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
								v154 = v152;
								break 'b24;
							}
						}
						v156 = (words1(and_r(v154, splat(1)))[first(&v122)] as i32);
						v158 = bsl_r(v122, splat(if ((v156 != 0)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
						v145 = v158;
						break 'b17;
					}
				}
				'b27: {
					v146 = (words1(v145)[first(&v122)] != 0);
					if v146 {
						v162 = 1u32;
						break 'b27;
					} else {
						v162 = 0u32;
						break 'b27;
					}
				}
				(((v125 as u64)) as *mut u32).write_unaligned(v162);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v136 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v137 = (v136 != 0u32);
		if v137 {
			return;
		} else {
			'b28: {
				v166 = fla(cx.fp as u64 + 29184, 216);
				v167 = fla(cx.fp as u64 + 36096, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v108, v111, false);
				v169 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v13, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v13, 216);
				v172 = fla(cx.fp as u64 + 43008, 64);
				v173 = v108.wrapping_add(4u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v174);
				v176 = fla(cx.fp as u64 + 29396, 216);
				v177 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v178 = (((cx.fp as u64 + 29396).wrapping_add(first(&v13) as u64 * 216)) as *const u32).read_unaligned();
				v179 = fla(cx.fp as u64 + 45056, 64);
				v181 = splat(if ((v175 == v175)) { u32::MAX } else { 0 });
				v182 = bic_r(v13, v181);
				v183 = any(&v182);
				if v183 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, splat64(v175 as u64), splat(v178 as u32));
					v186 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v13, 64);
					break 'b28;
				} else {
					i52579fc71ee38056(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v175, v178);
					v190 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v13, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v13, 64);
				v194 = (((v173 as u64)) as *const u32).read_unaligned();
				v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v194);
				v196 = fla(cx.fp as u64 + 47360, 104);
				v198 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v198);
				v200 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v13, 64);
				v202 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v203 = (((cx.fp as u64 + 54784).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v205 = (((v203.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v206 = fla(cx.fp as u64 + 50688, 104);
				v208 = splat(if ((v199 == v199)) { u32::MAX } else { 0 });
				v209 = bic_r(v13, v208);
				v210 = (l64(v166)[first(&v13)] as u64);
				v212 = eq64(v166, splat64(v210 as u64));
				v213 = bic_r(v13, v212);
				v214 = orr_r(v209, v213);
				v215 = any(&v214);
				if v215 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, splat64(v199 as u64), v166, splat(v205 as u32));
					v218 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v13, 104);
					break 'b31;
				} else {
					ibfbfddc268d6d981(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v199, v210, v205);
					v222 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v13, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v13, 104);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v13, 64);
				v227 = fla(cx.fp as u64 + 60416, 64);
				cpy(at((cx.fp as u64 + 60416), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v13, 64);
				v229 = ld_u64(((cx.fp as u64 + 60416)) as *const u8, iota(0), 64);
				v230 = (((cx.fp as u64 + 60416).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v232 = (((v230.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v232)) {
					(v235, v236) = (0u32, 0u32);
					'l34: loop {
						'b49: {
							v237 = add_r(splat(v235 as u32), v92);
							v239 = clt_r(v237, splat(v232 as u32));
							v240 = bic_r(v13, v239);
							v241 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
							v242 = fla(cx.fp as u64 + 54836, 64);
							v243 = ld_u32(((cx.fp as u64 + 54836)) as *const u8, iota(0), 64);
							v244 = mul_r(splat(4u32 as u32), v237);
							v248 = lda_u32(add64(v241, cat_w(add_r(v243, v244), R([vdupq_n_u32(0); 1]))), v239);
							v249 = bsl_r(v240, splat(0u32 as u32), v248);
							v250 = fla(cx.fp as u64 + 59392, 8);
							v251 = and_r(v92, splat(7));
							v252 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-3))));
							v253 = v93.checked_div(8u32).unwrap_or(0);
							if ((v253 <= 1u32)) {
								v264 = fla(cx.fp as u64 + 62464, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(8 * r), v.0[r]); } }
								(v269, v270) = (v249, 1u32);
								'l40: loop {
									v271 = { let v = words1(v269); let l = words1(splat(v270 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v272 = iota(cx.lid0 % 32);
									v274 = cge_r(v272, splat(v270 as u32));
									v275 = bic_r(v13, v274);
									v276 = bsl_r(v275, v269, v271);
									v278 = cge_r(v251, splat(v270 as u32));
									v280 = bsl_r(v278, add_r(v269, v276), v269);
									v281 = v270.wrapping_shl(1u32 as u32);
									if ((v281 < 8u32)) {
										(v269, v270) = (v280, v281);
										continue 'l40;
									} else {
										v285 = { let v = words1(v280); let l = words1(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v285; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(8 * r), v.0[r]); } }
										v287 = fla(cx.fp as u64 + 62208, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v280, v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v290 = fla(cx.fp as u64 + 62212, 8);
										v291 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
										v292 = (((cx.fp as u64 + 62464).wrapping_add(first(&v13) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v292 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v294 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v13, 8);
										break 'b49;
									}
								}
							} else {
								v267 = fla(cx.fp as u64 + 62464, 4);
								(v303, v304) = (v249, 1u32);
								'l41: loop {
									v305 = { let v = words1(v303); let l = words1(splat(v304 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v306 = iota(cx.lid0 % 32);
									v308 = cge_r(v306, splat(v304 as u32));
									v309 = bic_r(v13, v308);
									v310 = bsl_r(v309, v303, v305);
									v312 = cge_r(v251, splat(v304 as u32));
									v314 = bsl_r(v312, add_r(v303, v310), v303);
									v315 = v304.wrapping_shl(1u32 as u32);
									if ((v315 < 8u32)) {
										(v303, v304) = (v314, v315);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v314; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(8 * r), v.0[r]); } }
											v321 = ceq_r(v251, splat(7u32 as u32));
											v322 = any(&v321);
											if v322 {
												v326 = add64(splat64(v46 as u64), mul64(cat_w(v252, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v327 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
												{ let i = words1(v252); stj_u32(v321, v327, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v253 <= 8u32)) {
												v335 = clt_r(v251, splat(v253 as u32));
												v336 = bic_r(v13, v335);
												v340 = ld_u32(base_on(&v335, 0u64.wrapping_add((v46 as u64))), ix_on(v335, v251), 4);
												v341 = bsl_r(v336, splat(0u32 as u32), v340);
												(v349, v350) = (v341, 1u32);
												'l70: loop {
													v351 = { let v = words1(v349); let l = words1(splat(v350 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v353 = cge_r(v306, splat(v350 as u32));
													v354 = bic_r(v13, v353);
													v355 = bsl_r(v354, v349, v351);
													v357 = cge_r(v251, splat(v350 as u32));
													v359 = bsl_r(v357, add_r(v349, v355), v349);
													v360 = v350.wrapping_shl(1u32 as u32);
													if ((v360 < 8u32)) {
														(v349, v350) = (v359, v360);
														continue 'l70;
													} else {
														v364 = fla(cx.fp as u64 + 62208, 8);
														v365 = sub_r(v359, v341);
														v367 = { let v = words1(v365); let l = words1(and_r(v252, splat(7u32 as u32))); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v368 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v367, v368), v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v372 = fla(cx.fp as u64 + 62212, 8);
														v373 = { let v = words1(v359); let l = words1(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v373, |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v123 {
														'b84: {
															if v123 {
																if ((0u32 < v253)) {
																	(v395, v396) = (0u32, 0u32);
																	'l87: loop {
																		v399 = v46.wrapping_add((((v395 as u64)).wrapping_mul(4u64)));
																		v400 = (((v399 as u64)) as *const u32).read_unaligned();
																		(((v399 as u64)) as *mut u32).write_unaligned(v396);
																		v402 = v396.wrapping_add(v400);
																		if v123 {
																			v415 = v395.wrapping_add(1u32);
																			if v123 {
																				if ((v415 < v253)) {
																					(v395, v396) = (v415, v402);
																					continue 'l87;
																				} else {
																					v404 = v402;
																					break 'b84;
																				}
																			} else {
																				v404 = v402;
																				break 'b84;
																			}
																		} else {
																			v404 = v402;
																			break 'b84;
																		}
																	}
																} else {
																	v404 = 0u32;
																	break 'b84;
																}
															} else {
																v404 = 0u32;
																break 'b84;
															}
														}
														(((v46.wrapping_add((((v253 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v404);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v379 = fla(cx.fp as u64 + 62208, 8);
												v383 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v252, 4);
												v384 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v383, v384), v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v388 = fla(cx.fp as u64 + 62212, 8);
												v392 = (((v46.wrapping_add((((v253 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v392 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b81;
											}
										}
										v345 = fla(cx.fp as u64 + 62208, 8);
										v346 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v13, 8);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v297 = fla(cx.fp as u64 + 63488, 8);
							v298 = fla(cx.fp as u64 + 59648, 8);
							cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 63488), iota(0), 8), &v13, 8);
							cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v13, 8);
							v301 = any(&v239);
							if v301 {
								'b67: {
									v424 = cne_r(v249, splat(0u32 as u32));
									v425 = and_r(v239, v424);
									v426 = any(&v425);
									if v426 {
										v436 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
										v437 = fla(cx.fp as u64 + 54840, 64);
										v438 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
										v439 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
										sta_u32(add64(v436, cat_w(add_r(v438, mul_r(splat(4u32 as u32), add_r(splat(v236 as u32), v439))), R([vdupq_n_u32(0); 1]))), v425, v237);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v448 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
								v449 = fla(cx.fp as u64 + 54808, 64);
								v450 = ld_u32(((cx.fp as u64 + 54808)) as *const u8, iota(0), 64);
								v453 = add64(v448, cat_w(add_r(v450, v244), R([vdupq_n_u32(0); 1])));
								v454 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
								sta_u32(v453, v239, sub_r(add_r(add_r(splat(v236 as u32), v454), v249), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v429 = fla(cx.fp as u64 + 59396, 8);
						v430 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
						v431 = (((cx.fp as u64 + 59396).wrapping_add(first(&v13) as u64 * 8)) as *const u32).read_unaligned();
						v432 = v236.wrapping_add(v431);
						v433 = v235.wrapping_add(v93);
						if ((v433 < v232)) {
							(v235, v236) = (v433, v432);
							continue 'l34;
						} else {
							v256 = v432;
							break 'b35;
						}
					}
				} else {
					v256 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v258 = cne_r(v92, splat(0u32 as u32));
				v259 = bic_r(v13, v258);
				v260 = any(&v259);
				if v260 {
					v462 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v463 = (((cx.fp as u64 + 54784).wrapping_add(first(&v259) as u64 * 64)) as *const u64).read_unaligned();
					v464 = fla(cx.fp as u64 + 54840, 64);
					v465 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
					v466 = (((cx.fp as u64 + 54840).wrapping_add(first(&v259) as u64 * 64)) as *const u32).read_unaligned();
					(((v463.wrapping_add(((v466.wrapping_add(4u32.wrapping_mul(v256)) as u64))) as u64)) as *mut u32).write_unaligned(v232);
					v472 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v473 = (((cx.fp as u64 + 54784).wrapping_add(first(&v259) as u64 * 64)) as *const u64).read_unaligned();
					(((v473.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v256);
					v477 = (((v195.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v479 = ic24cbe7da3303a81(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v259, v195, v119, 1u32, ((v477 as u32)), v256);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v13, 64);
				v483 = fla(cx.fp as u64 + 56832, 104);
				cpy(at((cx.fp as u64 + 56832), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v13, 104);
				v485 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v13, 64);
				v487 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v488 = (((cx.fp as u64 + 64000).wrapping_add(first(&v13) as u64 * 64)) as *const u64).read_unaligned();
				v490 = (((v488.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v493 = v490.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v493)) {
					(v496, v497) = (0u32, 0u64);
					'l52: loop {
						v498 = add_r(splat(v496 as u32), v92);
						v500 = clt_r(v498, splat(v493 as u32));
						v501 = bic_r(v13, v500);
						v502 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
						v503 = fla(cx.fp as u64 + 56844, 104);
						v504 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
						v505 = mul_r(splat(8u32 as u32), v498);
						v509 = lda_u64(add64(v502, cat_w(add_r(v504, v505), R([vdupq_n_u32(0); 1]))), v500);
						v510 = bsl_w(v501, splat64(0u64 as u64), v509);
						v511 = fla(cx.fp as u64 + 62208, 16);
						v512 = and_r(v92, splat(7));
						v513 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-3))));
						v514 = v93.checked_div(8u32).unwrap_or(0);
						(v520, v521) = (v510, 1u32);
						'l57: loop {
							v522 = lo::<1, 2>(v520);
							v523 = { let v = words1(v522); let l = words1(splat(v521 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v524 = iota(cx.lid0 % 32);
							v526 = cge_r(v524, splat(v521 as u32));
							v527 = bic_r(v13, v526);
							v528 = bsl_r(v527, v522, v523);
							v530 = lo::<1, 2>(shr64(v520, (32u64 as u32) % 64));
							v531 = { let v = words1(v530); let l = words1(splat(v521 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v534 = shl64(cat_w(bsl_r(v527, v530, v531), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v536 = orr_r(v534, cat_w(v528, R([vdupq_n_u32(0); 1])));
							v538 = cge_r(v512, splat(v521 as u32));
							v540 = bsl_w(v538, add64(v520, v536), v520);
							v541 = v521.wrapping_shl(1u32 as u32);
							if ((v541 < 8u32)) {
								(v520, v521) = (v540, v541);
								continue 'l57;
							} else {
								'b80: {
									v546 = ceq_r(v512, splat(7u32 as u32));
									v547 = any(&v546);
									if v547 {
										v549 = mul_r(splat(2u32 as u32), v513);
										v552 = add64(splat64(v47 as u64), mul64(cat_w(v549, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v549); stj_u32(v546, (lo::<1, 2>(v540)), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v555 = add_r(v549, splat(1u32 as u32));
										v558 = add64(splat64(v47 as u64), mul64(cat_w(v555, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v555); stj_u32(v546, (lo::<1, 2>(shr64(v540, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v514)) {
										(v567, v568, v569) = (0u32, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v570 = 2u32.wrapping_mul(v567);
											v575 = (((v47.wrapping_add((((v570.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v577 = ((v575 as u64)).wrapping_shl(32u64 as u32);
											v581 = (((v47.wrapping_add((((v570 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v583 = (v577 | ((v581 as u64)));
											v585 = clt_r(splat(v567 as u32), v513);
											v586 = bic_r(v13, v585);
											v588 = add64(v568, bsl_w(v586, splat64(0u64 as u64), splat64(v583 as u64)));
											v589 = v569.wrapping_add(v583);
											v590 = v567.wrapping_add(1u32);
											if ((v590 < v514)) {
												(v567, v568, v569) = (v590, v588, v589);
												continue 'l88;
											} else {
												(v593, v594) = (v588, v589);
												break 'b89;
											}
										}
									} else {
										(v593, v594) = (splat64(0u64 as u64), 0u64);
										break 'b89;
									}
								}
								'b98: {
									v596 = fla(cx.fp as u64 + 66560, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v593, v540), v510), |j| (((cx.fp as u64 + 66560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v600 = fla(cx.fp as u64 + 66568, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v594 as u64), |j| (((cx.fp as u64 + 66568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v602 = fla(cx.fp as u64 + 67072, 16);
									cpy(at((cx.fp as u64 + 67072), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v13, 16);
									v604 = fla(cx.fp as u64 + 62720, 16);
									cpy(at((cx.fp as u64 + 62720), iota(0), 16), at((cx.fp as u64 + 67072), iota(0), 16), &v13, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 62720), iota(0), 16), &v13, 16);
									v607 = any(&v500);
									if v607 {
										v613 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
										v614 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
										v617 = add64(v613, cat_w(add_r(v614, v505), R([vdupq_n_u32(0); 1])));
										v618 = (v497 as u64);
										v619 = ld_u64(((cx.fp as u64 + 62208)) as *const u8, iota(0), 16);
										sta_u64(v617, v500, add64(splat64(v618 as u64), v619));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v624 = fla(cx.fp as u64 + 62216, 16);
								v625 = ld_u64(((cx.fp as u64 + 62216)) as *const u8, iota(0), 16);
								v626 = (((cx.fp as u64 + 62216).wrapping_add(first(&v13) as u64 * 16)) as *const u64).read_unaligned();
								v629 = ((((v497 as u64)).wrapping_add(v626)) as u64);
								v630 = v496.wrapping_add(v93);
								if ((v630 < v493)) {
									(v496, v497) = (v630, v629);
									continue 'l52;
								} else {
									v516 = v629;
									break 'b53;
								}
							}
						}
					}
				} else {
					v516 = 0u64;
					break 'b53;
				}
			}
			if v260 {
				v635 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
				v636 = (((cx.fp as u64 + 56832).wrapping_add(first(&v259) as u64 * 104)) as *const u64).read_unaligned();
				v637 = fla(cx.fp as u64 + 56844, 104);
				v638 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
				v639 = (((cx.fp as u64 + 56844).wrapping_add(first(&v259) as u64 * 104)) as *const u32).read_unaligned();
				v643 = v636.wrapping_add(((v639.wrapping_add(8u32.wrapping_mul(v493)) as u64)));
				v644 = (v516 as u64);
				(((v643 as u64)) as *mut u64).write_unaligned(v644);
				v646 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v647 = (((cx.fp as u64 + 54784).wrapping_add(first(&v259) as u64 * 64)) as *const u64).read_unaligned();
				(((v647.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v644);
				return;
			} else {
				return;
			}
		}
	}
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29a19bc7b3c0c6c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v151: u32;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: R<1>;
	let mut v188: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64 + 7936);
	v57 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64 + 52736);
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v56 as u64) as *mut u8, 176); }
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla(cx.fp as u64 + 28160, 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla(cx.fp as u64 + 19968, 248);
				v118 = fla(cx.fp as u64 + 27904, 4);
				v119 = i5eb461a2956a73a5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla(cx.fp as u64 + 28672, 152);
				zro(at((cx.fp as u64 + 28672), iota(0), 152), &v103, 152);
				zro(at((cx.fp as u64 + 28672), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 28672)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 28708, 152);
				zro(at((cx.fp as u64 + 28708), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 28708)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla(cx.fp as u64 + 28744, 152);
				zro(at((cx.fp as u64 + 28744), iota(0), 152), &v103, 72);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64 + 28744)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla(cx.fp as u64 + 28816, 152);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 28816)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 28820, 152);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 28820)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = i2b9fea660ddc9dd5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v136);
				v138 = fla(cx.fp as u64 + 35840, 176);
				cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v56 as u64); 8], &v103, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v103, v138, splat(((v140 as u32)) as u32));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v144);
				v147 = lda_u64(add64(v142, splat64(328u64 as u64)), v103);
				v148 = lo::<1, 2>(v147);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32))));
						v158 = add_r(v154, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64 + 28672).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words1(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
									continue 'l13;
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
			}
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32))));
				v188 = add_r(v184, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29b01635f7e9d19e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v164: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<1>;
	let mut v231: R<1>;
	let mut v237: R<1>;
	let mut v235: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = i27daa594be5b8c33(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
				v84 = i0b1f1729506d293d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, splat64(a0 as u64), sub_r(v77, splat(1u32 as u32)), splat(a1 as u32));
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
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v96)[last(&v18)] as u32));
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
											v137 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, splat64(a0 as u64), splat(a1 as u32), splat(v119 as u32));
											v144 = and_r((lo::<1, 2>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words1(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											(((a0.wrapping_add(((v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v110)] as u32));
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
										v213 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<1, 2>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<1, 2>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<1, 2>(shr64(v223, (32u64 as u32) % 64));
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
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words1(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words1(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words1(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words1(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
						{ let a = [(v295 as u64); 8]; let xs = words1(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<1, 2>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words1(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words1(add_r((lo::<1, 2>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29e2361250ad808e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla(cx.fp as u64 + 512, 24);
	zro(at((cx.fp as u64 + 512), iota(0), 24), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 520, 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i2150159becf7a3e6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 524, 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = ie9fb14999a0e2924(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 528, 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1536, 24);
	cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 512), iota(0), 24), &v1, 24);
	return ;
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29eaeb93b7b3688c(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	v0 = k;
	v6 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla(cx.fp as u64 + 5888, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla(cx.fp as u64 + 5892, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = ieb4cda8709f7e807(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 5900, 24);
	v18 = ieb4cda8709f7e807(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words1(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla(cx.fp as u64 + 7168, 80);
					v38 = fla(cx.fp as u64 + 9728, 80);
					if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla(cx.fp as u64 + 22016, 80);
					cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v33, 80);
					cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v33, 80);
					v43 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla(cx.fp as u64 + 7220, 80);
					v47 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla(cx.fp as u64 + 5908, 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla(cx.fp as u64 + 5904, 24);
			v57 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v6 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla(cx.fp as u64 + 12288, 24);
		cpy(at((cx.fp as u64 + 12288), iota(0), 24), at((cx.fp as u64 + 5888), iota(0), 24), &v0, 24);
		return ;
	}
}

/// `unheld_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f1bd6f00e88c7f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	let mut v107: u32;
	let mut v109: u64;
	let mut v110: R<1>;
	let mut v114: R<2>;
	let mut v115: i32;
	let mut v104: R<2>;
	let mut v124: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = if64bc9b1407db3af(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R(core::array::from_fn(|r| vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1))));
								v58 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, splat64(a3 as u64), v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, a0, a1, a2, v103);
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, splat64(a6 as u64), a7, splat(v103 as u32), v104);
											if v48 {
												v124 = v103.wrapping_add(1u32);
												if v48 {
													if ((v124 < a4)) {
														v103 = v124;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v107 = ((-1i64 as i32) as u32);
							v109 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v110 = mul_r(splat(4u32 as u32), a7);
							v114 = add64(splat64(a6 as u64), add64(splat64(v109 as u64), cat_w(v110, R([vdupq_n_u32(0); 1]))));
							v115 = (v107 as i32);
							{ let i = words1(v110); stj_u32(v47, splat(v115 as u32), |j| ((0u64.wrapping_add((v109 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							ia4d7fcd42b965137(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v47, a6, a7, v115);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a4171668d325cdf(cx: Cx) {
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
	ic544edb992041823(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a9050bc3ec80401(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aaf956210228433(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = icc7b54d688bcb36b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ac8af76e42b5b12(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v32: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v24, v25, v26, v27) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(v25, splat(v22 as u32));
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, splat64(a0 as u64), splat(a1 as u32), v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v56 = bsl_r(v51, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v51, v56, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2afe55a85823b062(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v31: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v31 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7936, 80);
				v17 = fla(cx.fp as u64 + 7424, 4);
				v18 = fla(cx.fp as u64 + 7680, 1);
				v19 = fla(cx.fp as u64 + 10496, 80);
				v20 = (l64(v17)[first(&v1)] as u64);
				v22 = eq64(v17, splat64(v20 as u64));
				v23 = bic_r(v1, v22);
				v24 = (l64(v18)[first(&v1)] as u64);
				v26 = eq64(v18, splat64(v24 as u64));
				v27 = bic_r(v1, v26);
				v28 = orr_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					i7008615afab438f1(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), a1, v17, v18);
					v34 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				} else {
					i26b42a92c5931f53(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, v20, v24);
					v38 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7936), iota(0), 80), at((cx.fp as u64 + 10496), iota(0), 80), &v1, 80);
				v42 = cne_r(ld_u8(((cx.fp as u64 + 7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = bic_r(v1, v43);
				v46 = any(&v44);
				if v46 {
					v48 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(8 * r))));
					v49 = ib026b8524cb3ea9a(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v44, a0, v11, v48, a2);
					v52 = v49;
					break 'b9;
				} else {
					v52 = splat64(v7 as u64);
					break 'b9;
				}
			}
			v53 = any(&v45);
			if v53 {
				v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(8 * r))));
				v56 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v45, v16, v55, splat(a2 as u32));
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

/// `sk_rank_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b18bd191b75a4ab(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v6: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<1>;
	v6 = k;
	v17 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = v17;
	v22 = lo::<1, 2>(shr64(v20, (56u64 as u32) % 64));
	v24 = orr_r(shl64(v20, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v26, v27, v28) = (v6, v24, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v26);
			if v29 {
				v49 = eq64(and_r(v27, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v50 = and_r(v26, v49);
				v51 = any(&v50);
				if v51 {
					v55 = bsl_w(v50, shl64(v27, (1u64 as u32) % 64), v27);
					v57 = bsl_r(v50, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28) = (v50, v55, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = add_r(v28, splat(1u32 as u32));
		v32 = mul_r(v22, splat(32u32 as u32));
		v34 = clt_r(v31, splat(32u32 as u32));
		v35 = bic_r(v6, v34);
		v38 = sub_r(add_r(v32, bsl_r(v35, splat(32u32 as u32), v31)), splat(1u32 as u32));
		v41 = add64(splat64(v18 as u64), mul64(cat_w(v38, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v42 = (a2 as u32);
		v43 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v38), 4);
		{ let i = words1(v38); stj_u32(v6, add_r(v43, splat(v42 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b5a7303b8424f37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

