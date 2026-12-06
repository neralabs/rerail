//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2eb5a2204dee91f6(cx: Cx, k: R<1>) {
	let mut v2: R<1>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: u32;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = cat_w(v49, R([vdupq_n_u32(0); 1]));
			v59 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v53, v49), 8);
			v61 = add64(splat64(v6 as u64), mul64(v56, splat64(4u64 as u64)));
			v64 = eq64(v59, splat64(((9223372036854775808u64 as i64)) as u64));
			v65 = bic_r(v53, v64);
			v66 = any(&v65);
			if v66 {
				(v74, v75, v76, v77) = (v65, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v78 = any(&v74);
						if v78 {
							'b21: {
								v84 = (v75 < 32u32);
								if v84 {
									v88 = bsl_r(v74, clt_r(v76, v77), splat(if v84 { u32::MAX } else { 0 }));
									v91 = v88;
									break 'b21;
								} else {
									v91 = splat(if v84 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v92 = v91;
							v93 = and_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v97 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
								v101 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v93, v97), 8);
								v103 = lt64s(v101, v59);
								v104 = and_r(v93, v103);
								v105 = bic_r(v93, v103);
								v107 = bsl_r(v104, add_r(v97, splat(1u32 as u32)), v76);
								v108 = bsl_r(v105, v97, v77);
								if v94 {
									v111 = v75.wrapping_add(1u32);
									(v74, v75, v76, v77) = (v93, v111, v107, v108);
									continue 'l14;
								} else {
									v80 = v107;
									break 'b20;
								}
							} else {
								v80 = v76;
								break 'b20;
							}
						} else {
							v80 = v76;
							break 'b20;
						}
					}
					v82 = bsl_r(v65, add_r(splat(v18 as u32), v80), splat(0u32 as u32));
					v71 = v82;
					break 'b15;
				}
			} else {
				v71 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<1> = v71; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v53.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `copyContinuationBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3009d33913da579d(cx: Cx) {
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v82 = clt_r(v58, splat(v23 as u32));
			v83 = any(&v82);
			v84 = bic_r(v0, v82);
			v85 = any(&v84);
			if v85 {
				'b25: {
					if v83 {
						v88 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
						v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
						v91 = add64(splat64(v6 as u64), v90);
						cpy(at(0u64.wrapping_add((v6 as u64)), v88, 2), at(0u64.wrapping_add((v3 as u64)), v88, 2), &v82, 2);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v97 = clt_r(v58, splat(v67 as u32));
				v98 = any(&v97);
				if v98 {
					v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
					v103 = mul64(v102, splat64(12u64 as u64));
					v104 = add64(splat64(v7 as u64), v103);
					cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
					v107 = mul64(v102, splat64(4u64 as u64));
					v108 = add64(splat64(v8 as u64), v107);
					cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
					return;
				} else {
					return;
				}
			} else {
				v128 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
				v130 = mul64(cat_w(v128, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
				v131 = add64(splat64(v6 as u64), v130);
				cpy(at(0u64.wrapping_add((v6 as u64)), v128, 2), at(0u64.wrapping_add((v3 as u64)), v128, 2), &v0, 2);
				v135 = clt_r(v58, splat(v67 as u32));
				v136 = any(&v135);
				if v136 {
					v114 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v115 = cat_w(v114, R([vdupq_n_u32(0); 1]));
					v116 = mul64(v115, splat64(12u64 as u64));
					v117 = add64(splat64(v7 as u64), v116);
					cpy(at(0u64.wrapping_add((v7 as u64)), v114, 12), at(0u64.wrapping_add((v4 as u64)), v114, 12), &v135, 12);
					v120 = mul64(v115, splat64(4u64 as u64));
					v121 = add64(splat64(v8 as u64), v120);
					cpy(at(0u64.wrapping_add((v8 as u64)), v114, 4), at(0u64.wrapping_add((v5 as u64)), v114, 4), &v135, 4);
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `predictForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i365c6f9cd9173aef(cx: Cx) {
	let mut v14: R<1>;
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
	let mut v26: u32;
	let mut v32: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v88: u32;
	let mut v93: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v128: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v490: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v506: bool;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v771: u32;
	let mut v193: R<2>;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v522: u32;
	let mut v523: R<1>;
	let mut v199: u64;
	let mut v201: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v524: bool;
	let mut v774: u32;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v209: R<2>;
	let mut v540: bool;
	let mut v526: R<1>;
	let mut v776: u16;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v780: R<1>;
	let mut v781: R<2>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: u32;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v830: R<1>;
	let mut v833: R<2>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v839: R<2>;
	let mut v840: R<1>;
	let mut v215: u64;
	let mut v217: u32;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: f32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v822: u32;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v733: R<1>;
	let mut v734: R<2>;
	let mut v736: R<1>;
	let mut v741: R<2>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v745: R<2>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v553: R<2>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v562: R<2>;
	let mut v563: u64;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v580: R<2>;
	let mut v582: R<2>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v589: R<1>;
	let mut v594: R<1>;
	let mut v599: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v610: R<1>;
	let mut v613: R<1>;
	let mut v768: R<1>;
	let mut v244: u64;
	let mut v246: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v640: R<1>;
	let mut v645: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v661: R<1>;
	let mut v666: R<1>;
	let mut v671: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v681: R<1>;
	let mut v686: R<2>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v696: R<2>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v706: R<1>;
	let mut v712: R<1>;
	let mut v715: R<1>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v728: u32;
	let mut v272: u64;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<2>;
	let mut v304: u64;
	let mut v306: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v333: u64;
	let mut v335: u32;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v361: u64;
	let mut v363: u32;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v389: u64;
	let mut v391: u32;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as u64);
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v32 = R([vdupq_n_u32(0); 1]);
		v57 = (((v15 as u64)) as *const u32).read_unaligned();
		v59 = (((v15.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v15.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
	'b12: {
		v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v99 = iota(cx.lid0);
		v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v101 = and_r(v99, splat(0xffff));
		v104 = ((((v100 as u16)) as u32)).checked_div(v65).unwrap_or(0);
		v105 = v101;
		v106 = { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v107 = { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v109 = add_r(splat(v98.wrapping_mul(v104) as u32), v106);
		v110 = (v65 == 1u32);
		if v110 {
			v112 = cge_r(v109, splat(v57 as u32));
			v115 = v112;
			break 'b12;
		} else {
			v115 = splat(if v110 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v116 = v115;
	v117 = bic_r(v14, v116);
	v118 = any(&v117);
	if v118 {
		'b19: {
			v120 = v57.checked_div(v59).unwrap_or(0);
			v121 = bsl_r(v117, { let w0 = words1(v109); let w1 = words1(splat(v120 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v123 = sub_r(v109, mul_r(v121, splat(v120 as u32)));
			v125 = add_r(mul_r(v123, splat(v59 as u32)), v121);
			v126 = clt_r(v109, splat(v57 as u32));
			v127 = (v61 <= 8u32);
			v128 = (v61 <= 16u32);
			if v128 {
				'b22: {
					v133 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
					v134 = and_r(v117, v133);
					v135 = any(&v134);
					if v135 {
						'b25: {
							if ((0u32 < v61)) {
								v170 = v16.wrapping_add((((0u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v172 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v174 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v170, ((v172 as u16)), v123);
								v175 = v174;
								v178 = v175;
								break 'b25;
							} else {
								v178 = splat(0u32 as u32);
								break 'b25;
							}
						}
						'b38: {
							if ((1u32 < v61)) {
								v184 = v16.wrapping_add((((1u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v186 = (((v17.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v188 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v184, ((v186 as u16)), v123);
								v189 = v188;
								v192 = v189;
								break 'b38;
							} else {
								v192 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							v193 = fla((cx.fp as u64).wrapping_add(18176), 4);
							if ((2u32 < v61)) {
								v199 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v201 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v203 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v199, ((v201 as u16)), v123);
								v204 = v203;
								v207 = v204;
								break 'b49;
							} else {
								v207 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = v207; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
							v209 = fla((cx.fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v215 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v217 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v219 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v215, ((v217 as u16)), v123);
								v220 = v219;
								v223 = v220;
								break 'b62;
							} else {
								v223 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = v223; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
							if ((4u32 < v61)) {
								v230 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v232 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v234 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v230, ((v232 as u16)), v123);
								v235 = v234;
								v238 = v235;
								break 'b75;
							} else {
								v238 = splat(0u32 as u32);
								break 'b75;
							}
						}
						'b85: {
							if ((5u32 < v61)) {
								v244 = v16.wrapping_add((((5u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v246 = (((v17.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v248 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v244, ((v246 as u16)), v123);
								v249 = v248;
								v252 = v249;
								break 'b85;
							} else {
								v252 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b91: {
							if ((6u32 < v61)) {
								v258 = v16.wrapping_add((((6u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v260 = (((v17.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v262 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v258, ((v260 as u16)), v123);
								v263 = v262;
								v266 = v263;
								break 'b91;
							} else {
								v266 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b96: {
							if ((7u32 < v61)) {
								v272 = v16.wrapping_add((((7u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v274 = (((v17.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v276 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v272, ((v274 as u16)), v123);
								v277 = v276;
								v280 = v277;
								break 'b96;
							} else {
								v280 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v283 = bsl_r(v134, orr_r(v178, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(8 * r))));
						v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(8 * r))));
						v288 = bsl_r(v134, orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v291 = bsl_r(v134, orr_r(v238, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v252.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v294 = bsl_r(v134, orr_r(v266, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v127)) {
							'b101: {
								v297 = fla((cx.fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v304 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v306 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v304, ((v306 as u16)), v123);
									v309 = v308;
									v312 = v309;
									break 'b101;
								} else {
									v312 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v312; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
								if ((9u32 < v61)) {
									v319 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v321 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v323 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v319, ((v321 as u16)), v123);
									v324 = v323;
									v327 = v324;
									break 'b104;
								} else {
									v327 = splat(0u32 as u32);
									break 'b104;
								}
							}
							'b107: {
								if ((10u32 < v61)) {
									v333 = v16.wrapping_add((((10u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v335 = (((v17.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v337 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v333, ((v335 as u16)), v123);
									v338 = v337;
									v341 = v338;
									break 'b107;
								} else {
									v341 = splat(0u32 as u32);
									break 'b107;
								}
							}
							'b110: {
								if ((11u32 < v61)) {
									v347 = v16.wrapping_add((((11u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v349 = (((v17.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v351 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v347, ((v349 as u16)), v123);
									v352 = v351;
									v355 = v352;
									break 'b110;
								} else {
									v355 = splat(0u32 as u32);
									break 'b110;
								}
							}
							'b113: {
								if ((12u32 < v61)) {
									v361 = v16.wrapping_add((((12u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v363 = (((v17.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v365 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v361, ((v363 as u16)), v123);
									v366 = v365;
									v369 = v366;
									break 'b113;
								} else {
									v369 = splat(0u32 as u32);
									break 'b113;
								}
							}
							'b116: {
								if ((13u32 < v61)) {
									v375 = v16.wrapping_add((((13u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v377 = (((v17.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v379 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v375, ((v377 as u16)), v123);
									v380 = v379;
									v383 = v380;
									break 'b116;
								} else {
									v383 = splat(0u32 as u32);
									break 'b116;
								}
							}
							'b119: {
								if ((14u32 < v61)) {
									v389 = v16.wrapping_add((((14u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v391 = (((v17.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v393 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v389, ((v391 as u16)), v123);
									v394 = v393;
									v397 = v394;
									break 'b119;
								} else {
									v397 = splat(0u32 as u32);
									break 'b119;
								}
							}
							'b122: {
								if ((15u32 < v61)) {
									v403 = v16.wrapping_add((((15u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v405 = (((v17.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v407 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v403, ((v405 as u16)), v123);
									v408 = v407;
									v411 = v408;
									break 'b122;
								} else {
									v411 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(8 * r))));
							v415 = bsl_r(v134, orr_r(v412, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v418 = bsl_r(v134, orr_r(v341, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v421 = bsl_r(v134, orr_r(v369, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v424 = bsl_r(v134, orr_r(v397, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v411.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							(v157, v158, v159, v160, v161, v162, v163, v164) = (v283, v288, v291, v294, v415, v418, v421, v424);
							break 'b22;
						} else {
							(v157, v158, v159, v160, v161, v162, v163, v164) = (v283, v288, v291, v294, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b22;
						}
					} else {
						(v157, v158, v159, v160, v161, v162, v163, v164) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b22;
					}
				}
				if ((v65 > 1u32)) {
					v426 = v157;
					v427 = and_r(v106, splat(0xffff));
					v428 = fla((cx.fp as u64).wrapping_add(23552), 4);
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v426; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v430 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
					v431 = v430;
					v432 = v427;
					v433 = { let v = words1(v431); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v435 = v433;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v158; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
					v440 = { let v = words1(v438); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v442 = v440;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v159; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v445 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
					v447 = { let v = words1(v445); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v449 = v447;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v160; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
					v454 = { let v = words1(v452); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v456 = v454;
					if ((!v127)) {
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v161; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v462 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
						v464 = { let v = words1(v462); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v466 = v464;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v162; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
						v471 = { let v = words1(v469); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v473 = v471;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v163; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
						v478 = { let v = words1(v476); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v480 = v478;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v164; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
						v485 = { let v = words1(v483); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v487 = v485;
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v435, v442, v449, v456, v466, v473, v480, v487);
						break 'b19;
					} else {
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v435, v442, v449, v456, v161, v162, v163, v164);
						break 'b19;
					}
				} else {
					(v138, v139, v140, v141, v142, v143, v144, v145) = (v157, v158, v159, v160, v161, v162, v163, v164);
					break 'b19;
				}
			} else {
				(v138, v139, v140, v141, v142, v143, v144, v145) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b29: {
			v146 = fla((cx.fp as u64).wrapping_add(18176), 4);
			{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
			v148 = fla((cx.fp as u64).wrapping_add(18432), 4);
			{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
			v150 = v126;
			v151 = and_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				v490 = add_r(v121, splat(1u32 as u32));
				v494 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v490.0[r], v151.0[r])));
				v498 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v121.0[r], v151.0[r])));
				v499 = add_r(v498, v107);
				(v503, v504, v505) = (v151, v499, v32);
				'l28: loop {
					v506 = any(&v503);
					if v506 {
						v509 = clt_r(v504, v494);
						v510 = and_r(v503, v509);
						v511 = any(&v510);
						if v511 {
							v515 = mul64(cat_w(v504, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v517 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v504.0[r], v510.0[r])));
							v518 = v517;
							(v521, v522, v523) = (v510, 0u32, v518);
							'l45: loop {
								'b59: {
									v524 = any(&v521);
									if v524 {
										'b63: {
											v540 = (v522 < v63);
											if v540 {
												v545 = bsl_r(v521, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v540 { u32::MAX } else { 0 }));
												v548 = v545;
												break 'b63;
											} else {
												v548 = splat(if v540 { u32::MAX } else { 0 });
												break 'b63;
											}
										}
										v549 = v548;
										v550 = and_r(v521, v549);
										v551 = any(&v550);
										if v551 {
											'b82: {
												v553 = fla((cx.fp as u64).wrapping_add(19712), 4);
												{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v523; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
												v557 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(8 * r))));
												v558 = mul_r(v557, splat(2u32 as u32));
												v562 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v550, v558), 8);
												v563 = v18.wrapping_add(8u64);
												v564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(8 * r))));
												v565 = mul_r(v564, splat(2u32 as u32));
												v569 = ld_u64((0u64.wrapping_add((v563 as u64))) as *const u8, ix_on(v550, v565), 8);
												v570 = lo::<1, 2>(v562);
												v572 = lo::<1, 2>(shr64(v562, (32u64 as u32) % 64));
												v573 = lo::<1, 2>(v569);
												v575 = lo::<1, 2>(shr64(v569, (32u64 as u32) % 64));
												v576 = and_r(v570, splat(65535u32 as u32));
												v577 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v127 {
													v580 = fla((cx.fp as u64).wrapping_add(23552), 4);
													{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v576; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
													v582 = fla((cx.fp as u64).wrapping_add(24576), 4);
													{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v141; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
													v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v584.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v589 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(0u32 as u32)), splat(1))), v138);
													v594 = orr_r(v589, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(1u32 as u32)), splat(1))), v139));
													v599 = orr_r(v594, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(2u32 as u32)), splat(1))), v140));
													v602 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(3u32 as u32)), splat(1)));
													v603 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(8 * r))));
													v605 = orr_r(v599, and_r(v602, v603));
													v606 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
													v610 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v605.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v606, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v613 = v610;
													break 'b82;
												} else {
													if v128 {
														v631 = fla((cx.fp as u64).wrapping_add(23552), 4);
														{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v576; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
														v633 = fla((cx.fp as u64).wrapping_add(24576), 4);
														{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v141; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
														v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
														v636 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v635.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v640 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(0u32 as u32)), splat(1))), v138);
														v645 = orr_r(v640, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(1u32 as u32)), splat(1))), v139));
														v650 = orr_r(v645, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(2u32 as u32)), splat(1))), v140));
														v653 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(3u32 as u32)), splat(1)));
														v654 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(8 * r))));
														v656 = orr_r(v650, and_r(v653, v654));
														v661 = orr_r(v656, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(4u32 as u32)), splat(1))), v142));
														v666 = orr_r(v661, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(5u32 as u32)), splat(1))), v143));
														v671 = orr_r(v666, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(6u32 as u32)), splat(1))), v144));
														v676 = orr_r(v671, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(7u32 as u32)), splat(1))), v145));
														v677 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
														v681 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v676.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v677, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v613 = v681;
														break 'b82;
													} else {
														v686 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v576, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v690 = i7c7c91fcf00140ea(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v550, v686, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v123);
														v691 = v690;
														v613 = v691;
														break 'b82;
													}
												}
											}
											'b90: {
												v614 = ceq_r(v577, splat(1u32 as u32));
												v615 = clt_r(v613, v572);
												v616 = and_r(v614, splat(1));
												v618 = and_r(v616, and_r(v615, splat(1)));
												v619 = ceq_r(v577, splat(0u32 as u32));
												v620 = ceq_r(v613, v572);
												v621 = and_r(v619, splat(1));
												v625 = cne_r(orr_r(v618, and_r(v621, and_r(v620, splat(1)))), R([vdupq_n_u32(0); 1]));
												v627 = ceq_r(v577, splat(2u32 as u32));
												v628 = and_r(v550, v627);
												v629 = any(&v628);
												if v629 {
													v696 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v572, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v698 = and_r(v613, splat(0xffff));
													v699 = clt_r(v698, splat(512u32 as u32));
													v700 = v699;
													v701 = and_r(v628, v700);
													v706 = lda_u32(add64(v696, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v698.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v701);
													v712 = bsl_r(v628, and_r(v699, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v706.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v698, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v625);
													v715 = v712;
													break 'b90;
												} else {
													v715 = v625;
													break 'b90;
												}
											}
											v717 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v715, splat(1)));
											v718 = and_r(v717, v573);
											v724 = bsl_r(v550, orr_r(v718, and_r(mvn_r(v717), v575)), v523);
											v725 = bic_r(v550, v116);
											v726 = any(&v725);
											if v726 {
												v728 = v522.wrapping_add(1u32);
												(v521, v522, v523) = (v725, v728, v724);
												continue 'l45;
											} else {
												v526 = v724;
												break 'b59;
											}
										} else {
											v526 = v523;
											break 'b59;
										}
									} else {
										v526 = v523;
										break 'b59;
									}
								}
								'b72: {
									v527 = bic_r(v510, v116);
									v528 = v526;
									v530 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v528.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v531 = and_r(v527, v530);
									v532 = f32::from_bits(2143289344u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = splat(v532.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v531.0[r], v.0[r], o)); } }
									{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = splat(v532.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v531.0[r], v.0[r], o)); } }
									v535 = orr_r(v505, v531);
									v536 = bic_r(v527, v535);
									v537 = bic_r(v536, v116);
									v538 = any(&v537);
									if v538 {
										v733 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v528, splat((1i64 as i32) as u32)));
										v734 = fla((cx.fp as u64).wrapping_add(19712), 4);
										v736 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v504.0[r], v537.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v736; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v741 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v537, v733), 8);
										v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(8 * r))));
										v744 = (lo::<1, 2>(v741));
										v745 = fla((cx.fp as u64).wrapping_add(23552), 4);
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v744; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v747 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
										v748 = v747;
										v749 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(8 * r))));
										v750 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v742.0[r], v748.0[r], v749.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = v750; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v752 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(8 * r))));
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = ((lo::<1, 2>(shr64(v741, (32u64 as u32) % 64)))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v757 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
										v758 = v757;
										v759 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(8 * r))));
										v760 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v752.0[r], v758.0[r], v759.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = v760; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										break 'b72;
									} else {
										break 'b72;
									}
								}
								v764 = bic_r(v510, v535);
								v765 = bic_r(v764, v116);
								v766 = any(&v765);
								if v766 {
									v768 = add_r(v504, splat(v65 as u32));
									(v503, v504, v505) = (v765, v768, v535);
									continue 'l28;
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
			} else {
				break 'b29;
			}
		}
		if v118 {
			'b48: {
				v771 = v65.wrapping_shr(1u32 as u32);
				if v118 {
					if ((v771 > 0u32)) {
						v774 = v771;
						'l52: loop {
							v776 = (v774.wrapping_mul(v104) as u16);
							v777 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(8 * r))));
							v778 = fla((cx.fp as u64).wrapping_add(23552), 4);
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v777; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v780 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
							v781 = fla((cx.fp as u64).wrapping_add(24576), 4);
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v780; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(8 * r))));
							v784 = v783;
							v785 = v784;
							v786 = (v776 as u32);
							v787 = { let v = words1(v785); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v787; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v790 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(8 * r))));
							v791 = v790;
							v792 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v792.0[r], v791.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v795 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v795; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v797 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v797; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v799 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(8 * r))));
							v800 = v799;
							v802 = { let v = words1(v800); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v802; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v805 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(8 * r))));
							v806 = v805;
							v807 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v807.0[r], v806.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							if v118 {
								v822 = v774.wrapping_shr(1u32 as u32);
								if v118 {
									if ((v822 > 0u32)) {
										v774 = v822;
										continue 'l52;
									} else {
										break 'b48;
									}
								} else {
									break 'b48;
								}
							} else {
								break 'b48;
							}
						}
					} else {
						break 'b48;
					}
				} else {
					break 'b48;
				}
			}
			v813 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
			v814 = and_r(v117, v813);
			v815 = any(&v814);
			if v815 {
				v830 = mul_r(splat(2u32 as u32), v125);
				v833 = add64(splat64(v24 as u64), mul64(cat_w(v830, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(8 * r))));
				{ let i = words1(v830); stj_u32(v814, v834, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v836 = add_r(v830, splat(1u32 as u32));
				v839 = add64(splat64(v24 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v840 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(8 * r))));
				{ let i = words1(v836); stj_u32(v814, v840, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			} else {
				return;
			}
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36b1d575ae7dbd17(cx: Cx, k: R<1>) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = and_r(v1, v46);
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v54 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v48.0[r])));
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r])));
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `initBatchTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39245ab79d46e39c(cx: Cx, k: R<1>) {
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
	let mut v15: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v141: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: u64;
	let mut v173: u64;
	let mut v184: u64;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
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
		v15 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v28 = (((v2 as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v38 = (((v2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v72 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v72 >= v28)) {
		return;
	} else {
		'b14: {
			v76 = fla((cx.fp as u64).wrapping_add(14848), 12);
			zrob((cx.fp as u64).wrapping_add(14848), &v1, 12);
			zro(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v80 = fla((cx.fp as u64).wrapping_add(14852), 12);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(14856), 12);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v84 = (v72 as u64);
			v85 = v84.wrapping_mul(28u64);
			v88 = (((v3.wrapping_add(v85).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v90 = clt_r(v71, splat(v88 as u32));
			v91 = and_r(v1, v90);
			v92 = any(&v91);
			if v92 {
				v96 = add_r(splat(v72.wrapping_mul(v34).wrapping_mul(v32) as u32), v71);
				cpy(at(0u64.wrapping_add((v5 as u64)), v96, 12), at((cx.fp as u64).wrapping_add(14848), iota(0), 12), &v91, 12);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b17: {
			v105 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
			v106 = and_r(v1, v105);
			v107 = any(&v106);
			if v107 {
				v110 = v72.wrapping_mul(v34).wrapping_mul(v36);
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v106.0[r]); } }
				break 'b17;
			} else {
				break 'b17;
			}
		}
		'b20: {
			v119 = clt_r(v71, splat(v38 as u32));
			v120 = and_r(v1, v119);
			v121 = any(&v120);
			if v121 {
				v123 = v72.wrapping_mul(v38);
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v123 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v120.0[r]); } }
				break 'b20;
			} else {
				break 'b20;
			}
		}
		v132 = ceq_r(v71, splat(0u32 as u32));
		v133 = and_r(v1, v132);
		v134 = any(&v133);
		if v134 {
			'b25: {
				if ((v40 != 0u32)) {
					v143 = v76;
					break 'b25;
				} else {
					v141 = v4.wrapping_add(v84.wrapping_mul(12u64));
					v143 = splat64(v141 as u64);
					break 'b25;
				}
			}
			v147 = v6.wrapping_add((((v72.wrapping_mul(v34) as u64)).wrapping_mul(12u64)));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v147 as u64) as *mut u8, 12); }
			v150 = v11.wrapping_add(v84.wrapping_mul(12u64));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v150 as u64) as *mut u8, 12); }
			(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
			v155 = fla((cx.fp as u64).wrapping_add(16128), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v157 = fla((cx.fp as u64).wrapping_add(16132), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v159 = fla((cx.fp as u64).wrapping_add(16136), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v161 = fla((cx.fp as u64).wrapping_add(16140), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v163 = fla((cx.fp as u64).wrapping_add(16144), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v165 = fla((cx.fp as u64).wrapping_add(16148), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v167 = fla((cx.fp as u64).wrapping_add(16152), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v169 = v10.wrapping_add(v85);
			{ let f = at((cx.fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v169 as u64) as *mut u8, 28); }
			if ((v72 == 0u32)) {
				v173 = v12.wrapping_add(0u64);
				(((v173 as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
				if ((v30 == 0u32)) {
					v184 = v13.wrapping_add(0u64);
					(((v184 as u64)) as *mut u32).write_unaligned(0u32);
					(((v184.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		} else {
			return;
		}
	}
}

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42214e29583338d5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => id5cc67a67122ad99(cx, k, st),
		1 => i4700476b74627dc1(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictForestKernel`'s region 1 (Split(648, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4700476b74627dc1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v658: R<1>;
	let mut v663: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v692: R<1>;
	let mut v697: R<1>;
	let mut v677: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v708: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v66 = (st.add(48) as *const u32).read_unaligned();
	v105 = (st.add(64) as *const u32).read_unaligned();
	v107 = (st.add(80) as *const R<1>).read_unaligned();
	v108 = (st.add(112) as *const R<1>).read_unaligned();
	v116 = (st.add(144) as *const R<1>).read_unaligned();
	v117 = (st.add(176) as *const R<1>).read_unaligned();
	v119 = (st.add(208) as *const R<1>).read_unaligned();
	v120 = (st.add(240) as *const bool).read_unaligned();
	v126 = (st.add(256) as *const R<1>).read_unaligned();
	v127 = (st.add(288) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v658 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v658); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v663 = add_r(v658, splat(1u32 as u32));
			{ let i = words1(v663); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v654 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v655 = and_r(v13, v654);
		v656 = any(&v655);
		if v656 {
			'b11: {
				if v656 {
					if ((0u32 < v66)) {
						(v672, v673, v674) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v677 = mul_r(splat(2u32 as u32), add_r(splat(v672.wrapping_mul(v105) as u32), v107));
							v681 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v677.0[r], v655.0[r])));
							v682 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v673.0[r], v681.0[r])));
							v683 = add_r(v677, splat(1u32 as u32));
							v687 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v683.0[r], v655.0[r])));
							v688 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v674.0[r], v687.0[r])));
							if v656 {
								v708 = v672.wrapping_add(1u32);
								if v656 {
									if ((v708 < v66)) {
										(v672, v673, v674) = (v708, v682, v688);
										continue 'l12;
									} else {
										(v690, v691) = (v682, v688);
										break 'b11;
									}
								} else {
									(v690, v691) = (v682, v688);
									break 'b11;
								}
							} else {
								(v690, v691) = (v682, v688);
								break 'b11;
							}
						}
					} else {
						(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v692 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v692); stj_u32(v655, v690, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v697 = add_r(v692, splat(1u32 as u32));
			{ let i = words1(v697); stj_u32(v655, v691, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4915a8597f953176(cx: Cx, k: R<1>) {
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			'b21: {
				v82 = clt_r(v58, splat(v23 as u32));
				v83 = and_r(v0, v82);
				v84 = any(&v83);
				if v84 {
					v87 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
					v90 = add64(splat64(v6 as u64), v89);
					cpy(at(0u64.wrapping_add((v6 as u64)), v87, 2), at(0u64.wrapping_add((v3 as u64)), v87, 2), &v83, 2);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			v96 = clt_r(v58, splat(v67 as u32));
			v97 = and_r(v0, v96);
			v98 = any(&v97);
			if v98 {
				v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
				v103 = mul64(v102, splat64(12u64 as u64));
				v104 = add64(splat64(v7 as u64), v103);
				cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
				v107 = mul64(v102, splat64(4u64 as u64));
				v108 = add64(splat64(v8 as u64), v107);
				cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
				return;
			} else {
				return;
			}
		}
	}
}

/// `fixupBucketsBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52af410ff76b415d(cx: Cx) {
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: u32;
	let mut v131: u64;
	let mut v133: u16;
	let mut v134: u32;
	let mut v136: u16;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v159: i32;
	let mut v160: i32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: i32;
	let mut v167: i32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: i32;
	let mut v174: i32;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v233: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = bic_r(v1, v104);
					v106 = any(&v105);
					if v106 {
						v108 = v77.wrapping_mul(v30);
						v112 = v8.wrapping_add((((v108.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v113 = (v108 as u64);
						v115 = v9.wrapping_add(v113.wrapping_mul(12u64));
						v119 = v10.wrapping_add((((v108.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v120 = v113.wrapping_mul(2u64);
						v121 = v5.wrapping_add(v120);
						v122 = v6.wrapping_add(v120);
						v123 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v124 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v126 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v123, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
						if v106 {
							if ((v64 < v96)) {
								v129 = v64;
								'l27: loop {
									'b30: {
										v131 = ((v129 as u64)).wrapping_mul(2u64);
										v133 = (((v121.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v134 = (v133 as u32);
										v136 = (((v122.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v137 = (v136 as u32);
										v139 = ceq_r(v63, splat(0u32 as u32));
										v140 = and_r(v105, v139);
										v141 = any(&v140);
										if v141 {
											v149 = fla((cx.fp as u64).wrapping_add(14848), 12);
											cpy(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), [(v115.wrapping_add((((v133 as u64)).wrapping_mul(12u64))) as u64); 8], &v140, 12);
											v156 = v115.wrapping_add((((v136 as u64)).wrapping_mul(12u64)));
											v157 = v156.wrapping_add(0u64);
											v158 = ld_u32(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v159 = (((cx.fp as u64).wrapping_add(14848).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v160 = (((v157 as u64)) as *const i32).read_unaligned();
											(((v157 as u64)) as *mut i32).write_unaligned(v160.wrapping_sub(v159));
											v163 = v156.wrapping_add(4u64);
											v164 = fla((cx.fp as u64).wrapping_add(14852), 12);
											v165 = ld_u32(((cx.fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v166 = (((cx.fp as u64).wrapping_add(14852).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v167 = (((v163 as u64)) as *const i32).read_unaligned();
											(((v163 as u64)) as *mut i32).write_unaligned(v167.wrapping_sub(v166));
											v170 = v156.wrapping_add(8u64);
											v171 = fla((cx.fp as u64).wrapping_add(14856), 12);
											v172 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v173 = (((cx.fp as u64).wrapping_add(14856).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v174 = (((v170 as u64)) as *const i32).read_unaligned();
											(((v170 as u64)) as *mut i32).write_unaligned(v174.wrapping_sub(v173));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v179 = v134.wrapping_mul(v32);
										v180 = add_r(splat(v179 as u32), v124);
										v184 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v119 as u64))) as *const u32, v180.0[r], v105.0[r])));
										v187 = ceq_r(and_r(v184, v126), splat(0u32 as u32));
										v188 = and_r(v105, v187);
										v189 = bic_r(v105, v188);
										v190 = bic_r(v189, v104);
										v191 = any(&v190);
										if v191 {
											v193 = fla((cx.fp as u64).wrapping_add(14848), 12);
											v195 = add_r(splat(v134.wrapping_mul(v102) as u32), v63);
											cpy(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v112 as u64)), v195, 12), &v190, 12);
											v200 = fla((cx.fp as u64).wrapping_add(14856), 12);
											v201 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v203 = cne_r(v201, splat((0i64 as i32) as u32));
											v204 = and_r(v190, v203);
											v205 = any(&v204);
											if v205 {
												v211 = v112.wrapping_add((((v137.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v214 = add64(splat64(v211 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
												v215 = add64(v214, splat64(0u64 as u64));
												v216 = ld_u32(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v217 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v217, v216), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v220 = add64(v214, splat64(4u64 as u64));
												v221 = fla((cx.fp as u64).wrapping_add(14852), 12);
												v222 = ld_u32(((cx.fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v223 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v223, v222), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v226 = add64(v214, splat64(8u64 as u64));
												v227 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v228 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v228, v227), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v106 {
										v233 = v129.wrapping_add(v76);
										if v106 {
											if ((v233 < v96)) {
												v129 = v233;
												continue 'l27;
											} else {
												return;
											}
										} else {
											return;
										}
									} else {
										return;
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(647, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54940ea7077d7888(cx: Cx, st: *mut u8) -> u32 {
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v13: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v656: R<1>;
	let mut v661: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v690: R<1>;
	let mut v695: R<1>;
	let mut v675: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v706: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(320) as *const u32).read_unaligned();
	v105 = (st.add(336) as *const u32).read_unaligned();
	v107 = (st.add(352) as *const R<1>).read_unaligned();
	v108 = (st.add(384) as *const R<1>).read_unaligned();
	v116 = (st.add(416) as *const R<1>).read_unaligned();
	v117 = (st.add(448) as *const R<1>).read_unaligned();
	v118 = (st.add(480) as *const R<1>).read_unaligned();
	v119 = (st.add(512) as *const bool).read_unaligned();
	v125 = (st.add(528) as *const R<1>).read_unaligned();
	v126 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v656 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v656); stj_u32(v118, v125, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v661 = add_r(v656, splat(1u32 as u32));
			{ let i = words1(v661); stj_u32(v118, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v653 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v654 = any(&v653);
		if v654 {
			'b11: {
				if v654 {
					if ((0u32 < v66)) {
						(v670, v671, v672) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v675 = mul_r(splat(2u32 as u32), add_r(splat(v670.wrapping_mul(v105) as u32), v107));
							v679 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v675.0[r], v653.0[r])));
							v680 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v671.0[r], v679.0[r])));
							v681 = add_r(v675, splat(1u32 as u32));
							v685 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v681.0[r], v653.0[r])));
							v686 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v672.0[r], v685.0[r])));
							if v654 {
								v706 = v670.wrapping_add(1u32);
								if v654 {
									if ((v706 < v66)) {
										(v670, v671, v672) = (v706, v680, v686);
										continue 'l12;
									} else {
										(v688, v689) = (v680, v686);
										break 'b11;
									}
								} else {
									(v688, v689) = (v680, v686);
									break 'b11;
								}
							} else {
								(v688, v689) = (v680, v686);
								break 'b11;
							}
						}
					} else {
						(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v690 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v690); stj_u32(v653, v688, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v695 = add_r(v690, splat(1u32 as u32));
			{ let i = words1(v695); stj_u32(v653, v689, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i552636ae99be5e75(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words1(v95); let ys = [0; 8]; let b = bits(&v100); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words1(v96); let ys = [0; 8]; let b = bits(&v140); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words1(v97); let ys = [0; 8]; let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v1);
			(st.add(48) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `numericBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56c184d4945b2872(cx: Cx) {
	let mut v2: R<1>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v70: R<1>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v81: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = bic_r(v2, v51);
	v53 = any(&v52);
	if v53 {
		'b15: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 1]));
			v58 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v52, v49), 8);
			v60 = add64(splat64(v6 as u64), mul64(v55, splat64(4u64 as u64)));
			v63 = eq64(v58, splat64(((9223372036854775808u64 as i64)) as u64));
			v64 = bic_r(v52, v63);
			v65 = any(&v64);
			if v65 {
				(v73, v74, v75, v76) = (v64, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v77 = any(&v73);
						if v77 {
							'b21: {
								v83 = (v74 < 32u32);
								if v83 {
									v87 = bsl_r(v73, clt_r(v75, v76), splat(if v83 { u32::MAX } else { 0 }));
									v90 = v87;
									break 'b21;
								} else {
									v90 = splat(if v83 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v91 = v90;
							v92 = and_r(v73, v91);
							v93 = any(&v92);
							if v93 {
								v96 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1))));
								v100 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v92, v96), 8);
								v102 = lt64s(v100, v58);
								v103 = and_r(v92, v102);
								v104 = bic_r(v92, v102);
								v106 = bsl_r(v103, add_r(v96, splat(1u32 as u32)), v75);
								v107 = bsl_r(v104, v96, v76);
								if v93 {
									v110 = v74.wrapping_add(1u32);
									(v73, v74, v75, v76) = (v92, v110, v106, v107);
									continue 'l14;
								} else {
									v79 = v106;
									break 'b20;
								}
							} else {
								v79 = v75;
								break 'b20;
							}
						} else {
							v79 = v75;
							break 'b20;
						}
					}
					v81 = bsl_r(v64, add_r(splat(v18 as u32), v79), splat(0u32 as u32));
					v70 = v81;
					break 'b15;
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<1> = v70; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v52.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i683c94803c271daf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<1> {
	let mut v10: R<1>;
	let mut v25: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: i64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: i64;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v121: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v123: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v143: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: u32;
	'b3: {
		v10 = k;
		v25 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v25 == 2u32)) {
			v29 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = add_r(splat(v29 as u32), a5);
			v34 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v30.0[r], v10.0[r])));
			v36 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v38 = clt_r(v34, splat(v36 as u32));
			v39 = bic_r(v10, v38);
			v41 = (((base_on(&v39, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
			v42 = bsl_r(v39, splat(v41 as u32), v34);
			v46 = v42;
			break 'b3;
		} else {
			if ((v25 == 1u32)) {
				v49 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v50 = add_r(splat(v49 as u32), a5);
				v54 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v50.0[r], v10.0[r])));
				v56 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v57 = a0.wrapping_add(12u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v60 = clt_r(v54, splat(v58 as u32));
				v61 = bic_r(v10, v60);
				v62 = (((base_on(&v61, (v57 as u64)) as u64)) as *const u32).read_unaligned();
				v64 = add_r(splat(v56 as u32), bsl_r(v61, splat(v62 as u32), v54));
				v68 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v64.0[r], v10.0[r])));
				v46 = v68;
				break 'b3;
			} else {
				v71 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v72 = add_r(splat(v71 as u32), a5);
				v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 8);
				v79 = lt64(splat64(9218868437227405312u64 as u64), and_r(v76, splat64(9223372036854775807u64 as u64)));
				v80 = and_r(v10, v79);
				v81 = (9223372036854775808u64 as i64);
				v82 = bic_r(v10, v80);
				v84 = eq64(v76, splat64(9223372036854775808u64 as u64));
				v85 = and_r(v82, v84);
				v87 = bsl_w(v85, splat64(0u64 as u64), v76);
				v89 = lt64s(v87, splat64((0i64 as i64) as u64));
				v90 = bic_r(v82, v89);
				v93 = bsl_w(v82, bsl_w(v90, v87, eor_r(v87, splat64((9223372036854775807i64 as i64) as u64))), splat64(v81 as u64));
				v95 = eq64(v93, splat64(v81 as u64));
				v96 = and_r(v10, v95);
				v97 = bic_r(v10, v95);
				v99 = (((base_on(&v96, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
				v100 = any(&v97);
				if v100 {
					v103 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v106 = a3.wrapping_add((((v103 as u64)).wrapping_mul(8u64)));
					v108 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v110 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v111 = v93;
					v112 = (v106 as i64);
					(v115, v116, v117, v118) = (v97, 0u32, splat(0u32 as u32), splat(v108 as u32));
					'l8: loop {
						'b13: {
							v119 = any(&v115);
							if v119 {
								'b14: {
									v125 = (v116 < 32u32);
									if v125 {
										v129 = bsl_r(v115, clt_r(v117, v118), splat(if v125 { u32::MAX } else { 0 }));
										v132 = v129;
										break 'b14;
									} else {
										v132 = splat(if v125 { u32::MAX } else { 0 });
										break 'b14;
									}
								}
								v133 = v132;
								v134 = and_r(v115, v133);
								v135 = any(&v134);
								if v135 {
									v138 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
									v139 = (v112 as u64);
									v143 = ld_u64((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v134, v138), 8);
									v146 = lt64s(v143, v111);
									v147 = and_r(v134, v146);
									v148 = bic_r(v134, v146);
									v150 = bsl_r(v147, add_r(v138, splat(1u32 as u32)), v117);
									v151 = bsl_r(v148, v138, v118);
									if v135 {
										v154 = v116.wrapping_add(1u32);
										(v115, v116, v117, v118) = (v134, v154, v150, v151);
										continue 'l8;
									} else {
										v121 = v150;
										break 'b13;
									}
								} else {
									v121 = v117;
									break 'b13;
								}
							} else {
								v121 = v117;
								break 'b13;
							}
						}
						v123 = bsl_r(v97, add_r(splat(v110 as u32), v121), splat(v99 as u32));
						v46 = v123;
						break 'b3;
					}
				} else {
					v46 = splat(v99 as u32);
					break 'b3;
				}
			}
		}
	}
	return v46;
}

