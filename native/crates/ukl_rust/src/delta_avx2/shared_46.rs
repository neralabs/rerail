//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `killed_above`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic226742667b587c0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	'b4: {
		v2 = k;
		v10 = 0i32;
		v14 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v15 = i766f743a5479fe5f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v18 = and_r(v2, v17);
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(if true { u32::MAX } else { 0 }), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(splat(v27 as u32), a1);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							'b12: {
								v45 = a0.wrapping_add((((v27 as u64)).wrapping_mul(80u64)));
								v46 = fla((cx.fp as u64).wrapping_add(2048), 80);
								cpy(at((cx.fp as u64).wrapping_add(2048), iota(0), 80), [(v45 as u64); 8], &v39, 80);
								v48 = fla((cx.fp as u64).wrapping_add(4608), 80);
								cpy(at((cx.fp as u64).wrapping_add(4608), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), a1, 80), &v39, 80);
								v50 = fla((cx.fp as u64).wrapping_add(2112), 80);
								v51 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v52 = v51;
								v53 = and_r(v39, v52);
								v54 = bic_r(v39, v52);
								v55 = any(&v53);
								if v55 {
									v58 = id7bfea856823e73f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
									v60 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v63 = v60;
									break 'b12;
								} else {
									v63 = splat(v10 as u32);
									break 'b12;
								}
							}
							'b15: {
								v64 = any(&v54);
								if v64 {
									v66 = i1016ad30f1d8c140(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
									v68 = bsl_r(v54, and_r(v66, splat(1)), v63);
									v71 = v68;
									break 'b15;
								} else {
									v71 = v63;
									break 'b15;
								}
							}
							v73 = cne_r(v71, R([vdupq_n_u32(0); 1]));
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v77, v80, v75, v76);
								continue 'l3;
							} else {
								(v32, v33) = (v76, v75);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(if false { u32::MAX } else { 0 }), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v24;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic240736f5c3faa49(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ic6fd0ab29156eefc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic255666fa239d544(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = i4a97e3440db9c17e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic269adc266531fcb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v68: R<1>;
	let mut v73: bool;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v75: R<1>;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v133: bool;
	let mut v122: u32;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v135: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v148: R<1>;
	let mut v154: R<1>;
	let mut v160: R<1>;
	let mut v167: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v197: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v217: bool;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v209: u32;
	let mut v231: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v270: R<2>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v308: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	'b4: {
		v4 = k;
		v35 = lda_u64(add64(a0, splat64(216u64 as u64)), v4);
		v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v4);
		v39 = ceq_r(v37, splat(0u32 as u32));
		v40 = and_r(v4, v39);
		v41 = bic_r(v4, v40);
		v42 = any(&v41);
		if v42 {
			v45 = lda_u64(add64(a0, splat64(224u64 as u64)), v41);
			v46 = add64(a0, splat64(208u64 as u64));
			v47 = fla((cx.fp as u64).wrapping_add(18944), 48);
			cpy(at((cx.fp as u64).wrapping_add(18944), iota(0), 48), l64(v46), &v41, 48);
			v49 = ld_u64(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 48);
			v50 = fla((cx.fp as u64).wrapping_add(18968), 48);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(18968)) as *const u8, iota(0), 48);
			v56 = lda_u32(add64(v49, mul64(cat_w(add_r(v51, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41);
			v57 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v41, a0, v56);
			v58 = add64(a0, splat64(176u64 as u64));
			v59 = lda_u64(v58, v41);
			v60 = if4a8eb52e45d92a3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, v59, a1);
			v62 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v37));
			v65 = lda_u32(add64(v45, cat_w(v62, R([vdupq_n_u32(0); 1]))), v41);
			(v70, v71, v72) = (v41, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v73 = any(&v70);
					if v73 {
						v83 = clt_r(splat(v71 as u32), v65);
						v86 = and_r(v83, ceq_r(v72, splat(4294967295u32 as u32)));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							'b14: {
								v91 = add_r(v62, splat(4u32 as u32));
								v92 = 5u32.wrapping_mul(v71);
								v98 = lda_u32(add64(v45, cat_w(add_r(v91, splat(4u32.wrapping_mul(v92.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v87);
								v99 = ceq_r(v98, a2);
								v100 = v99;
								v101 = and_r(v87, v100);
								v102 = any(&v101);
								if v102 {
									v110 = lda_u32(add64(v45, cat_w(add_r(v91, splat(4u32.wrapping_mul(v92.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v101);
									v112 = bsl_r(v101, ceq_r(v110, v60), v99);
									v115 = v112;
									break 'b14;
								} else {
									v115 = v99;
									break 'b14;
								}
							}
							v116 = v115;
							v117 = and_r(v87, v116);
							v118 = bsl_r(v117, splat(v71 as u32), v72);
							v119 = bic_r(v87, v40);
							v120 = any(&v119);
							if v120 {
								v122 = v71.wrapping_add(1u32);
								(v70, v71, v72) = (v119, v122, v118);
								continue 'l3;
							} else {
								v75 = v118;
								break 'b9;
							}
						} else {
							v75 = v72;
							break 'b9;
						}
					} else {
						v75 = v72;
						break 'b9;
					}
				}
				v77 = ceq_r(v75, splat(4294967295u32 as u32));
				v78 = and_r(v41, v77);
				v79 = orr_r(v40, v78);
				v80 = bic_r(v41, v79);
				v81 = any(&v80);
				if v81 {
					v127 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v60.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v130, v131, v132) = (v80, 0u32, v127);
					'l15: loop {
						'b22: {
							v133 = any(&v130);
							if v133 {
								v169 = lda_u64(v58, v130);
								v173 = lda_u32(add64(v169, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v130);
								v175 = clt_r(splat(v131 as u32), v173);
								v176 = and_r(v130, v175);
								v177 = any(&v176);
								if v177 {
									'b26: {
										v183 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v60.0[r], vdupq_n_s32(-(((v131 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v184 = and_r(v176, v183);
										v185 = any(&v184);
										if v185 {
											v192 = i0d6146b8fc077e3c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v184, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v131))) as u32)));
											v193 = v192;
											v197 = bsl_r(v184, mul_r(eor_r(v132, (lo::<1, 2>(v193))), splat(2246822519u32 as u32)), v132);
											v202 = bsl_r(v184, mul_r(eor_r(v197, (lo::<1, 2>(shr64(v193, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v132);
											v205 = v202;
											break 'b26;
										} else {
											v205 = v132;
											break 'b26;
										}
									}
									v206 = bic_r(v176, v79);
									v207 = any(&v206);
									if v207 {
										v209 = v131.wrapping_add(1u32);
										(v130, v131, v132) = (v206, v209, v205);
										continue 'l15;
									} else {
										v135 = v205;
										break 'b22;
									}
								} else {
									v135 = v132;
									break 'b22;
								}
							} else {
								v135 = v132;
								break 'b22;
							}
						}
						v137 = eor_r(v135, R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v139 = lda_u32(add64(v57, splat64(344u64 as u64)), v80);
						v140 = sub_r(v139, splat(1u32 as u32));
						v141 = add_r(v62, splat(4u32 as u32));
						v142 = mul_r(splat(5u32 as u32), v75);
						v148 = lda_u32(add64(v45, cat_w(add_r(v141, mul_r(splat(4u32 as u32), add_r(v142, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v80);
						v154 = lda_u32(add64(v45, cat_w(add_r(v141, mul_r(splat(4u32 as u32), add_r(v142, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v80);
						v160 = lda_u32(add64(v45, cat_w(add_r(v141, mul_r(splat(4u32 as u32), add_r(v142, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v80);
						v167 = lda_u32(add64(v45, cat_w(add_r(v154, mul_r(splat(4u32 as u32), and_r(v137, sub_r(v160, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v80);
						(v212, v213, v214, v215, v216) = (v80, v167, v79, a6, a6);
						'l25: loop {
							'b33: {
								v217 = any(&v212);
								if v217 {
									v226 = cne_r(v213, splat(0u32 as u32));
									v227 = and_r(v212, v226);
									v228 = any(&v227);
									if v228 {
										'b38: {
											v231 = sub_r(v213, splat(1u32 as u32));
											v233 = lda_u64(add64(v57, splat64(600u64 as u64)), v227);
											v234 = mul_r(splat(4u32 as u32), v231);
											v239 = lda_u32(add64(v57, add64(v233, cat_w(v234, R([vdupq_n_u32(0); 1])))), v227);
											v241 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v239.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v242 = and_r(v227, v241);
											v243 = bic_r(v227, v242);
											v244 = bic_r(v243, v214);
											v245 = any(&v244);
											if v245 {
												'b39: {
													v248 = fla((cx.fp as u64).wrapping_add(13312), 48);
													cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), l64(v46), &v244, 48);
													v250 = fla((cx.fp as u64).wrapping_add(13356), 48);
													v251 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
													v252 = ceq_r(v251, splat(4u32 as u32));
													v253 = v252;
													v254 = and_r(v244, v253);
													v255 = fla((cx.fp as u64).wrapping_add(13348), 48);
													v256 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
													v258 = and_r(v252, ceq_r(v256, splat(1u32 as u32)));
													v259 = v258;
													v260 = and_r(v244, v259);
													v261 = any(&v260);
													if v261 {
														v270 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v260, v57, v231, v140);
														v272 = lda_u32(add64(a0, splat64(248u64 as u64)), v260);
														v275 = bsl_r(v260, ge64s(v270, cat_w(v272, R([vdupq_n_u32(0); 1]))), v258);
														v278 = v275;
														break 'b39;
													} else {
														v278 = v258;
														break 'b39;
													}
												}
												v279 = v278;
												v280 = and_r(v244, v279);
												v281 = orr_r(v242, v280);
												v282 = bic_r(v244, v281);
												v283 = bic_r(v282, v214);
												v284 = any(&v283);
												if v284 {
													v286 = ibb63fa38535957e9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v283, a0, a1, v57, v231);
													v288 = ceq_r(v286, R([vdupq_n_u32(0); 1]));
													v289 = and_r(v283, v288);
													v290 = orr_r(v281, v289);
													v291 = bic_r(v283, v290);
													v292 = bic_r(v291, v214);
													v293 = any(&v292);
													if v293 {
														v297 = i2328dedbd34819a0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v292, a0, a1, orr_r(v231, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v215);
														v298 = bsl_r(v292, v297, v215);
														if a3 {
															v301 = bsl_r(v292, v297, v216);
															v302 = orr_r(v214, v292);
															(v264, v265, v266) = (v302, v298, v301);
															break 'b38;
														} else {
															(v264, v265, v266) = (v214, v298, v216);
															break 'b38;
														}
													} else {
														(v264, v265, v266) = (v214, v215, v216);
														break 'b38;
													}
												} else {
													(v264, v265, v266) = (v214, v215, v216);
													break 'b38;
												}
											} else {
												(v264, v265, v266) = (v214, v215, v216);
												break 'b38;
											}
										}
										v267 = bic_r(v227, v264);
										v268 = any(&v267);
										if v268 {
											v308 = lda_u32(add64(v45, cat_w(add_r(v148, v234), R([vdupq_n_u32(0); 1]))), v267);
											(v212, v213, v214, v215, v216) = (v267, v308, v264, v265, v266);
											continue 'l25;
										} else {
											(v219, v220, v221) = (v264, v265, v266);
											break 'b33;
										}
									} else {
										(v219, v220, v221) = (v214, v215, v216);
										break 'b33;
									}
								} else {
									(v219, v220, v221) = (v214, v215, v216);
									break 'b33;
								}
							}
							v222 = bic_r(v80, v219);
							v223 = bsl_r(v222, v220, v221);
							v68 = v223;
							break 'b4;
						}
					}
				} else {
					v68 = a6;
					break 'b4;
				}
			}
		} else {
			v68 = a6;
			break 'b4;
		}
	}
	return v68;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic278807cfed5c70c(cx: Cx) {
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
	i714ca83cf5d15597(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27fa3c5a1b8d322(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: i64;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v77: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v121: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v181: R<1>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i89edbcdf59193992(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<1, 2>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = i4eb4930454705f7c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R(core::array::from_fn(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
										v131 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = i89edbcdf59193992(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = i4eb4930454705f7c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v198, a0, a2, v207);
									v211 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<1, 2>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = i89edbcdf59193992(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2aea0f0fcc5a26f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = iab93c895322d274b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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

/// `fx_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d1a160672a4bbe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	v3 = k;
	v10 = (cx.fp as u64).wrapping_add(1536);
	(((v10 as u64)) as *mut u64).write_unaligned(a0);
	v12 = (cx.fp as u64).wrapping_add(1544);
	(((v12 as u64)) as *mut u64).write_unaligned(a1);
	v14 = (cx.fp as u64).wrapping_add(1552);
	(((v14 as u64)) as *mut u64).write_unaligned(a2);
	v16 = (cx.fp as u64).wrapping_add(1560);
	(((v16 as u64)) as *mut u32).write_unaligned(a3);
	v18 = (cx.fp as u64).wrapping_add(1564);
	(((v18 as u64)) as *mut u32).write_unaligned(a4);
	v20 = (cx.fp as u64).wrapping_add(1568);
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	(((v20 as u64)) as *mut u32).write_unaligned(v22);
	v24 = (cx.fp as u64).wrapping_add(1572);
	v26 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(v26);
	v28 = (cx.fp as u64).wrapping_add(1576);
	v30 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	(((v28 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(1580);
	(((v32 as u64)) as *mut u32).write_unaligned(a5);
	v34 = (cx.fp as u64).wrapping_add(3072);
	core::ptr::copy((v10 as u64) as *const u8, (v34 as u64) as *mut u8, 48);
	return ;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2e30f085f722034(cx: Cx) {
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
	i9b9d9325beb84de6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2f97cb679ad8c04(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b5: {
		v1 = k;
		v6 = (cx.fp as u64).wrapping_add(3072);
		v7 = (cx.fp as u64).wrapping_add(11008);
		i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v9 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 248);
		v12 = i36afca844dfc2dca(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
		if ((v12 >= 2u64)) {
			if ((((a1 as u64)) <= v12)) {
				v19 = (cx.fp as u64).wrapping_add(19200);
				v20 = (cx.fp as u64).wrapping_add(21248);
				i9cfb18ac134a8664(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6, a1);
				v22 = (cx.fp as u64).wrapping_add(38912);
				core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
				v25 = (((v19 as u64)) as *const u32).read_unaligned();
				if ((v25 == 5u32)) {
					v36 = (cx.fp as u64).wrapping_add(23552);
					core::ptr::copy((v19 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v29 = (cx.fp as u64).wrapping_add(19200);
	ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
	v31 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
	v33 = (cx.fp as u64).wrapping_add(23552);
	core::ptr::copy((v29 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
	return ;
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic39ca3f5276556d5(cx: Cx) {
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
	ibed14435d16a3bc7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3b0bffb31215600(cx: Cx) {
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
	i94dd386279dbaff9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3c9c5b1021de3fe(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = i9e8955a00d9091ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3d3d9ee3b350c06(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> i64 {
	let mut v2: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: i64;
	let mut v93: i64;
	let mut v65: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v85: u64;
	let mut v86: i64;
	let mut v91: i64;
	'b3: {
		v2 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v31 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v29)) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (((a1.wrapping_add(((v36.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v43 = (cx.fp as u64).wrapping_add(37376);
			core::ptr::copy((a0 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
			v45 = (cx.fp as u64).wrapping_add(37552);
			(((v45 as u64)) as *mut u64).write_unaligned(a1);
			v47 = (cx.fp as u64).wrapping_add(37560);
			(((v47 as u64)) as *mut u64).write_unaligned(a4);
			v49 = (cx.fp as u64).wrapping_add(37568);
			(((v49 as u64)) as *mut u64).write_unaligned(a6);
			v51 = (cx.fp as u64).wrapping_add(37576);
			(((v51 as u64)) as *mut u32).write_unaligned(a7);
			v53 = v43.wrapping_add(208u64);
			core::ptr::copy((a5 as u64) as *const u8, (v53 as u64) as *mut u8, 48);
			v55 = (cx.fp as u64).wrapping_add(45568);
			core::ptr::copy((v43 as u64) as *const u8, (v55 as u64) as *mut u8, 256);
			v57 = (cx.fp as u64).wrapping_add(9216);
			core::ptr::copy((v55 as u64) as *const u8, (v57 as u64) as *mut u8, 256);
			v63 = i93d35085ac6e5d68(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v2, v57, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v93 = v63;
			break 'b3;
		} else {
			v65 = (((v21 as u64)) as *const u32).read_unaligned();
			v72 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v65.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v73 = (cx.fp as u64).wrapping_add(17664);
			v74 = (cx.fp as u64).wrapping_add(23040);
			i20a5f36382b093dd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v2, a0, a2, v72, a3);
			v76 = (cx.fp as u64).wrapping_add(40960);
			core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
			core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 168);
			v85 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v72).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v86 = (v85 as i64);
			v91 = i20b2f75425e2a1ca(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v2, a1, v73, v86, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v93 = v91;
			break 'b3;
		}
	}
	return v93;
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ee4e7dc23d6e88(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i6ce0568925f38081(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3fbcb234fbd0233(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v37: bool;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v59: u64;
	let mut v61: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v77: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v13 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(7424);
	v17 = (cx.fp as u64).wrapping_add(9984);
	ia3593d3b56f6f529(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v13);
	v19 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 80);
	core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 80);
	(v23, v24, v25) = (a1, 0u32, v9);
	'l1: loop {
		'b9: {
			'b4: {
				v26 = (cx.fp as u64).wrapping_add(7472);
				v27 = (((v26 as u64)) as *const u32).read_unaligned();
				v28 = (cx.fp as u64).wrapping_add(7468);
				v29 = (((v28 as u64)) as *const u32).read_unaligned();
				v30 = v27.wrapping_sub(v29);
				v31 = ic95f4a92d04dfbd1(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v16);
				v32 = v30.wrapping_add(v31);
				if ((v23 < v32)) {
					break 'b4;
				} else {
					if ((v24.wrapping_add(1u32) == v15)) {
						break 'b4;
					} else {
						v44 = v23.wrapping_sub(v32);
						v45 = (cx.fp as u64).wrapping_add(7476);
						v46 = (((v45 as u64)) as *const u32).read_unaligned();
						v47 = (cx.fp as u64).wrapping_add(13312);
						ia3593d3b56f6f529(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v46);
						core::ptr::copy((v19 as u64) as *const u8, (v47 as u64) as *mut u8, 80);
						core::ptr::copy((v47 as u64) as *const u8, (v16 as u64) as *mut u8, 80);
						(v72, v73) = (v25, v44);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v23 >= v30)) as u8));
				v37 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v37 {
					v52 = (cx.fp as u64).wrapping_add(7440);
					v53 = (((v52 as u64)) as *const u64).read_unaligned();
					v54 = (((v52 as u64)) as *const u64).read_unaligned();
					v56 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v59 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v2, v53, 0u32, v56.wrapping_add(v23).wrapping_sub(v30), 1u32, 0u64);
					v61 = (((v59 as i64)) as u32);
					v66 = v61;
					break 'b10;
				} else {
					v63 = (((v28 as u64)) as *const u32).read_unaligned();
					v64 = v63.wrapping_add(v23);
					v66 = v64;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v66);
			v68 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v16 as u64) as *const u8, (v68 as u64) as *mut u8, 80);
			v70 = orr_r(v25, v2);
			(v72, v73) = (v70, v23);
			break 'b9;
		}
		v74 = bic_r(v2, v72);
		v75 = any(&v74);
		if v75 {
			v77 = v24.wrapping_add(1u32);
			if v75 {
				(v23, v24, v25) = (v73, v77, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic498a5774f58219f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: u32;
	'b3: {
		v1 = k;
		v12 = fla((cx.fp as u64).wrapping_add(12544), 24);
		v13 = fla((cx.fp as u64).wrapping_add(13312), 24);
		v14 = (l64(a1)[first(&v1) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			i4554cc70ee44f76a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
			v21 = fla((cx.fp as u64).wrapping_add(19456), 24);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
			break 'b3;
		} else {
			i818014822bf4736d(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, v14, a4);
			v25 = fla((cx.fp as u64).wrapping_add(19456), 24);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13312), &v1, 24);
	v29 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v32 = i652118fbdaf5e5c0(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v31);
	{ let i = words1(iota(0)); stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v35 = fla((cx.fp as u64).wrapping_add(12548), 24);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(12548)) as *const u8, iota(0), 24);
	v37 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v36);
	v38 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v39 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v38);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v37, v39), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(14096), 48);
	v44 = fla((cx.fp as u64).wrapping_add(12556), 24);
	v45 = ld_u32(((cx.fp as u64).wrapping_add(12556)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v45, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v48 = fla((cx.fp as u64).wrapping_add(14104), 48);
	v49 = fla((cx.fp as u64).wrapping_add(12560), 24);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v50, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = fla((cx.fp as u64).wrapping_add(14112), 48);
	v54 = fla((cx.fp as u64).wrapping_add(12552), 24);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(12552)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v55, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(14120), 48);
	v59 = fla((cx.fp as u64).wrapping_add(12564), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v60, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v64 = 0u32;
	'l4: loop {
		v66 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v67 = lo::<1, 2>(v66);
		v69 = ((v64 as u64)).wrapping_mul(8u64);
		v71 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v69 as u64))) as *const u8, iota(0), 48);
		v72 = add_r(v67, splat(40u32 as u32));
		v74 = i6c3a6102de66210b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v72, a4, v64, v71);
		v75 = any(&v1);
		if v75 {
			v77 = v64.wrapping_add(1u32);
			if v75 {
				if ((v77 < 6u32)) {
					v64 = v77;
					continue 'l4;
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

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4b5d1f84fa1853b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v232: R<2>;
	let mut v234: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v265: u64;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(48128);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v8, v99);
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
		v110 = and_r(v8, v109);
		v111 = bic_r(v8, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v64, v127);
			v130 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = ia9fddd8050e867c5(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v125, v128, v92, v130, v132);
			v134 = mul_r(splat(8u32 as u32), v92);
			v137 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v137), 1);
			v141 = ceq_r(v133, splat(4294967295u32 as u32));
			v144 = orr_r(v141, ceq_r(v140, splat(268435455u32 as u32)));
			v145 = and_r(v111, v144);
			v146 = orr_r(v110, v145);
			v147 = bic_r(v111, v146);
			v148 = any(&v147);
			if v148 {
				v153 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(5u32 as u32))));
				v155 = add64(splat64(v128 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
				v156 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v153), 1);
				v159 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(0u32 as u32))));
				v162 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v159), 1);
				v163 = mul_r(splat(8u32 as u32), v162);
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(2u32 as u32))));
				v169 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v166), 1);
				v172 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(1u32 as u32))));
				v175 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v172), 1);
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(1u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v178), 1);
				v183 = ceq_r(v156, splat(6u32 as u32));
				v184 = bic_r(v147, v183);
				v185 = bsl_r(v184, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
				v186 = add_r(splat(2u32 as u32), v133);
				v190 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v147, v186), 4);
				v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v190);
				(v194, v195) = (v147, 0u32);
				'l13: loop {
					'b18: {
						v196 = any(&v194);
						if v196 {
							v212 = clt_r(splat(v195 as u32), v181);
							v213 = and_r(v194, v212);
							v214 = any(&v213);
							if v214 {
								'b23: {
									v217 = fla((cx.fp as u64).wrapping_add(31232), 176);
									cpy(at((cx.fp as u64).wrapping_add(31232), iota(0), 176), [(v64 as u64); 8], &v213, 176);
									v219 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v213, v217, v169, v175);
									v220 = fla((cx.fp as u64).wrapping_add(37632), 80);
									if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v213, v217, v219);
									v222 = fla((cx.fp as u64).wrapping_add(49664), 80);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v213, 80);
									v224 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v213, v220, v175, splat(v195 as u32));
									v225 = v195.wrapping_add(1u32);
									v227 = clt_r(splat(v225 as u32), v181);
									v228 = and_r(v213, v227);
									v229 = any(&v228);
									if v229 {
										v232 = fla((cx.fp as u64).wrapping_add(23296), 128);
										v234 = ((v195 as u64)).wrapping_mul(8u64);
										{ let i = words1(iota(0)); stj_u64(v228, v224, |j| (((cx.fp as u64).wrapping_add(23296).wrapping_add((v234 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
										break 'b23;
									} else {
										break 'b23;
									}
								}
								v239 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v242 = and_r(v239, ceq_r(splat(v225 as u32), v181));
								v243 = and_r(v213, v242);
								v246 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(2u32 as u32))));
								v249 = ld_u32(base_on(&v243, 0u64.wrapping_add((v128 as u64))), ix_on(v243, v246), 1);
								id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v213, v191, v140, splat(v195 as u32), bsl_w(v243, cat_w(sub_r(splat(4294967295u32 as u32), v249), R([vdupq_n_u32(0); 1])), v224));
								v254 = bic_r(v213, v146);
								v255 = any(&v254);
								if v255 {
									(v194, v195) = (v254, v225);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v198 = v185;
					v200 = lda_u64(add64(v191, splat64(600u64 as u64)), v147);
					v205 = add64(v191, add64(v200, cat_w(mul_r(splat(4u32 as u32), v140), R([vdupq_n_u32(0); 1]))));
					v206 = v198;
					sta_u32(v205, v147, v206);
					i30440cc288236ee5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v147, v191, v140, v206);
					if ((v132 != 4u32)) {
						return ;
					} else {
						if v148 {
							v261 = (cx.fp as u64).wrapping_add(27392);
							v262 = v78.wrapping_add(40u64);
							v263 = (((v262 as u64)) as *const u32).read_unaligned();
							v264 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v263);
							v265 = (cx.fp as u64).wrapping_add(28928);
							ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v78, v128, v264, 2u32, v130, v132);
							v267 = (cx.fp as u64).wrapping_add(34304);
							core::ptr::copy((v267 as u64) as *const u8, (v265 as u64) as *mut u8, 48);
							core::ptr::copy((v265 as u64) as *const u8, (v261 as u64) as *mut u8, 48);
							v270 = (((v262 as u64)) as *const u32).read_unaligned();
							v271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v270);
							v272 = fla((cx.fp as u64).wrapping_add(23296), 128);
							v273 = sub_r(v181, splat(1u32 as u32));
							v274 = R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i396e1e723aa358b7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, splat64(v64 as u64), splat64(v125 as u64), splat64(v261 as u64), splat64(v271 as u64), v133, v272, v273, splat(if true { u32::MAX } else { 0 }), orr_r(v274, add_r(v140, splat(1u32 as u32))));
							v279 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v280 = bic_r(v147, v279);
							{ let i = words1(v153); stj_u32(v147, bsl_r(v280, splat(4u32 as u32), splat(3u32 as u32)), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v284 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v285 = and_r(v147, v284);
							v286 = any(&v285);
							if v286 {
								v289 = (((v262 as u64)) as *const u32).read_unaligned();
								v290 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v285, v64, v289);
								v292 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								i6619accf46ebb491(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v285, splat64(v290 as u64), splat(v292 as u32), v133, v191, v140);
								return ;
							} else {
								return ;
							}
						} else {
							return ;
						}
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

/// `consolidate_encruns_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5296cee9466eb92(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = id147ffb9e16ca5c7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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

/// `ukl_tg_sum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic529f9b23fb6d082(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v37: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v38: u32;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					{ let i = words1(v10); stj_u32(v19, splat(v16 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v43, v33), 4);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(8u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words1(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic532f319dde4294b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i3fbec4cf582b17d6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, false);
			v109 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v123);
			i4c383e729e6507e9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic53861c7a7fbbcbb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v49: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v68: R<1>;
	let mut v72: bool;
	let mut v129: R<1>;
	let mut v74: u32;
	let mut v84: R<1>;
	let mut v86: u64;
	let mut v87: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v100: u32;
	let mut v120: R<1>;
	let mut v127: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla((cx.fp as u64).wrapping_add(8192), 352);
	v24 = fla((cx.fp as u64).wrapping_add(38656), 352);
	v25 = fla((cx.fp as u64).wrapping_add(49920), 352);
	i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v2, a0, splat(v22 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(90112), 352);
	cpyb((cx.fp as u64).wrapping_add(49920), (cx.fp as u64).wrapping_add(90112), &v2, 352);
	cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(49920), &v2, 352);
	v30 = fla((cx.fp as u64).wrapping_add(38956), 352);
	{ let i = words1(iota(0)); stj_u32(v2, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(38956)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(38936), 352);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(38936)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(38920), 352);
	{ let i = words1(iota(0)); stj_u64(v2, a4, |j| (((cx.fp as u64).wrapping_add(38920)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(61440), 352);
	cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(38656), &v2, 352);
	v39 = fla((cx.fp as u64).wrapping_add(19456), 352);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(61440), &v2, 352);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19456), &v2, 352);
	v42 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v44, v45, v46) = (v2, v42, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v47 = any(&v44);
			if v47 {
				v52 = cne_r(v45, splat(4294967295u32 as u32));
				v53 = and_r(v44, v52);
				v54 = any(&v53);
				if v54 {
					'b11: {
						v57 = i9227506654fc419c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v53, a0, a1, v45);
						v59 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
						v60 = and_r(v53, v59);
						v61 = bic_r(v53, v60);
						v62 = any(&v61);
						if v62 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v62 {
											if ((0u32 < a3)) {
												v74 = 0u32;
												'l22: loop {
													v75 = add_r(splat(a7 as u32), v46);
													v76 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v61, a0, v22, v45);
													v77 = fla((cx.fp as u64).wrapping_add(38656), 80);
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v61, a0, v76);
													v79 = fla((cx.fp as u64).wrapping_add(50688), 80);
													cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v61, 80);
													v81 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v61, v77, v45, splat(v74 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v61, a6, v75, v74, v81);
													if v62 {
														v100 = v74.wrapping_add(1u32);
														if v62 {
															if ((v100 < a3)) {
																v74 = v100;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v84 = add_r(splat(a7 as u32), v46);
									v86 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v84);
									{ let i = words1(v87); stj_u32(v61, a5, |j| ((0u64.wrapping_add((v86 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v61, a6, v84, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v72 = (a8 != 0u64);
								if v72 {
									v110 = bsl_r(v61, ceq_r(a5, splat(a10 as u32)), splat(if v72 { u32::MAX } else { 0 }));
									v113 = v110;
									break 'b23;
								} else {
									v113 = splat(if v72 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v114 = v113;
								v115 = and_r(v61, v114);
								v116 = any(&v115);
								if v116 {
									v120 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v46)));
									{ let i = words1(v120); stj_u64(v115, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v127 = bsl_r(v61, add_r(v46, splat(1u32 as u32)), v46);
							v68 = v127;
							break 'b11;
						} else {
							v68 = v46;
							break 'b11;
						}
					}
					if v54 {
						v129 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v53, v23);
						(v44, v45, v46) = (v53, v129, v68);
						continue 'l1;
					} else {
						v49 = v68;
						break 'b6;
					}
				} else {
					v49 = v46;
					break 'b6;
				}
			} else {
				v49 = v46;
				break 'b6;
			}
		}
		return v49;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic560e69ceaad8712(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v21 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v22 = add64(a0, splat64(68u64 as u64));
		v23 = lda_u32(v22, v2);
		v25 = clt_r(a1, v23);
		v26 = bic_r(v2, v25);
		v27 = lda_u32(v22, v26);
		v28 = add64(a0, splat64(80u64 as u64));
		v29 = lda_u32(v28, v26);
		v32 = clt_r(a1, add_r(v27, v29));
		v33 = bic_r(v26, v32);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v26, bsl_r(v33, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v42 = lda_u32(v22, v2);
		v44 = clt_r(a1, v42);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v22, v45);
			v49 = lda_u32(v28, v45);
			v52 = clt_r(a1, add_r(v48, v49));
			v53 = and_r(v45, v52);
			v54 = bic_r(v45, v52);
			v55 = lda_u32(v22, v53);
			v56 = sub_r(a1, v55);
			v57 = lda_u32(v22, v54);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v28, v54);
			v62 = bsl_r(v45, bsl_r(v54, sub_r(v58, v59), v56), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v65, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v67 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v72, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v76 = fla((cx.fp as u64).wrapping_add(4116), 32);
		v77 = lda_u32(v68, v2);
		v79 = ceq_r(v77, splat(2u32 as u32));
		v80 = and_r(v2, v79);
		v81 = bic_r(v2, v79);
		v82 = any(&v80);
		if v82 {
			v85 = lda_u32(add64(a0, splat64(64u64 as u64)), v80);
			v86 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v87 = sub_r(v85, v86);
			v89 = clt_r(splat(4096u32 as u32), v87);
			v90 = bic_r(v80, v89);
			v91 = bsl_r(v90, v87, splat(4096u32 as u32));
			v94 = v91;
			break 'b6;
		} else {
			v94 = splat(v9 as u32);
			break 'b6;
		}
	}
	v96 = lda_u32(add64(a0, splat64(64u64 as u64)), v81);
	{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v81, v96, v94), |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v99 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v100 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v101 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-7))));
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v113 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v115 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic56c08c4c3e447ae(cx: Cx) {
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
	ia2ea0bfbbd801d8c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

