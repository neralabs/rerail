//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83b714db6be42db8(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i01d409d323fdfbda(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83e4ad692224b096(cx: Cx) {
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
	ia0f6bb70514d0964(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8402510099842d60(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v38: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v161: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v163: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v164: R<1>;
	let mut v119: bool;
	let mut v131: u32;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v195: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v129: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v299: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v282: bool;
	let mut v296: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<1>;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = ceq_r(a6, splat(4294967295u32 as u32));
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v33, 0u32, splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v49 = any(&v40);
					if v49 {
						v57 = add_r(a2, splat(8u32 as u32));
						v60 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v40, v57), 1);
						v61 = bsl_r(v40, v60, v42);
						v62 = clt_r(splat(v41 as u32), v61);
						v65 = and_r(v62, clt_r(v43, splat(2u32 as u32)));
						v66 = and_r(v40, v65);
						v67 = any(&v66);
						if v67 {
							'b14: {
								v70 = ifb731627a3736941(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v66, v29, a3, v41);
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v66, v72);
								v74 = any(&v73);
								if v74 {
									v81 = bsl_r(v73, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v41))) as u32)), v44);
									v84 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v73, v81), 1);
									v86 = bsl_r(v73, cne_r(v84, splat(1u32 as u32)), v71);
									(v89, v90) = (v86, v81);
									break 'b14;
								} else {
									(v89, v90) = (v71, v44);
									break 'b14;
								}
							}
							'b22: {
								v91 = v89;
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v92);
								v94 = bic_r(v93, v32);
								v95 = any(&v94);
								if v95 {
									'b26: {
										v98 = ceq_r(v43, splat(0u32 as u32));
										v99 = and_r(v94, v98);
										v100 = bic_r(v94, v98);
										v101 = any(&v99);
										if v101 {
											v112 = bsl_r(v99, v70, v45);
											v113 = ifed9e57a19c46dd4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, v29, a3, a4, a5, v41);
											v114 = bsl_w(v99, v113, v46);
											(v117, v118) = (v112, v114);
											break 'b26;
										} else {
											(v117, v118) = (v45, v46);
											break 'b26;
										}
									}
									'b35: {
										v119 = any(&v100);
										if v119 {
											v121 = bsl_r(v100, v70, v47);
											v122 = ifed9e57a19c46dd4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v100, a0, v29, a3, a4, a5, v41);
											v123 = bsl_w(v100, v122, v48);
											(v126, v127) = (v121, v123);
											break 'b35;
										} else {
											(v126, v127) = (v47, v48);
											break 'b35;
										}
									}
									v129 = bsl_r(v94, add_r(v43, splat(1u32 as u32)), v43);
									(v104, v105, v106, v107, v108) = (v129, v117, v118, v126, v127);
									break 'b22;
								} else {
									(v104, v105, v106, v107, v108) = (v43, v45, v46, v47, v48);
									break 'b22;
								}
							}
							v109 = bic_r(v66, v32);
							v110 = any(&v109);
							if v110 {
								v131 = v41.wrapping_add(1u32);
								(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v109, v131, v61, v104, v90, v105, v106, v107, v108);
								continue 'l3;
							} else {
								(v51, v52, v53, v54, v55) = (v104, v105, v107, v106, v108);
								break 'b9;
							}
						} else {
							(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
							break 'b9;
						}
					} else {
						(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
						break 'b9;
					}
				}
				if v34 {
					v134 = fla((cx.fp as u64).wrapping_add(10752), 352);
					v135 = fla((cx.fp as u64).wrapping_add(22016), 352);
					iaa6be563d4e3b098(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, a0, a6);
					v137 = fla((cx.fp as u64).wrapping_add(52736), 352);
					cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v33, 352);
					cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v33, 352);
					v140 = fla((cx.fp as u64).wrapping_add(11052), 352);
					{ let i = words1(iota(0)); stj_u32(v33, v51, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v142 = fla((cx.fp as u64).wrapping_add(11032), 352);
					v143 = cat_w(v52, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v33, orr_r(v143, shl64(cat_w(v53, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v148 = fla((cx.fp as u64).wrapping_add(11016), 352);
					{ let i = words1(iota(0)); stj_u64(v33, v54, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v150 = fla((cx.fp as u64).wrapping_add(11024), 352);
					{ let i = words1(iota(0)); stj_u64(v33, v55, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v152 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, v134);
					(v155, v156, v157, v158, v159, v160) = (v33, v152, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v161 = any(&v155);
							if v161 {
								v167 = cne_r(v156, splat(4294967295u32 as u32));
								v168 = and_r(v155, v167);
								v169 = any(&v168);
								if v169 {
									'b34: {
										v173 = cge_r(v156, v157);
										v174 = and_r(v168, v173);
										v175 = bic_r(v168, v174);
										v176 = bic_r(v175, v32);
										v177 = any(&v176);
										if v177 {
											(v189, v190, v191, v192, v193, v194) = (v176, 0u32, v158, splat(if true { u32::MAX } else { 0 }), v159, v160);
											'l33: loop {
												'b42: {
													v195 = any(&v189);
													if v195 {
														v205 = add_r(a2, splat(8u32 as u32));
														v208 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v189, v205), 1);
														v209 = bsl_r(v189, v208, v191);
														v212 = and_r(clt_r(splat(v190 as u32), v209), v192);
														v213 = and_r(v189, v212);
														v214 = any(&v213);
														if v214 {
															'b45: {
																v221 = bsl_r(v213, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v190))) as u32)), v193);
																v224 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v213, v221), 1);
																v226 = ceq_r(v224, splat(3u32 as u32));
																v227 = and_r(v213, v226);
																v228 = bic_r(v213, v226);
																v229 = any(&v227);
																if v229 {
																	v232 = i150142dbc7b78a45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v227, a0, v29, a3, a6, v156, v190);
																	v233 = add_r(v221, splat(4u32 as u32));
																	v236 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v227, v233), 1);
																	v239 = i2a2da3d8403baf2e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v227, a0, v29, a3, a6, v156, and_r(R(core::array::from_fn(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v241 = bsl_r(v227, eq64(v232, v239), v192);
																	v244 = v241;
																	break 'b45;
																} else {
																	v244 = v192;
																	break 'b45;
																}
															}
															'b50: {
																v245 = any(&v228);
																if v245 {
																	'b51: {
																		v247 = ceq_r(v224, splat(4u32 as u32));
																		v250 = orr_r(v247, ceq_r(v224, splat(5u32 as u32)));
																		v251 = and_r(v228, v250);
																		v252 = bic_r(v228, v250);
																		v253 = any(&v251);
																		if v253 {
																			v261 = i150142dbc7b78a45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v251, a0, v29, a3, a6, v156, v190);
																			v262 = add_r(v221, splat(8u32 as u32));
																			v265 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v251, v262), 1);
																			v266 = cat_w(v265, R([vdupq_n_u32(0); 1]));
																			v267 = add_r(v221, splat(12u32 as u32));
																			v270 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v251, v267), 1);
																			v275 = bsl_w(v251, orr_r(v266, shl64(cat_w(v270, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v194);
																			v277 = bsl_r(v251, eq64(v261, v275), v244);
																			(v280, v281) = (v277, v275);
																			break 'b51;
																		} else {
																			(v280, v281) = (v244, v194);
																			break 'b51;
																		}
																	}
																	v282 = any(&v252);
																	if v282 {
																		v285 = ceq_r(v224, splat(1u32 as u32));
																		v286 = and_r(v252, v285);
																		v287 = any(&v286);
																		if v287 {
																			v290 = i150142dbc7b78a45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v286, a0, v29, a3, a6, v156, v190);
																			v291 = ifed9e57a19c46dd4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v286, a0, v29, a3, a4, a5, v190);
																			v293 = bsl_r(v286, eq64(v290, v291), v280);
																			(v256, v257) = (v293, v281);
																			break 'b50;
																		} else {
																			(v256, v257) = (v280, v281);
																			break 'b50;
																		}
																	} else {
																		(v256, v257) = (v280, v281);
																		break 'b50;
																	}
																} else {
																	(v256, v257) = (v244, v194);
																	break 'b50;
																}
															}
															v258 = bic_r(v213, v32);
															v259 = any(&v258);
															if v259 {
																v296 = v190.wrapping_add(1u32);
																(v189, v190, v191, v192, v193, v194) = (v258, v296, v209, v256, v221, v257);
																continue 'l33;
															} else {
																(v197, v198, v199, v200) = (v256, v209, v221, v257);
																break 'b42;
															}
														} else {
															(v197, v198, v199, v200) = (v192, v209, v193, v194);
															break 'b42;
														}
													} else {
														(v197, v198, v199, v200) = (v192, v191, v193, v194);
														break 'b42;
													}
												}
												v201 = v197;
												v202 = and_r(v176, v201);
												v203 = bsl_r(v202, v156, v157);
												(v182, v183, v184, v185) = (v203, v198, v199, v200);
												break 'b34;
											}
										} else {
											(v182, v183, v184, v185) = (v157, v158, v159, v160);
											break 'b34;
										}
									}
									v186 = bic_r(v168, v32);
									v187 = any(&v186);
									if v187 {
										v299 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v186, v134);
										(v155, v156, v157, v158, v159, v160) = (v186, v299, v182, v183, v184, v185);
										continue 'l15;
									} else {
										v163 = v182;
										break 'b25;
									}
								} else {
									v163 = v157;
									break 'b25;
								}
							} else {
								v163 = v157;
								break 'b25;
							}
						}
						v164 = bsl_r(v33, v163, splat(4294967295u32 as u32));
						v38 = v164;
						break 'b4;
					}
				} else {
					v38 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i840f804e51114fdd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8412ec7c18e77d89(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v30: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v46: i32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v62: bool;
	let mut v73: i64;
	let mut v76: i32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: bool;
	let mut v113: bool;
	let mut v104: u64;
	let mut v106: u64;
	let mut v110: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v140: i64;
	let mut v143: i32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u32;
	'b5: {
		v6 = k;
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v33 = v30.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		if ((v26 != 4294967295u32)) {
			v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, v26);
			v38 = (((v36.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(216u32);
			v41 = (!0u32);
			v43 = (((v40 & v41)) as i64);
			v46 = (((v36.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v50 = (v43.wrapping_add((((v46 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v54 = (((v36.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = 8u32.wrapping_mul(a3);
			if ((v54 > v55)) {
				v64 = v50.wrapping_add(v55);
				v67 = v36.wrapping_add(((v64.wrapping_add(4u32) as u64)));
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				if ((v68 > 0u32)) {
					v73 = (((v64 & v41)) as i64);
					v76 = (((v36.wrapping_add(((v64 as u64))) as u64)) as *const i32).read_unaligned();
					v80 = (v73.wrapping_add((((v76 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v81 = (((v67 as u64)) as *const u32).read_unaligned();
					v82 = v80.wrapping_add(v81);
					(v59, v60, v61) = (v80, v36, v82);
					break 'b5;
				} else {
					(v59, v60, v61) = (4294967295u32, v36, 0u32);
					break 'b5;
				}
			} else {
				(v59, v60, v61) = (4294967295u32, v36, 0u32);
				break 'b5;
			}
		} else {
			(v59, v60, v61) = (4294967295u32, 0u64, 0u32);
			break 'b5;
		}
	}
	'b10: {
		v62 = (v59 != 4294967295u32);
		if v62 {
			iabead357c8e216a4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, v60, v59, v61, a4, a5);
			break 'b10;
		} else {
			break 'b10;
		}
	}
	'b15: {
		v90 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v91 = (v90 as u32);
		v93 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v94 = (v93 as u32);
		v96 = ceq_r(a4, splat(0u32 as u32));
		v97 = and_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, v33);
			if v62 {
				'b20: {
					v112 = i3a89fe08b3da0fc9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v33, v60, v59, v61, true);
					v113 = (!v112);
					if v113 {
						ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v33);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				if v113 {
					ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, v33);
					break 'b15;
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		} else {
			break 'b15;
		}
	}
	'b21: {
		v104 = (cx.fp as u64).wrapping_add(10240);
		i1d8e63b816456f30(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, a1);
		v106 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v106 as u64) as *const u8, (v104 as u64) as *mut u8, 240);
		i9b77f83392d95c37(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, v104, a3, a4, a5, a6);
		i4b67351890aba2b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, a0, v26, a1, v94, a3, a4, a5, a6);
		v110 = i80fcd25a93b7e974(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, 0u64, 0u32, a4, a5, a6);
		if v98 {
			v123 = a7.wrapping_add(0u64);
			v124 = (words1(v110)[first(&v97) & 15] as u32);
			v125 = i132ca224889ee1b1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, a8, 1u32, v124, 8u32);
			(((v123 as u64)) as *mut u32).write_unaligned(v125);
			break 'b21;
		} else {
			break 'b21;
		}
	}
	v131 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v131 == 4294967295u32)) {
		return ;
	} else {
		v135 = i80fcd25a93b7e974(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, a1, v131, a4, a5, a6);
		if v98 {
			v137 = v91.wrapping_add(216u32);
			v140 = (((v137 & ((!0u32)))) as i64);
			v143 = (((a1.wrapping_add(((v137 as u64))) as u64)) as *const i32).read_unaligned();
			v147 = (v140.wrapping_add((((v143 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v149 = v147.wrapping_add(8u32.wrapping_mul(a3));
			v150 = (words1(v110)[first(&v97) & 15] as u32);
			ifb0a6959cda1b3bd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, a1, v149, splat(v131 as u32), splat(v150 as u32), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i841b53a101f7b34a(cx: Cx) {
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
	i72fe8c4cb16589a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_width`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8430625aa29cd132(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 15] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))))), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i843ec962424f7a4a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v18: u64;
	let mut v24: i64;
	let mut v37: bool;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v108: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v411: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: u32;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v262: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v375: bool;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v18 = 0u64;
	v24 = 0i64;
	v37 = false;
	v38 = a4.wrapping_add(324u64);
	v39 = (((v38 as u64)) as *const u32).read_unaligned();
	v43 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v39 as u32), a5), splat(0u32 as u32))));
	v46 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v43), 1);
	v48 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v50 = add_r(splat(v48 as u32), mul_r(splat(4u32 as u32), v46));
	v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v50), 1);
	v54 = add_r(v53, splat(24u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v54), 1);
	v58 = fla((cx.fp as u64).wrapping_add(8704), 248);
	v59 = fla((cx.fp as u64).wrapping_add(35072), 248);
	cpy(at((cx.fp as u64).wrapping_add(35072), iota(0), 248), [(a0 as u64); 16], &v5, 176);
	v61 = add64(v59, splat64(200u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(35072).wrapping_add(200u64), iota(0), 248), l64(a3), &v5, 48);
	v63 = fla((cx.fp as u64).wrapping_add(43008), 248);
	v64 = add64(v63, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(43008).wrapping_add(0u64), iota(0), 248), at((cx.fp as u64).wrapping_add(35072).wrapping_add(0u64), iota(0), 248), &v5, 176);
	cpy(at((cx.fp as u64).wrapping_add(43008).wrapping_add(200u64), iota(0), 248), at((cx.fp as u64).wrapping_add(35072).wrapping_add(200u64), iota(0), 248), &v5, 48);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(43008).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(43008).wrapping_add(184u64)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(43008).wrapping_add(192u64)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v75 = fla((cx.fp as u64).wrapping_add(16640), 248);
	cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(43008), &v5, 248);
	cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(16640), &v5, 248);
	(v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105) = (v5, 0u32, splat(v16 as u32), splat(if v37 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v37 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v18 as u64), splat(v16 as u32), splat64(v24 as u64), splat64(v18 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v106 = any(&v79);
			if v106 {
				v112 = clt_r(splat(v80 as u32), v57);
				v113 = and_r(v79, v112);
				v114 = any(&v113);
				if v114 {
					'b11: {
						v117 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v113, a1, v46, v80);
						v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
						v120 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v113, v117), 1);
						v121 = bsl_r(v113, v120, v81);
						v122 = ceq_r(v121, splat(6u32 as u32));
						v125 = bsl_r(v113, orr_r(v122, ceq_r(v121, splat(8u32 as u32))), v82);
						v126 = v125;
						v127 = and_r(v113, v126);
						v128 = orr_r(v83, v127);
						v129 = bic_r(v113, v128);
						v130 = any(&v129);
						if v130 {
							'b12: {
								v133 = add_r(v117, splat(24u32 as u32));
								v135 = add64(splat64(a1 as u64), cat_w(v133, R([vdupq_n_u32(0); 1])));
								v136 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v133), 1);
								v137 = bsl_r(v129, v136, v84);
								v138 = ceq_r(v137, splat(4294967295u32 as u32));
								v139 = v138;
								v140 = bic_r(v129, v139);
								v141 = any(&v140);
								if v141 {
									v167 = add_r(v117, splat(12u32 as u32));
									v170 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v140, v167), 1);
									v172 = bsl_r(v140, and_r(v170, splat(255u32 as u32)), v85);
									v174 = bsl_r(v140, cne_r(v172, splat(255u32 as u32)), v138);
									(v177, v178) = (v174, v172);
									break 'b12;
								} else {
									(v177, v178) = (v138, v85);
									break 'b12;
								}
							}
							'b17: {
								v179 = v177;
								v180 = bic_r(v129, v179);
								v181 = any(&v180);
								if v181 {
									v183 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v180, v117), 1);
									v184 = bsl_r(v180, v183, v86);
									v186 = bsl_r(v180, ceq_r(v184, splat(7u32 as u32)), v177);
									(v189, v190) = (v186, v184);
									break 'b17;
								} else {
									(v189, v190) = (v177, v86);
									break 'b17;
								}
							}
							v191 = v189;
							v192 = and_r(v129, v191);
							v193 = bic_r(v129, v192);
							v194 = any(&v193);
							if v194 {
								'b22: {
									v196 = add_r(v117, splat(4u32 as u32));
									v199 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v193, v196), 1);
									v200 = bsl_r(v193, v199, v87);
									v201 = i8d21605318a47632(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v193, a2, v200);
									v202 = ceq_r(v201, splat(4294967295u32 as u32));
									v203 = v202;
									v204 = bic_r(v193, v203);
									v205 = any(&v204);
									if v205 {
										v211 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v201), splat(4u32 as u32))));
										v214 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v204, v211), 1);
										v215 = bsl_r(v204, v214, v88);
										v217 = bsl_r(v204, ceq_r(v215, splat(4294967295u32 as u32)), v202);
										(v220, v221) = (v217, v215);
										break 'b22;
									} else {
										(v220, v221) = (v202, v88);
										break 'b22;
									}
								}
								'b25: {
									v222 = v220;
									v223 = bic_r(v193, v222);
									v224 = any(&v223);
									if v224 {
										v229 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v201), splat(4u32 as u32))));
										v232 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v223, v229), 1);
										v233 = bsl_r(v223, v232, v89);
										v235 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v238 = add_r(add_r(splat(v235 as u32), mul_r(splat(128u32 as u32), v233)), splat(8u32 as u32));
										v241 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v223, v238), 1);
										v243 = bsl_r(v223, cne_r(v241, splat(0u32 as u32)), v90);
										v245 = bsl_r(v223, ceq_r(v243, R([vdupq_n_u32(0); 1])), v220);
										(v248, v249, v250) = (v245, v233, v243);
										break 'b25;
									} else {
										(v248, v249, v250) = (v220, v89, v90);
										break 'b25;
									}
								}
								v251 = v248;
								v252 = and_r(v193, v251);
								v253 = orr_r(v192, v252);
								v254 = bic_r(v193, v128);
								v255 = bic_r(v254, v253);
								v256 = any(&v255);
								if v256 {
									'b30: {
										v258 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v255, v133), 1);
										v259 = bsl_r(v255, v258, v91);
										v260 = add_r(splat(4u32 as u32), v259);
										v261 = (((v38 as u64)) as *const u32).read_unaligned();
										v262 = bsl_r(v255, splat(v261 as u32), v92);
										v267 = bsl_r(v255, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v262, a5), v260))), v93);
										v270 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v255, v267), 1);
										v271 = add_r(v117, splat(12u32 as u32));
										v273 = add64(splat64(a1 as u64), cat_w(v271, R([vdupq_n_u32(0); 1])));
										v274 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v255, v271), 1);
										v277 = bsl_r(v255, and_r(R(core::array::from_fn(|r| vshlq_u32(v274.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v94);
										v279 = ceq_r(v277, splat(2u32 as u32));
										v280 = and_r(v255, v279);
										v281 = bic_r(v255, v279);
										v282 = any(&v280);
										if v282 {
											v285 = i62764c6c8af1aa1c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v280, a2, a3, v201);
											v286 = bsl_r(v280, v285, v95);
											v289 = v286;
											break 'b30;
										} else {
											v289 = v95;
											break 'b30;
										}
									}
									'b33: {
										v290 = bsl_r(v281, splat(4294967295u32 as u32), v289);
										v291 = ceq_r(v290, splat(4294967295u32 as u32));
										v294 = and_r(v291, cne_r(and_r(v270, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v295 = v294;
										v296 = and_r(v255, v295);
										v297 = any(&v296);
										if v297 {
											v299 = iebac692fdc9e442f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v296, a2, a3, v201);
											v301 = bsl_r(v296, cne_r(v299, splat(4294967295u32 as u32)), v294);
											v304 = v301;
											break 'b33;
										} else {
											v304 = v294;
											break 'b33;
										}
									}
									'b36: {
										v305 = v304;
										v306 = and_r(v255, v305);
										v307 = bic_r(v255, v305);
										v308 = any(&v306);
										if v308 {
											v310 = iebac692fdc9e442f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v306, a2, a3, v201);
											v311 = iebac692fdc9e442f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v306, a2, a3, v201);
											v312 = lda_u64(a3, v306);
											v314 = lda_u32(add64(a3, splat64(24u64 as u64)), v306);
											v319 = lda_u32(add64(v312, mul64(cat_w(add_r(v314, v311), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v306);
											v320 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v306, a0, v319);
											v321 = bsl_w(v306, v320, v96);
											v323 = lda_u32(add64(v321, splat64(344u64 as u64)), v306);
											v324 = bsl_r(v306, v323, v97);
											v326 = i6333273ed99a4958(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v306, a0, a3, v310, v270, sub_r(v324, splat(1u32 as u32)));
											v327 = bsl_w(v306, v326, v98);
											(v330, v331, v332) = (v327, v321, v324);
											break 'b36;
										} else {
											(v330, v331, v332) = (v98, v96, v97);
											break 'b36;
										}
									}
									'b41: {
										v333 = any(&v307);
										if v333 {
											'b42: {
												v336 = cne_r(v290, splat(4294967295u32 as u32));
												v337 = and_r(v307, v336);
												v338 = bic_r(v307, v336);
												v339 = any(&v337);
												if v339 {
													v354 = lda_u64(a3, v337);
													v356 = lda_u32(add64(a3, splat64(24u64 as u64)), v337);
													v361 = lda_u32(add64(v354, mul64(cat_w(add_r(v356, v290), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v337);
													v362 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v337, a0, v361);
													v363 = bsl_w(v337, v362, v99);
													v365 = lda_u32(add64(v363, splat64(344u64 as u64)), v337);
													v366 = bsl_r(v337, v365, v100);
													v368 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v337, v363, v270, sub_r(v366, splat(1u32 as u32)));
													v369 = bsl_w(v337, v368, v330);
													(v372, v373, v374) = (v369, v363, v366);
													break 'b42;
												} else {
													(v372, v373, v374) = (v330, v99, v100);
													break 'b42;
												}
											}
											v375 = any(&v338);
											if v375 {
												v377 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v338, v271), 1);
												v380 = bsl_r(v338, and_r(R(core::array::from_fn(|r| vshlq_u32(v377.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v101);
												v381 = (((v38 as u64)) as *const u32).read_unaligned();
												v382 = bsl_r(v338, splat(v381 as u32), v102);
												v387 = bsl_r(v338, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v382, a5), splat(2u32 as u32)))), v103);
												v390 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v338, v387), 1);
												v392 = if3d98fb38758c1e2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v338, v58, a5, v201, v380, v390);
												v396 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v201), splat(1u32 as u32))));
												v399 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v338, v396), 1);
												v400 = bsl_r(v338, v399, v104);
												v401 = sub_r(v400, splat(1u32 as u32));
												v402 = i435f33ec51958403(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v338, a0, v392, v270);
												v403 = fla((cx.fp as u64).wrapping_add(33536), 80);
												id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v338, a0, v402);
												v405 = fla((cx.fp as u64).wrapping_add(45568), 80);
												cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v338, 80);
												v407 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v338, v403, v270, v401);
												v408 = bsl_w(v338, v407, v372);
												(v342, v343, v344, v345, v346, v347, v348) = (v408, v373, v374, v380, v382, v387, v400);
												break 'b41;
											} else {
												(v342, v343, v344, v345, v346, v347, v348) = (v372, v373, v374, v101, v102, v103, v104);
												break 'b41;
											}
										} else {
											(v342, v343, v344, v345, v346, v347, v348) = (v330, v99, v100, v101, v102, v103, v104);
											break 'b41;
										}
									}
									v350 = lt64s(v105, v342);
									v351 = and_r(v255, v350);
									v352 = bsl_w(v351, v342, v105);
									(v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165) = (v137, v178, v190, v200, v221, v249, v250, v259, v262, v267, v277, v290, v331, v332, v342, v343, v344, v345, v346, v347, v348, v352);
									break 'b11;
								} else {
									(v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165) = (v137, v178, v190, v200, v221, v249, v250, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105);
									break 'b11;
								}
							} else {
								(v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165) = (v137, v178, v190, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105);
								break 'b11;
							}
						} else {
							(v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165) = (v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105);
							break 'b11;
						}
					}
					if v130 {
						v411 = v80.wrapping_add(1u32);
						(v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105) = (v129, v411, v121, v125, v128, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165);
						continue 'l1;
					} else {
						v108 = v165;
						break 'b6;
					}
				} else {
					v108 = v105;
					break 'b6;
				}
			} else {
				v108 = v105;
				break 'b6;
			}
		}
		return add64(v108, splat64((1i64 as i64) as u64));
	}
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8449af9b98eb20e0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: i64;
	let mut v42: i64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: i64;
	let mut v50: u32;
	let mut v51: i64;
	let mut v61: i64;
	let mut v70: u32;
	let mut v71: i64;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = i17e772bdc5cb49b7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v20.wrapping_add(a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i82ee7fe1ada2ee03(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
				v45 = i77fdbe7f44ee433b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v26, v24);
				v46 = i17e772bdc5cb49b7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v44, v45);
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i82ee7fe1ada2ee03(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
					v51 = (v50 as i64);
					v42 = v51;
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v61 = (((v28.wrapping_add(((v30.wrapping_add(8u32.wrapping_mul(v24.wrapping_mul(v32).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v42 = v61;
						break 'b3;
					} else {
						v70 = (((v28.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(v32.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = (v70 as i64);
						v42 = v71;
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8461227bf46c5a57(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i999170a214333f3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85083f27229e644e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8516bddcad399a36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14080);
		if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v19 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(20736);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(22784);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v29, v25);
		v32 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (cx.fp as u64).wrapping_add(25088);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				v51 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(32000);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i853eccbcfc867e03(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u32;
	v1 = k;
	v17 = fla((cx.fp as u64).wrapping_add(13312), 24);
	ia4c2ba3198a8e53d(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
	v19 = fla((cx.fp as u64).wrapping_add(19456), 24);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
	v22 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v24 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v28 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v30 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v32 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v33 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v35 = i7e45d2beed40d0e9(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v22);
	{ let i = words1(iota(0)); stj_u64(v1, v35, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v38 = i8117134b3bce97b0(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v24);
	v39 = i8117134b3bce97b0(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v22);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v38, v39), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(14096), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v28, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(14104), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v30, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(14112), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v26, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(14120), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v32, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v56 = 0u32;
	'l1: loop {
		v58 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v61 = ((v56 as u64)).wrapping_mul(8u64);
		v63 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v61 as u64))) as *const u8, iota(0), 48);
		v64 = v59.wrapping_add(40u32);
		v66 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v64, a4, v56, v63);
		v67 = any(&v1);
		if v67 {
			v69 = v56.wrapping_add(1u32);
			if v67 {
				if ((v69 < 6u32)) {
					v56 = v69;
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

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85543aacc8b853a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v11, v12, v13, v14, v15, v16, v17, v18) = (v0, a1, splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v11);
			if v19 {
				v25 = cne_r(v12, splat(4294967295u32 as u32));
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = fla((cx.fp as u64).wrapping_add(8960), 80);
					ie4b5b79b105d3de4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v26, a0, v12);
					v32 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v26, 80);
					v35 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v37 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v39 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v40 = bsl_r(v26, v35, v13);
					v41 = bsl_r(v26, v37, v14);
					v42 = bsl_r(v26, v39, v15);
					v44 = cge_r(a2, v40);
					v45 = and_r(v26, v44);
					v47 = clt_r(a2, v41);
					v48 = and_r(v45, v47);
					v49 = bic_r(v45, v47);
					v51 = bsl_r(v49, splat(4294967295u32 as u32), bsl_r(v48, v12, v16));
					v52 = bsl_r(v45, v51, v17);
					v53 = orr_r(v18, v45);
					v54 = bic_r(v26, v53);
					v55 = bsl_r(v54, v42, v12);
					(v11, v12, v13, v14, v15, v16, v17, v18) = (v54, v55, v40, v41, v42, v51, v52, v53);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v0, v18);
		return bsl_r(v21, splat(4294967295u32 as u32), v17);
	}
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ab33a4522ca0b9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v47, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85af5e1e4959c4d0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v14: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v15 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v16 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((cx.fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((cx.fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	{ let i = words1(iota(0)); stj_u32(v1, v19, |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v26 = add64(v20, splat64(28u64 as u64));
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v28 = add64(v20, splat64(32u64 as u64));
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v30 = add64(v20, splat64(36u64 as u64));
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v35 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((cx.fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((cx.fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	{ let i = words1(iota(0)); stj_u32(v1, v38, |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v44 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = i157cecf1a8a4e504(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v48, v15);
		v52 = i157cecf1a8a4e504(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d3a6a4985d4788(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ice58a5e4839bb864(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ff2e8d3a1a1eea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	let mut v202: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v178: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v180: bool;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v193: u32;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v273: u32;
	let mut v352: u64;
	let mut v353: R<2>;
	let mut v354: u64;
	let mut v357: u64;
	let mut v358: R<2>;
	let mut v359: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v297: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v299: bool;
	let mut v336: u32;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v308: u32;
	let mut v309: R<1>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v317: R<1>;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v327: u32;
	let mut v329: u64;
	let mut v334: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					'b16: {
						v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v119, v63, v124);
						v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v119, v63, v127);
						v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v132 = (((v125.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
						v133 = 4u32.wrapping_add(v132);
						v134 = (((v80 as u64)) as *const u32).read_unaligned();
						if v120 {
							if ((0u32 < v130)) {
								(v137, v138, v139, v140, v141, v142, v143) = (v119, 0u32, splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l17: loop {
									'b24: {
										v145 = (((base_on(&v137, (v128.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v146 = bsl_r(v137, splat(v145 as u32), v139);
										v147 = v145;
										v151 = 384u32.wrapping_add(4u32.wrapping_mul(v147.wrapping_mul(v138).wrapping_add(3u32)));
										v152 = bsl_r(v137, splat(v151 as u32), v140);
										v153 = v151;
										v156 = (((base_on(&v137, (v128.wrapping_add(((v153 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v156.wrapping_shr(28u32 as u32) != 1u32)) {
											(v171, v172, v173) = (v141, v142, v143);
											break 'b24;
										} else {
											v178 = any(&v137);
											if v178 {
												v180 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v137, v125, v128, v138, v134);
												if v180 {
													v185 = bsl_r(v137, add_r(v141, splat(((v156 & 268435455u32)) as u32)), v141);
													(v171, v172, v173) = (v185, v142, v143);
													break 'b24;
												} else {
													v189 = bsl_r(v137, add_r(v142, splat(((v156 & 268435455u32)) as u32)), v142);
													v191 = bsl_r(v137, add_r(v143, splat(1u32 as u32)), v143);
													(v171, v172, v173) = (v141, v189, v191);
													break 'b24;
												}
											} else {
												(v171, v172, v173) = (v141, v142, v143);
												break 'b24;
											}
										}
									}
									v174 = bic_r(v137, v118);
									v175 = any(&v174);
									if v175 {
										v193 = v138.wrapping_add(1u32);
										if v175 {
											if ((v193 < v130)) {
												(v137, v138, v139, v140, v141, v142, v143) = (v174, v193, v146, v152, v171, v172, v173);
												continue 'l17;
											} else {
												(v160, v161, v162) = (v172, v171, v173);
												break 'b16;
											}
										} else {
											(v160, v161, v162) = (v172, v171, v173);
											break 'b16;
										}
									} else {
										(v160, v161, v162) = (v172, v171, v173);
										break 'b16;
									}
								}
							} else {
								(v160, v161, v162) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b16;
							}
						} else {
							(v160, v161, v162) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b16;
						}
					}
					v163 = bic_r(v119, v118);
					v164 = any(&v163);
					if v164 {
						'b27: {
							v202 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b27;
							} else {
								v208 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v163, v63, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b27;
							}
						}
						v214 = v77.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v163, v63, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v133);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v160))), R([vdupq_n_u32(0); 1])))[first(&v163) & 15] as u64);
						v225 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v163, v88, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v164 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v161))), R([vdupq_n_u32(0); 1])))[first(&v163) & 15] as u64);
								v235 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v163, v88, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v164 {
										'b48: {
											v242 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v163, v63, v242);
											v244 = (((v214 as u64)) as *const u32).read_unaligned();
											v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v163, v63, v244);
											v247 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v248 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v163, v63, v247);
											if v164 {
												if ((0u32 < v130)) {
													(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260) = (v163, 0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v218 as u32), splat(v43 as u32), splat(v43 as u32), splat(v213 as u32));
													'l49: loop {
														'b54: {
															v261 = v128.wrapping_add(324u64);
															v262 = (((base_on(&v251, (v261 as u64)) as u64)) as *const u32).read_unaligned();
															v263 = bsl_r(v251, splat(v262 as u32), v253);
															v264 = v262;
															v268 = 384u32.wrapping_add(4u32.wrapping_mul(v264.wrapping_mul(v252).wrapping_add(3u32)));
															v269 = bsl_r(v251, splat(v268 as u32), v254);
															v270 = v268;
															v273 = (((base_on(&v251, (v128.wrapping_add(((v270 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v273.wrapping_shr(28u32 as u32) != 1u32)) {
																(v287, v288, v289, v290, v291, v292) = (v255, v256, v257, v258, v259, v260);
																break 'b54;
															} else {
																v297 = any(&v251);
																if v297 {
																	v299 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v251, v125, v128, v252, v134);
																	if v299 {
																		v302 = (((v261 as u64)) as *const u32).read_unaligned();
																		v303 = bsl_r(v251, splat(v302 as u32), v255);
																		v304 = v302;
																		v308 = 384u32.wrapping_add(4u32.wrapping_mul(v304.wrapping_mul(v252).wrapping_add(3u32)));
																		v309 = bsl_r(v251, splat(v308 as u32), v256);
																		v310 = v308;
																		v312 = v128.wrapping_add(((v310 as u64)));
																		(((v312 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v257))[last(&v251)] as u32));
																		v317 = bsl_r(v251, add_r(v257, splat(((v273 & 268435455u32)) as u32)), v257);
																		(v287, v288, v289, v290, v291, v292) = (v303, v309, v317, v258, v259, v260);
																		break 'b54;
																	} else {
																		v319 = (((v261 as u64)) as *const u32).read_unaligned();
																		v320 = bsl_r(v251, splat(v319 as u32), v258);
																		v321 = v319;
																		v325 = 384u32.wrapping_add(4u32.wrapping_mul(v321.wrapping_mul(v252).wrapping_add(3u32)));
																		v326 = bsl_r(v251, splat(v325 as u32), v259);
																		v327 = v325;
																		v329 = v128.wrapping_add(((v327 as u64)));
																		(((v329 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v260))[last(&v251)] as u32));
																		v334 = bsl_r(v251, add_r(v260, splat(((v273 & 268435455u32)) as u32)), v260);
																		(v287, v288, v289, v290, v291, v292) = (v255, v256, v257, v320, v326, v334);
																		break 'b54;
																	}
																} else {
																	(v287, v288, v289, v290, v291, v292) = (v255, v256, v257, v258, v259, v260);
																	break 'b54;
																}
															}
														}
														v293 = bic_r(v251, v118);
														v294 = any(&v293);
														if v294 {
															v336 = v252.wrapping_add(1u32);
															if v294 {
																if ((v336 < v130)) {
																	(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260) = (v293, v336, v263, v269, v287, v288, v289, v290, v291, v292);
																	continue 'l49;
																} else {
																	(v277, v278) = (v292, v289);
																	break 'b48;
																}
															} else {
																(v277, v278) = (v292, v289);
																break 'b48;
															}
														} else {
															(v277, v278) = (v292, v289);
															break 'b48;
														}
													}
												} else {
													(v277, v278) = (splat(v213 as u32), splat(v218 as u32));
													break 'b48;
												}
											} else {
												(v277, v278) = (splat(v213 as u32), splat(v218 as u32));
												break 'b48;
											}
										}
										v279 = bic_r(v163, v118);
										v280 = any(&v279);
										if v280 {
											(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v277)[last(&v279)] as u32));
											(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
											(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v278)[last(&v279)] as u32));
											(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
											v352 = v248.wrapping_add(336u64);
											v353 = cat_w(v162, R([vdupq_n_u32(0); 1]));
											v354 = (((v352 as u64)) as *const u64).read_unaligned();
											(((v352 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v354 as u64), v353))[last(&v279)] as u64));
											v357 = v248.wrapping_add(328u64);
											v358 = cat_w(v160, R([vdupq_n_u32(0); 1]));
											v359 = (((v357 as u64)) as *const u64).read_unaligned();
											(((v357 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v359 as u64), v358))[last(&v279)] as u64));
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

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i866902a8d37881b1(cx: Cx) {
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
	i6224e8c41d845af5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i866e6db3f9cb7e78(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v24: u8;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		if ((0u32 < v13)) {
			(v18, v19, v20, v21) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				v24 = (((base_on(&v18, (v15.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v25 = (v24 as u32);
				v26 = i6cf552269021a0b9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v18, a0, a1, v25);
				v27 = i6cf552269021a0b9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v18, a2, a3, v25);
				v29 = ne64(v26, v27);
				v30 = and_r(v18, v29);
				v32 = bsl_r(v30, lt64s(v26, v27), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v19.wrapping_add(1u32);
					if v35 {
						if ((v44 < v13)) {
							(v18, v19, v20, v21) = (v34, v44, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v7, splat(if v11 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v1, v37);
	return bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v38);
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86be750261ca5052(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((cx.fp as u64).wrapping_add(24576), 144);
				i8b373e9e26a3b31b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v99, v50, v64, v67);
				v104 = fla((cx.fp as u64).wrapping_add(44544), 144);
				cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v99, 144);
				v107 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v99, v50, v111);
				v113 = v112.wrapping_add(352u64);
				(((v113 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v109, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v99)] as u64));
				v117 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v99) as u64 * 144)) as *const u32).read_unaligned();
				ie74f866316a18164(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v99, v112, v117);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86e0b3dc8e7a4f41(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	v2 = k;
	v22 = lda_u64(a0, v2);
	v24 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	v28 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	v29 = sub_r(v28, splat(1u32 as u32));
	v31 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	v32 = lda_u32(a1, v2);
	v34 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v35 = add_r(v34, splat(112u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v41 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v35), 1);
	v45 = lo::<1, 2>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = fla((cx.fp as u64).wrapping_add(18688), 280);
	v47 = add64(v46, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v50 = fla((cx.fp as u64).wrapping_add(27648), 280);
	cpy(at((cx.fp as u64).wrapping_add(27648).wrapping_add(40u64), iota(0), 280), at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), &v2, 240);
	{ let i = words1(iota(0)); stj_u64(v2, v22, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v24, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v29, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v31, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v32, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v45, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	return ;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872216a27d00f737(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

