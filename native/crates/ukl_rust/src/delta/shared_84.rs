//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_pscan`'s chunk of every lane.
pub(super) unsafe fn ie7bf9a6f1c5d5d69(cx: Cx) {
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
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: u32;
	let mut v92: R<2>;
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
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: u64;
	let mut v130: u32;
	let mut v131: bool;
	let mut v145: R<2>;
	let mut v142: u32;
	let mut v143: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v146: bool;
	let mut v154: R<2>;
	let mut v150: u32;
	let mut v152: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v162: u32;
	let mut v156: i32;
	let mut v158: R<2>;
	let mut v186: R<4>;
	let mut v190: R<4>;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<4>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v203: u64;
	let mut v205: u32;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v218: R<4>;
	let mut v222: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v235: u32;
	let mut v236: u32;
	let mut v256: u32;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v264: R<4>;
	let mut v269: R<2>;
	let mut v270: u32;
	let mut v267: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v462: R<4>;
	let mut v463: u64;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v472: R<4>;
	let mut v473: u64;
	let mut v477: u64;
	let mut v479: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: u32;
	let mut v483: R<4>;
	let mut v485: R<4>;
	let mut v487: R<4>;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: u32;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: u32;
	let mut v294: R<4>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v496: u32;
	let mut v497: u64;
	let mut v516: u64;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v301: bool;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v503: R<4>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: u32;
	let mut v520: R<4>;
	let mut v521: u32;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v534: R<4>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v540: R<4>;
	let mut v541: u32;
	let mut v635: R<4>;
	let mut v636: u64;
	let mut v637: R<4>;
	let mut v638: R<2>;
	let mut v639: u32;
	let mut v643: u64;
	let mut v644: u64;
	let mut v646: R<4>;
	let mut v647: u64;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v429: R<4>;
	let mut v430: R<2>;
	let mut v431: u32;
	let mut v432: u32;
	let mut v433: u32;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v448: R<4>;
	let mut v449: R<4>;
	let mut v450: R<2>;
	let mut v453: R<4>;
	let mut v454: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: u32;
	let mut v549: R<2>;
	let mut v552: R<4>;
	let mut v555: R<2>;
	let mut v558: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v404: u32;
	let mut v379: R<4>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v388: R<4>;
	let mut v392: u32;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v395: u32;
	let mut v396: u32;
	let mut v567: u32;
	let mut v568: R<4>;
	let mut v569: u64;
	let mut v593: R<4>;
	let mut v594: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v402: u32;
	let mut v570: u32;
	let mut v575: u32;
	let mut v577: u64;
	let mut v581: u32;
	let mut v583: u64;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v588: R<4>;
	let mut v589: u64;
	let mut v590: u32;
	let mut v596: R<4>;
	let mut v600: R<4>;
	let mut v602: R<4>;
	let mut v604: R<4>;
	let mut v607: bool;
	let mut v415: u32;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v617: R<4>;
	let mut v618: u64;
	let mut v619: R<4>;
	let mut v624: R<4>;
	let mut v625: R<4>;
	let mut v626: u64;
	let mut v629: u64;
	let mut v630: u32;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v14, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40);
	v97 = (cx.fp as u64 + 71680);
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v19, v17, v91);
	if ((v100 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v19, v17, v100);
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
						v156 = (words2(and_r(v154, splat(1)))[first(&v122)] as i32);
						v158 = bsl_r(v122, splat(if ((v156 != 0)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
						v145 = v158;
						break 'b17;
					}
				}
				'b27: {
					v146 = (words2(v145)[first(&v122)] != 0);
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
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v108, v111, false);
				v169 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v13, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v13, 216);
				v172 = fla(cx.fp as u64 + 43008, 64);
				v173 = v108.wrapping_add(4u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v174);
				v176 = fla(cx.fp as u64 + 29396, 216);
				v177 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v178 = (((cx.fp as u64 + 29396).wrapping_add(first(&v13) as u64 * 216)) as *const u32).read_unaligned();
				v179 = fla(cx.fp as u64 + 45056, 64);
				v181 = splat(if ((v175 == v175)) { u32::MAX } else { 0 });
				v182 = bic_r(v13, v181);
				v183 = any(&v182);
				if v183 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, splat64(v175 as u64), splat(v178 as u32));
					v186 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v13, 64);
					break 'b28;
				} else {
					i985309f64880d564(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v175, v178);
					v190 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v13, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v13, 64);
				v194 = (((v173 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v194);
				v196 = fla(cx.fp as u64 + 47360, 104);
				v198 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v94, v198);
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
					ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, splat64(v199 as u64), v166, splat(v205 as u32));
					v218 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v13, 104);
					break 'b31;
				} else {
					ib3cf90b7ab0e3e3d(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v13, v199, v210, v205);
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
							v248 = lda_u32(add64(v241, cat_w(add_r(v243, v244), R([vdupq_n_u32(0); 2]))), v239);
							v249 = bsl_r(v240, splat(0u32 as u32), v248);
							v250 = fla(cx.fp as u64 + 59392, 8);
							v251 = and_r(v92, splat(7));
							v252 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-3))));
							v253 = v93.checked_div(8u32).unwrap_or(0);
							if ((v253 <= 1u32)) {
								v264 = fla(cx.fp as u64 + 62464, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(4 * r), v.0[r]); } }
								(v269, v270) = (v249, 1u32);
								'l40: loop {
									v271 = { let v = words2(v269); let l = words2(splat(v270 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
										v285 = { let v = words2(v280); let l = words2(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v285; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(4 * r), v.0[r]); } }
										v287 = fla(cx.fp as u64 + 62208, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v280, v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v290 = fla(cx.fp as u64 + 62212, 8);
										v291 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(4 * r))));
										v292 = (((cx.fp as u64 + 62464).wrapping_add(first(&v13) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v292 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v294 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v13, 8);
										break 'b49;
									}
								}
							} else {
								v267 = fla(cx.fp as u64 + 62464, 4);
								(v303, v304) = (v249, 1u32);
								'l41: loop {
									v305 = { let v = words2(v303); let l = words2(splat(v304 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
											{ let v: R<2> = v314; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(4 * r), v.0[r]); } }
											v321 = ceq_r(v251, splat(7u32 as u32));
											v322 = any(&v321);
											if v322 {
												v326 = add64(splat64(v46 as u64), mul64(cat_w(v252, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v327 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(4 * r))));
												{ let i = words2(v252); stj_u32(v321, v327, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
													v351 = { let v = words2(v349); let l = words2(splat(v350 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
														v367 = { let v = words2(v365); let l = words2(and_r(v252, splat(7u32 as u32))); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v368 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v367, v368), v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v372 = fla(cx.fp as u64 + 62212, 8);
														v373 = { let v = words2(v359); let l = words2(splat(7u32 as u32)); let b = bits(&v13); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v373, |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v384 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v383, v384), v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v388 = fla(cx.fp as u64 + 62212, 8);
												v392 = (((v46.wrapping_add((((v253 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v392 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
										sta_u32(add64(v436, cat_w(add_r(v438, mul_r(splat(4u32 as u32), add_r(splat(v236 as u32), v439))), R([vdupq_n_u32(0); 2]))), v425, v237);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v448 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
								v449 = fla(cx.fp as u64 + 54808, 64);
								v450 = ld_u32(((cx.fp as u64 + 54808)) as *const u8, iota(0), 64);
								v453 = add64(v448, cat_w(add_r(v450, v244), R([vdupq_n_u32(0); 2])));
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
					v479 = i85ac9ae37a96edcf(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v259, v195, v119, 1u32, ((v477 as u32)), v256);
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
						v509 = lda_u64(add64(v502, cat_w(add_r(v504, v505), R([vdupq_n_u32(0); 2]))), v500);
						v510 = bsl_w(v501, splat64(0u64 as u64), v509);
						v511 = fla(cx.fp as u64 + 62208, 16);
						v512 = and_r(v92, splat(7));
						v513 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-3))));
						v514 = v93.checked_div(8u32).unwrap_or(0);
						(v520, v521) = (v510, 1u32);
						'l57: loop {
							v522 = lo::<2, 4>(v520);
							v523 = { let v = words2(v522); let l = words2(splat(v521 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v524 = iota(cx.lid0 % 32);
							v526 = cge_r(v524, splat(v521 as u32));
							v527 = bic_r(v13, v526);
							v528 = bsl_r(v527, v522, v523);
							v530 = lo::<2, 4>(shr64(v520, (32u64 as u32) % 64));
							v531 = { let v = words2(v530); let l = words2(splat(v521 as u32)); let b = bits(&v13); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v534 = shl64(cat_w(bsl_r(v527, v530, v531), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
							v536 = orr_r(v534, cat_w(v528, R([vdupq_n_u32(0); 2])));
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
										v552 = add64(splat64(v47 as u64), mul64(cat_w(v549, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										{ let i = words2(v549); stj_u32(v546, (lo::<2, 4>(v540)), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v555 = add_r(v549, splat(1u32 as u32));
										v558 = add64(splat64(v47 as u64), mul64(cat_w(v555, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										{ let i = words2(v555); stj_u32(v546, (lo::<2, 4>(shr64(v540, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
									{ let i = words2(iota(0)); stjf_u64(sub64(add64(v593, v540), v510), |j| (((cx.fp as u64 + 66560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v600 = fla(cx.fp as u64 + 66568, 16);
									{ let i = words2(iota(0)); stjf_u64(splat64(v594 as u64), |j| (((cx.fp as u64 + 66568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v602 = fla(cx.fp as u64 + 67072, 16);
									cpy(at((cx.fp as u64 + 67072), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v13, 16);
									v604 = fla(cx.fp as u64 + 62720, 16);
									cpy(at((cx.fp as u64 + 62720), iota(0), 16), at((cx.fp as u64 + 67072), iota(0), 16), &v13, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 62720), iota(0), 16), &v13, 16);
									v607 = any(&v500);
									if v607 {
										v613 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
										v614 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
										v617 = add64(v613, cat_w(add_r(v614, v505), R([vdupq_n_u32(0); 2])));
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

/// `kill_rank`, called.
pub(super) unsafe fn ie7ee63366d5feb14(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = and_r(a2, splat(((!63u32)) as u32));
			v16 = add_r(v15, splat(64u32 as u32));
			v18 = clt_r(v16, a1);
			v19 = bic_r(v1, v18);
			v20 = bsl_r(v19, a1, v16);
			(v26, v27, v28) = (v1, v15, v15);
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v32 = clt_r(v27, v20);
					v33 = and_r(v26, v32);
					v34 = any(&v33);
					if v34 {
						'b11: {
							v37 = cne_r(v27, a2);
							v38 = v37;
							v39 = and_r(v33, v38);
							v40 = any(&v39);
							if v40 {
								v43 = ic370314e0f440792(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v39, a0, v27, a2);
								v44 = bsl_r(v39, v43, v37);
								v47 = v44;
								break 'b11;
							} else {
								v47 = v37;
								break 'b11;
							}
						}
						v48 = v47;
						v49 = bic_r(v33, v48);
						v52 = bsl_r(v33, add_r(v28, bsl_r(v49, splat(0u32 as u32), splat(1u32 as u32))), v28);
						if v34 {
							v55 = bsl_r(v33, add_r(v27, splat(1u32 as u32)), v27);
							(v26, v27, v28) = (v33, v55, v52);
							continue 'l3;
						} else {
							v24 = v52;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = i1641c8cd552228ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn ie813978ce3be84b1(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v46: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<2, 4>(v17);
			v20 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 2]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `po_colset`, called.
pub(super) unsafe fn ie81703f72edf1df0(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v54: R<4>;
	let mut v57: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a2)[first(&v1)] as u64);
		v11 = eq64(a2, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			sta_u32(a2, v1, splat(0u32 as u32));
			(v21, v22, v23) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = clt_r(v22, a0);
					v29 = and_r(v26, clt_r(v22, splat(16u32 as u32)));
					v30 = and_r(v21, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v38 = and_r(v30, v37);
							v39 = any(&v38);
							if v39 {
								v42 = cat_w(v22, R([vdupq_n_u32(0); 2]));
								v43 = lda_u32(a2, v38);
								v48 = bsl_w(v38, orr_r(v23, shlv64(v42, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 2]))), splat(63)))), v23);
								v49 = lda_u32(a2, v38);
								sta_u32(a2, v38, add_r(v49, splat(1u32 as u32)));
								v54 = v48;
								break 'b11;
							} else {
								v54 = v23;
								break 'b11;
							}
						}
						if v31 {
							v57 = bsl_r(v30, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v30, v57, v54);
							continue 'l3;
						} else {
							v19 = v54;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i360d1ed8f94bee9d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, v9);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `wv_step`, called.
pub(super) unsafe fn ie85d0b910bd45236(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i068f508edfe86a40(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `phase_bloom_open`, called.
pub(super) unsafe fn ie86a747d86d95fd8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v42: u32;
	let mut v39: u32;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v77: R<2>;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v21 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v0, v18);
	(v23, v24, v25) = (v0, splat(0u32 as u32), v7);
	'l1: loop {
		v26 = any(&v23);
		if v26 {
			v29 = clt_r(v24, splat(v21 as u32));
			v30 = and_r(v23, v29);
			v31 = any(&v30);
			if v31 {
				'b10: {
					v36 = v20.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v31 {
						if ((1u32 < v36)) {
							v39 = 1u32;
							'l11: loop {
								v40 = v39.wrapping_mul(2u32);
								if v31 {
									if ((v40 < v36)) {
										v39 = v40;
										continue 'l11;
									} else {
										v42 = v40;
										break 'b10;
									}
								} else {
									v42 = v40;
									break 'b10;
								}
							}
						} else {
							v42 = 1u32;
							break 'b10;
						}
					} else {
						v42 = 1u32;
						break 'b10;
					}
				}
				'b16: {
					v43 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v30, a3, 1u32, 64u32, 64u32);
					v45 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v30, a3, 1u32, 8u32.wrapping_mul(v42), 64u32);
					v46 = ceq_r(v43, splat(4294967295u32 as u32));
					v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
					v50 = and_r(v30, v49);
					v51 = orr_r(v25, v50);
					v52 = bic_r(v30, v51);
					v53 = any(&v52);
					if v53 {
						i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v52, a1, v43, v45, v42, 8u32);
						v66 = i909392f6eb458546(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v52, v18, v24);
						v68 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v66));
						v70 = add64(splat64(a1 as u64), cat_w(v68, R([vdupq_n_u32(0); 2])));
						{ let i = words2(v68); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b16;
					} else {
						break 'b16;
					}
				}
				if v53 {
					v77 = bsl_r(v52, add_r(v24, splat(1u32 as u32)), v24);
					(v23, v24, v25) = (v52, v77, v51);
					continue 'l1;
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

/// `merge_enckeys_items_n`, called.
pub(super) unsafe fn ie8a119887bc05d0b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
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
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25676, 104);
	v75 = ld_u32(((cx.fp as u64 + 25676)) as *const u8, iota(0), 104);
	v76 = mul_r(splat(2u32 as u32), v75);
	v77 = fla(cx.fp as u64 + 25692, 104);
	v78 = ld_u32(((cx.fp as u64 + 25692)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(v76, v78), splat(0u32 as u32));
}

/// `phase_enc`, called.
pub(super) unsafe fn ie8e0eaec8b06f1b6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v19: i64;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: R<4>;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: i64;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v182: bool;
	let mut v175: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v184: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v209: bool;
	let mut v352: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v293: u64;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: u64;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v379: R<4>;
	let mut v381: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v395: R<4>;
	let mut v397: R<4>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v403: R<4>;
	let mut v405: R<4>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v411: R<4>;
	let mut v413: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v419: R<4>;
	let mut v421: R<4>;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v306: R<4>;
	let mut v310: u64;
	let mut v347: R<2>;
	let mut v441: R<2>;
	let mut v314: R<4>;
	let mut v315: u64;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<4>;
	let mut v327: u64;
	let mut v331: R<4>;
	let mut v333: R<4>;
	let mut v335: R<4>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v343: R<2>;
	v6 = k;
	v19 = 0i64;
	v31 = (l64(a0)[first(&v6)] as u64);
	v33 = eq64(a0, splat64(v31 as u64));
	v34 = bic_r(v6, v33);
	v35 = any(&v34);
	if v35 {
		v37 = add64(a0, splat64(336u64 as u64));
		v38 = lda_u32(v37, v6);
		v39 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v38); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v40 = lda_u32(v37, v6);
		v41 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v40); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v42 = add64(a0, splat64(248u64 as u64));
		v44 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
		v45 = i119f29d0e2905030(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v42, v44, v39);
		v47 = ceq_r(v45, splat(0u32 as u32));
		v48 = and_r(v6, v47);
		v49 = bic_r(v6, v48);
		v50 = any(&v49);
		if v50 {
			'b7: {
				v54 = fla(cx.fp as u64 + 12544, 32);
				v56 = lda_u32(add64(a0, splat64(320u64 as u64)), v49);
				v58 = ceq_r(v56, splat(2u32 as u32));
				v59 = bic_r(v49, v58);
				v60 = mul_r(v41, splat(128u32 as u32));
				v62 = bsl_r(v59, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v60.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
				v63 = fla(cx.fp as u64 + 13568, 32);
				v64 = (l64(v42)[first(&v49)] as u64);
				v66 = eq64(v42, splat64(v64 as u64));
				v67 = bic_r(v49, v66);
				v68 = any(&v67);
				if v68 {
					idfd494c3d0492fde(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, v42, v39, splat(0u32 as u32), v62);
					v72 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v49, 32);
					break 'b7;
				} else {
					if044ffe7b7597a8a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, v64, v39, 0u32, v62);
					v76 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v49, 32);
					break 'b7;
				}
			}
			'b10: {
				cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v49, 32);
				v80 = fla(cx.fp as u64 + 12560, 32);
				v81 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 32);
				v82 = sub_r(v60, v81);
				v83 = fla(cx.fp as u64 + 12564, 32);
				v84 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v85 = add_r(v82, splat(128u32 as u32));
				v87 = clt_r(v84, v85);
				v88 = bic_r(v49, v87);
				v89 = bsl_r(v88, v85, v84);
				v90 = ceq_r(v45, splat(6u32 as u32));
				v91 = i141018ff2d504c9a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, splat(0u32 as u32));
				v92 = i389bd0ef3aa33cfa(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, splat(0u32 as u32), v90);
				v93 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v95 = i141018ff2d504c9a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, sub_r(v93, splat(1u32 as u32)));
				v96 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v98 = i389bd0ef3aa33cfa(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, sub_r(v96, splat(1u32 as u32)), v90);
				v99 = cgt_r(v82, splat(0u32 as u32));
				v100 = v99;
				v101 = and_r(v49, v100);
				v102 = bic_r(v49, v100);
				v103 = any(&v101);
				if v103 {
					v106 = i141018ff2d504c9a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v101, a0, v54, sub_r(v82, splat(1u32 as u32)));
					v109 = v106;
					break 'b10;
				} else {
					v109 = splat64(v19 as u64);
					break 'b10;
				}
			}
			'b13: {
				v110 = bsl_w(v102, splat64((0i64 as i64) as u64), v109);
				if v103 {
					v113 = i389bd0ef3aa33cfa(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v101, a0, v54, sub_r(v82, splat(1u32 as u32)), v90);
					v116 = v113;
					break 'b13;
				} else {
					v116 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v117 = bsl_w(v102, splat64((0i64 as i64) as u64), v116);
			(v119, v120) = (v49, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v121 = any(&v119);
					if v121 {
						v124 = clt_r(v120, v45);
						v125 = and_r(v119, v124);
						v126 = any(&v125);
						if v126 {
							v129 = fla(cx.fp as u64 + 15360, 48);
							v130 = cat_w(v120, R([vdupq_n_u32(0); 2]));
							v131 = mul64(v130, splat64(8u64 as u64));
							v132 = add64(v129, v131);
							v133 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v120, v91, v92);
							sta_u64(v132, v125, v133);
							v135 = fla(cx.fp as u64 + 16896, 48);
							v136 = add64(v135, v131);
							v137 = lda_u64(v132, v125);
							v138 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v120, v95, v98);
							v139 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
							v140 = i6dae0164186af02d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v137, v138, v139);
							sta_u64(v136, v125, v140);
							v142 = fla(cx.fp as u64 + 18432, 48);
							sta_u64(add64(v142, v131), v125, splat64((9223372036854775807i64 as i64) as u64));
							v145 = fla(cx.fp as u64 + 19968, 48);
							v146 = add64(v145, v131);
							v147 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
							sta_u64(v146, v125, splat64(v147 as u64));
							v149 = fla(cx.fp as u64 + 21504, 48);
							v150 = add64(v149, v131);
							v151 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v120, v110, v117);
							sta_u64(v150, v125, v151);
							v153 = fla(cx.fp as u64 + 23040, 48);
							v154 = add64(v153, v131);
							sta_u64(v154, v125, splat64(((!0u64)) as u64));
							v157 = fla(cx.fp as u64 + 26112, 48);
							sta_u64(add64(v157, v131), v125, splat64((9223372036854775807i64 as i64) as u64));
							v160 = fla(cx.fp as u64 + 24576, 48);
							sta_u64(add64(v160, v131), v125, splat64(0u64 as u64));
							v163 = fla(cx.fp as u64 + 27648, 48);
							sta_u64(add64(v163, v131), v125, splat64(v147 as u64));
							v166 = fla(cx.fp as u64 + 29184, 24);
							sta_u32(add64(v166, mul64(v130, splat64(4u64 as u64))), v125, splat(0u32 as u32));
							v170 = bic_r(v125, v48);
							v171 = any(&v170);
							if v171 {
								v175 = bsl_r(v170, add_r(v120, splat(1u32 as u32)), v120);
								(v119, v120) = (v170, v175);
								continue 'l14;
							} else {
								(v178, v179, v180, v181) = (v49, v82, splat(if false { u32::MAX } else { 0 }), v99);
								break 'b19;
							}
						} else {
							(v178, v179, v180, v181) = (v49, v82, splat(if false { u32::MAX } else { 0 }), v99);
							break 'b19;
						}
					} else {
						(v178, v179, v180, v181) = (v49, v82, splat(if false { u32::MAX } else { 0 }), v99);
						break 'b19;
					}
				}
				'l19: loop {
					'b26: {
						v182 = any(&v178);
						if v182 {
							v187 = clt_r(v179, v89);
							v188 = and_r(v178, v187);
							v189 = any(&v188);
							if v189 {
								v192 = i141018ff2d504c9a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v188, a0, v54, v179);
								v193 = i389bd0ef3aa33cfa(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v188, a0, v54, v179, v90);
								v194 = v192;
								v197 = sub64(v194, v193);
								v198 = eor_r(v192, v193);
								v204 = bsl_r(v188, orr_r(v180, and_r(v90, lt64s(and_r(v198, eor_r(v192, v197)), splat64((0i64 as i64) as u64)))), v180);
								(v207, v208) = (v188, splat(0u32 as u32));
								'l27: loop {
									'b35: {
										v209 = any(&v207);
										if v209 {
											v216 = clt_r(v208, v45);
											v217 = and_r(v207, v216);
											v218 = any(&v217);
											if v218 {
												'b44: {
													v221 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v208, v192, v193);
													v222 = fla(cx.fp as u64 + 18432, 48);
													v223 = cat_w(v208, R([vdupq_n_u32(0); 2]));
													v224 = mul64(v223, splat64(8u64 as u64));
													v225 = add64(v222, v224);
													v226 = lda_u64(v225, v217);
													v228 = lt64s(v221, v226);
													v229 = bic_r(v217, v228);
													v230 = lda_u64(v225, v229);
													sta_u64(v225, v217, bsl_w(v229, v230, v221));
													v233 = fla(cx.fp as u64 + 19968, 48);
													v234 = add64(v233, v224);
													v235 = lda_u64(v234, v217);
													v237 = lt64s(v235, v221);
													v238 = bic_r(v217, v237);
													v239 = lda_u64(v234, v238);
													sta_u64(v234, v217, bsl_w(v238, v239, v221));
													v242 = fla(cx.fp as u64 + 29184, 24);
													v244 = add64(v242, mul64(v223, splat64(4u64 as u64)));
													v245 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
													v246 = v245;
													v247 = bic_r(v217, v246);
													v248 = fla(cx.fp as u64 + 21504, 48);
													v249 = add64(v248, v224);
													v250 = lda_u64(v249, v247);
													v253 = orr_r(v245, ne64(v221, v250));
													v254 = bic_r(v217, v253);
													v255 = bsl_r(v254, splat(0u32 as u32), splat(1u32 as u32));
													v256 = lda_u32(v244, v217);
													sta_u32(v244, v217, add_r(v256, v255));
													sta_u64(v249, v217, v221);
													v260 = fla(cx.fp as u64 + 33536, 16);
													v261 = fla(cx.fp as u64 + 15360, 48);
													v263 = lda_u64(add64(v261, v224), v217);
													v264 = fla(cx.fp as u64 + 16896, 48);
													v266 = lda_u64(add64(v264, v224), v217);
													v267 = fla(cx.fp as u64 + 34048, 16);
													i2a5a7b8a80d15475(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v221, v263, v179, v266);
													v269 = fla(cx.fp as u64 + 41984, 16);
													cpy(at((cx.fp as u64 + 34048), iota(0), 16), at((cx.fp as u64 + 41984), iota(0), 16), &v217, 16);
													cpy(at((cx.fp as u64 + 33536), iota(0), 16), at((cx.fp as u64 + 34048), iota(0), 16), &v217, 16);
													v272 = fla(cx.fp as u64 + 34560, 16);
													v273 = fla(cx.fp as u64 + 23040, 48);
													v274 = add64(v273, v224);
													v275 = lda_u64(v274, v217);
													{ let i = words2(iota(0)); stj_u64(v217, v275, |j| (((cx.fp as u64 + 34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v277 = fla(cx.fp as u64 + 34568, 16);
													v278 = fla(cx.fp as u64 + 26112, 48);
													v279 = add64(v278, v224);
													v280 = lda_u64(v279, v217);
													{ let i = words2(iota(0)); stj_u64(v217, v280, |j| (((cx.fp as u64 + 34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v282 = fla(cx.fp as u64 + 35072, 16);
													v283 = fla(cx.fp as u64 + 24576, 48);
													v284 = add64(v283, v224);
													v285 = lda_u64(v284, v217);
													{ let i = words2(iota(0)); stj_u64(v217, v285, |j| (((cx.fp as u64 + 35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v287 = fla(cx.fp as u64 + 35080, 16);
													v288 = fla(cx.fp as u64 + 27648, 48);
													v289 = add64(v288, v224);
													v290 = lda_u64(v289, v217);
													{ let i = words2(iota(0)); stj_u64(v217, v290, |j| (((cx.fp as u64 + 35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v292 = fla(cx.fp as u64 + 35584, 16);
													v293 = (l64(v272)[first(&v217)] as u64);
													v295 = eq64(v272, splat64(v293 as u64));
													v296 = bic_r(v217, v295);
													v297 = (l64(v260)[first(&v217)] as u64);
													v299 = eq64(v260, splat64(v297 as u64));
													v300 = bic_r(v217, v299);
													v301 = orr_r(v296, v300);
													v302 = any(&v301);
													if v302 {
														i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v272, v260);
														v306 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v217, 16);
														break 'b44;
													} else {
														i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v293, v297);
														v310 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), [(v310 as u64); 8], &v217, 16);
														break 'b44;
													}
												}
												'b47: {
													cpy(at((cx.fp as u64 + 34560), iota(0), 16), at((cx.fp as u64 + 35584), iota(0), 16), &v217, 16);
													v314 = fla(cx.fp as u64 + 36096, 16);
													v315 = (l64(v282)[first(&v217)] as u64);
													v317 = eq64(v282, splat64(v315 as u64));
													v318 = bic_r(v217, v317);
													v319 = orr_r(v318, v300);
													v320 = any(&v319);
													if v320 {
														i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v282, v260);
														v323 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v217, 16);
														break 'b47;
													} else {
														if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v315, v297);
														v327 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), [(v327 as u64); 8], &v217, 16);
														break 'b47;
													}
												}
												cpy(at((cx.fp as u64 + 35072), iota(0), 16), at((cx.fp as u64 + 36096), iota(0), 16), &v217, 16);
												v331 = ld_u64(((cx.fp as u64 + 34560)) as *const u8, iota(0), 16);
												sta_u64(v274, v217, v331);
												v333 = ld_u64(((cx.fp as u64 + 34568)) as *const u8, iota(0), 16);
												sta_u64(v279, v217, v333);
												v335 = ld_u64(((cx.fp as u64 + 35072)) as *const u8, iota(0), 16);
												sta_u64(v284, v217, v335);
												v337 = ld_u64(((cx.fp as u64 + 35080)) as *const u8, iota(0), 16);
												sta_u64(v289, v217, v337);
												v339 = bic_r(v217, v48);
												v340 = any(&v339);
												if v340 {
													v343 = bsl_r(v339, add_r(v208, splat(1u32 as u32)), v208);
													(v207, v208) = (v339, v343);
													continue 'l27;
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									v211 = bic_r(v188, v48);
									v212 = bsl_r(v211, splat(if true { u32::MAX } else { 0 }), v181);
									v213 = any(&v211);
									if v213 {
										v347 = bsl_r(v211, add_r(v179, splat(1u32 as u32)), v179);
										(v178, v179, v180, v181) = (v211, v347, v204, v212);
										continue 'l19;
									} else {
										v184 = v204;
										break 'b26;
									}
								}
							} else {
								v184 = v180;
								break 'b26;
							}
						} else {
							v184 = v180;
							break 'b26;
						}
					}
					(v350, v351) = (v49, splat(0u32 as u32));
					'l28: loop {
						v352 = any(&v350);
						if v352 {
							v355 = clt_r(v351, v45);
							v356 = and_r(v350, v355);
							v357 = any(&v356);
							if v357 {
								v360 = fla(cx.fp as u64 + 37376, 104);
								cpy(at((cx.fp as u64 + 37376), iota(0), 104), l64(v42), &v356, 104);
								v362 = fla(cx.fp as u64 + 37412, 104);
								v363 = ld_u32(((cx.fp as u64 + 37412)) as *const u8, iota(0), 104);
								v364 = fla(cx.fp as u64 + 37464, 104);
								v365 = ld_u32(((cx.fp as u64 + 37464)) as *const u8, iota(0), 104);
								v371 = add_r(v363, mul_r(add_r(mul_r(add_r(mul_r(v39, v365), v41), splat(6u32 as u32)), v351), splat(64u32 as u32)));
								v372 = lda_u64(v42, v356);
								v374 = add64(v372, cat_w(v371, R([vdupq_n_u32(0); 2])));
								v375 = fla(cx.fp as u64 + 18432, 48);
								v376 = cat_w(v351, R([vdupq_n_u32(0); 2]));
								v377 = mul64(v376, splat64(8u64 as u64));
								v379 = lda_u64(add64(v375, v377), v356);
								sta_u64(v374, v356, v379);
								v381 = lda_u64(v42, v356);
								v384 = add64(v381, cat_w(add_r(v371, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v385 = fla(cx.fp as u64 + 19968, 48);
								v387 = lda_u64(add64(v385, v377), v356);
								sta_u64(v384, v356, v387);
								v389 = lda_u64(v42, v356);
								v392 = add64(v389, cat_w(add_r(v371, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v393 = fla(cx.fp as u64 + 23040, 48);
								v395 = lda_u64(add64(v393, v377), v356);
								sta_u64(v392, v356, v395);
								v397 = lda_u64(v42, v356);
								v400 = add64(v397, cat_w(add_r(v371, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v401 = fla(cx.fp as u64 + 26112, 48);
								v403 = lda_u64(add64(v401, v377), v356);
								sta_u64(v400, v356, v403);
								v405 = lda_u64(v42, v356);
								v408 = add64(v405, cat_w(add_r(v371, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
								v409 = fla(cx.fp as u64 + 24576, 48);
								v411 = lda_u64(add64(v409, v377), v356);
								sta_u64(v408, v356, v411);
								v413 = lda_u64(v42, v356);
								v416 = add64(v413, cat_w(add_r(v371, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
								v417 = fla(cx.fp as u64 + 27648, 48);
								v419 = lda_u64(add64(v417, v377), v356);
								sta_u64(v416, v356, v419);
								v421 = lda_u64(v42, v356);
								v424 = add64(v421, cat_w(add_r(v371, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
								v425 = fla(cx.fp as u64 + 29184, 24);
								v428 = lda_u32(add64(v425, mul64(v376, splat64(4u64 as u64))), v356);
								v431 = and_r(ceq_r(v351, splat(0u32 as u32)), v184);
								v432 = bic_r(v356, v431);
								sta_u32(v424, v356, orr_r(v428, bsl_r(v432, splat(0u32 as u32), splat(65536u32 as u32))));
								v436 = bic_r(v356, v48);
								v437 = any(&v436);
								if v437 {
									v441 = bsl_r(v436, add_r(v351, splat(1u32 as u32)), v351);
									(v350, v351) = (v436, v441);
									continue 'l28;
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
			}
		} else {
			return ;
		}
	} else {
		i406c782e4b7b2ed5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v31, a1);
		return ;
	}
}

/// `text_utf8`, called.
pub(super) unsafe fn ie8ec2fb628c396a6(cx: Cx, k: R<2>, a0: R<2>, a1: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `wave_retract_header_items_inner`, called.
pub(super) unsafe fn ie940aef88c22d87c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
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
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_batch_out_inner`, called.
pub(super) unsafe fn ie97398dbaf76e747(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v7: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<2>;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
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
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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
		return ;
	}
}

/// `merge_segments`'s chunk of every lane.
pub(super) unsafe fn ie9a8dd7f6a84fc85(cx: Cx) {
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
	i3371bd1317d785bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `member_kills_n`, called.
pub(super) unsafe fn ie9cddeb60a0e0146(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = icc6477d0af03c93d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `state_owner`, called.
pub(super) unsafe fn iea5deb9681374e7e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v14: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, a1, splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla(cx.fp as u64 + 6400, 80);
					v24 = fla(cx.fp as u64 + 8960, 80);
					i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v19, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v19, 80);
					v29 = fla(cx.fp as u64 + 6444, 80);
					v30 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v32 = cge_r(splat(a2 as u32), v30);
					v33 = and_r(v19, v32);
					v34 = fla(cx.fp as u64 + 6448, 80);
					v35 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v37 = clt_r(splat(a2 as u32), v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla(cx.fp as u64 + 6452, 80);
					v44 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `enc_cost`, called.
pub(super) unsafe fn iea6277fa7dac87cf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: bool) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	'b5: {
		v3 = k;
		v10 = (l64(a0)[first(&v3)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a1)[first(&v3)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = lda_u32(a0, v3);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = bic_r(v3, v23);
				v26 = lda_u64(add64(a0, splat64(48u64 as u64)), v24);
				v28 = lda_u64(add64(a0, splat64(56u64 as u64)), v24);
				v32 = add64(bsl_w(v24, mul64(splat64(8u64 as u64), add64(v26, v28)), splat64(0u64 as u64)), splat64(128u64 as u64));
				if a2 {
					v38 = lda_u32(a1, v3);
					v40 = ceq_r(v38, splat(0u32 as u32));
					v41 = bic_r(v3, v40);
					v43 = lda_u64(add64(a1, splat64(48u64 as u64)), v41);
					v45 = lda_u64(add64(a1, splat64(56u64 as u64)), v41);
					v49 = add64(bsl_w(v41, mul64(splat64(8u64 as u64), add64(v43, v45)), splat64(0u64 as u64)), splat64(128u64 as u64));
					v52 = v49;
					break 'b6;
				} else {
					v52 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v53 = add64(v32, v52);
			v36 = v53;
			break 'b5;
		} else {
			v34 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v10, v14, a2);
			v36 = splat64(v34 as u64);
			break 'b5;
		}
	}
	return v36;
}

/// `wave_retract_clear_items`'s chunk of every lane.
pub(super) unsafe fn iea6efec156dcb96f(cx: Cx) {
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
	ie1d2eac893c7584c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_next_step`, called.
pub(super) unsafe fn iea90b8ad9f4fdc66(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v27: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla(cx.fp as u64 + 8960, 368);
			v20 = fla(cx.fp as u64 + 20736, 368);
			i01dfe16b667c1dbf(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = fla(cx.fp as u64 + 64512, 368);
			cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v1, 368);
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v1, 368);
			v25 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 2u32);
							v43 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 3u32);
							v44 = (!a3);
							if v44 {
								v47 = lt64s(splat64(a4 as u64), v42);
								v48 = eq64(splat64(a4 as u64), v42);
								v53 = bsl_r(v38, ceq_r(orr_r(v47, and_r(v48, lt64s(splat64(a5 as u64), v43))), R([vdupq_n_u32(0); 2])), splat(if v44 { u32::MAX } else { 0 }));
								v56 = v53;
								break 'b11;
							} else {
								v56 = splat(if v44 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v57 = v56;
							v58 = and_r(v38, v57);
							v59 = bic_r(v38, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v62 = ceq_r(v31, splat(4294967295u32 as u32));
									v63 = v62;
									v64 = bic_r(v59, v63);
									v65 = any(&v64);
									if v65 {
										v72 = lt64s(v42, v32);
										v73 = eq64(v42, v32);
										v77 = bsl_r(v64, orr_r(v72, and_r(v73, lt64s(v43, v33))), v62);
										v80 = v77;
										break 'b17;
									} else {
										v80 = v62;
										break 'b17;
									}
								}
								v81 = v80;
								v82 = and_r(v59, v81);
								v83 = bsl_r(v82, v30, v31);
								v84 = bsl_w(v82, v42, v32);
								v85 = bsl_w(v82, v43, v33);
								(v68, v69, v70) = (v83, v84, v85);
								break 'b16;
							} else {
								(v68, v69, v70) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v87 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v88 = bsl_r(v38, v87, v30);
							(v29, v30, v31, v32, v33) = (v38, v88, v68, v69, v70);
							continue 'l4;
						} else {
							v27 = v68;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `clif_f17_end`, called.
pub(super) unsafe fn ieab78352a0f857bb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i3b406d39b0183dbd(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = i765d8a9b6fb64181(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = i42e69c8f3d08b207(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe fn ieabcf8c41b681d4e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
		v73 = cne_r(v71, splat(0u32 as u32));
		v74 = bic_r(v3, v73);
		v75 = any(&v74);
		if v75 {
			v77 = fla(cx.fp as u64 + 25700, 104);
			v78 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
			v80 = cne_r(v78, splat(0u32 as u32));
			v81 = and_r(v74, v80);
			v82 = bic_r(v74, v80);
			v83 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 104);
			v84 = fla(cx.fp as u64 + 25660, 104);
			v85 = ld_u32(((cx.fp as u64 + 25660)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v83, cat_w(add_r(v85, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v81);
			v91 = bsl_r(v74, bsl_r(v82, splat(0u32 as u32), v89), splat(0u32 as u32));
			v94 = v91;
			break 'b9;
		} else {
			v94 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v94;
}

/// `state_get`, called.
pub(super) unsafe fn ieac200485bc359ba(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = i9e14621fd5ce3c26(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
				v12 = fla(cx.fp as u64 + 6400, 80);
				if v9 {
					i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11);
					v19 = fla(cx.fp as u64 + 18432, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
					break 'b6;
				} else {
					i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v5, v11);
					v23 = fla(cx.fp as u64 + 18432, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
					break 'b6;
				}
			}
			v26 = idaec5f4dc577cf04(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v12, a2, a3);
			v16 = v26;
			break 'b5;
		} else {
			v14 = i5c76404f53f9ad08(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

