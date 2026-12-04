//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i289b052b7f73d650(cx: Cx) {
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
	ia34afea61e1b6d10(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28ced362c77b410a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i530e555ce17a75ab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f469c7d0362712(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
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
		v15 = id687ab86a2f283ec(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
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

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28feffa05ea82b0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ie1f24dc5a8d74504(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = if8b0de5a2bdc1eed(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29163ae16167ebc8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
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
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = idd147416f2cf432b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = id1b1004dbcf8e8b4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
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
				if v60 {
					i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i023ab8015c8a44d4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2918e3187ff021f6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
				v12 = fla(cx.fp as u64 + 6400, 80);
				if v9 {
					ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11);
					v19 = fla(cx.fp as u64 + 18432, 80);
					cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
					break 'b6;
				} else {
					i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v5, v11);
					v23 = fla(cx.fp as u64 + 18432, 80);
					cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
					break 'b6;
				}
			}
			v26 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v12, a2, a3);
			v16 = v26;
			break 'b5;
		} else {
			v14 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i291ac48325f7a299(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: i32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v83: u64;
	let mut v87: u32;
	let mut v89: i32;
	let mut v93: u8;
	let mut v95: u32;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v101: u32;
	let mut v104: u32;
	let mut v105: bool;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40) = (a1, 0u64, v10, v10);
			'l3: loop {
				'b9: {
					v44 = (((a0.wrapping_add(((v37.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v49 = if any(&v3) { v48 } else { v38 };
					v51 = (((a2 < v44)) as i32);
					if ((((((((v51 & ((((v49 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v66 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v66 & 64u32)) != 0u32)) {
								v73 = if any(&v3) { v17 } else { v39 };
								v77 = v73;
								break 'b10;
							} else {
								v75 = if any(&v3) { v37 } else { v39 };
								v77 = v75;
								break 'b10;
							}
						}
						'b15: {
							v79 = v77.wrapping_add(((v49 as u32)));
							v83 = (((a0.wrapping_add(((v37.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v87 = (((a0.wrapping_add(((v37.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v89 = (((v83 != 0u64)) as i32);
							v93 = (((v89 & ((((a2 < v87)) as i32)))) as u8);
							v95 = v37.wrapping_add(((v83 as u32)));
							if ((((v93 as i32)) != (0i64 as i32))) {
								v99 = if any(&v3) { v95 } else { v40 };
								v103 = v99;
								break 'b15;
							} else {
								v101 = if any(&v3) { v79 } else { v40 };
								v103 = v101;
								break 'b15;
							}
						}
						v104 = if any(&v3) { v103 } else { v37 };
						v105 = any(&v3);
						if v105 {
							(v37, v38, v39, v40) = (v104, v49, v77, v103);
							continue 'l3;
						} else {
							(v59, v60) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						v70 = if any(&v3) { v37 } else { 0u32 };
						v71 = if any(&v3) { v44 } else { 0u32 };
						(v59, v60) = (v71, v70);
						break 'b9;
					}
				}
				v61 = any(&v3);
				if v61 {
					v109 = a2.wrapping_sub(v59);
					v111 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, splat64(a0 as u64), splat(v60.wrapping_add(40u32) as u32), splat(v109 as u32), splat(a3 as u32));
					v112 = bsl_w(v3, v111, splat64(0u64 as u64));
					v35 = v112;
					break 'b4;
				} else {
					v35 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = a2.wrapping_sub(v30);
			v33 = i095772b7d885e1a9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, splat(a1.wrapping_add(40u32) as u32), splat(v31 as u32), splat(a3 as u32));
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `by_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i291c699f5fb01fb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v62: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 0, 104);
			cpy(at((cx.fp as u64 + 0), iota(0), 104), l64(a0), &v0, 104);
			(v23, v24, v25, v26) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v23);
					if v27 {
						v35 = fla(cx.fp as u64 + 96, 104);
						v36 = ld_u32(((cx.fp as u64 + 96)) as *const u8, iota(0), 104);
						v38 = clt_r(v24, v36);
						v39 = and_r(v23, v38);
						v40 = any(&v39);
						if v40 {
							v43 = add64(v16, splat64(80u64 as u64));
							v46 = add64(v43, mul64(cat_w(v24, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v47 = lda_u32(v46, v39);
							v48 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a1, v47);
							v49 = lda_u32(v46, v39);
							v50 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a2, v49);
							v52 = ne64(v48, v50);
							v53 = and_r(v39, v52);
							v55 = bsl_r(v53, lt64s(v48, v50), v25);
							v56 = orr_r(v26, v53);
							v57 = bic_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v29, v30) = (v56, v55);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v0, v29);
				v33 = bsl_r(v31, clt_r(a1, a2), v30);
				v21 = v33;
				break 'b4;
			}
		} else {
			v19 = i7a5967751226e40e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i291e6db214b52dde(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v194: u64;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v216: u64;
	let mut v219: u64;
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
				v123 = cne_r(v90, splat(0u32 as u32));
				v124 = and_r(v119, v123);
				v125 = orr_r(v118, v124);
				v126 = bic_r(v119, v125);
				v127 = any(&v126);
				if v127 {
					'b14: {
						v130 = fla(cx.fp as u64 + 19968, 208);
						v131 = fla(cx.fp as u64 + 26624, 208);
						v132 = (l64(v71)[first(&v126)] as u64);
						v133 = (l64(v77)[first(&v126)] as u64);
						i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v48, v132, v133, true);
						v135 = fla(cx.fp as u64 + 75776, 208);
						cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v126, 208);
						cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v126, 208);
						v138 = fla(cx.fp as u64 + 33280, 64);
						v139 = add64(v71, splat64(4u64 as u64));
						v140 = lda_u32(v139, v126);
						v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v48, v140);
						v142 = fla(cx.fp as u64 + 20172, 208);
						v143 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
						v144 = fla(cx.fp as u64 + 35328, 64);
						v145 = (l64(v141)[first(&v126)] as u64);
						v147 = eq64(v141, splat64(v145 as u64));
						v148 = bic_r(v126, v147);
						v149 = any(&v148);
						if v149 {
							i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v141, v143);
							v153 = fla(cx.fp as u64 + 59392, 64);
							cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v126, 64);
							break 'b14;
						} else {
							i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v145, v143);
							v157 = fla(cx.fp as u64 + 59392, 64);
							cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v126, 64);
							break 'b14;
						}
					}
					'b17: {
						cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v126, 64);
						v161 = lda_u32(v139, v126);
						v162 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v48, v161);
						v163 = fla(cx.fp as u64 + 37632, 104);
						v165 = lda_u32(add64(v71, splat64(12u64 as u64)), v126);
						v166 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v48, v165);
						v167 = fla(cx.fp as u64 + 56320, 64);
						cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v126, 64);
						v169 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
						v171 = lda_u32(add64(v169, splat64(4u64 as u64)), v126);
						v172 = fla(cx.fp as u64 + 40960, 104);
						v173 = (l64(v166)[first(&v126)] as u64);
						v175 = eq64(v166, splat64(v173 as u64));
						v176 = bic_r(v126, v175);
						v177 = (l64(v130)[first(&v126)] as u64);
						v179 = eq64(v130, splat64(v177 as u64));
						v180 = bic_r(v126, v179);
						v181 = orr_r(v176, v180);
						v182 = any(&v181);
						if v182 {
							ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v166, v130, v171);
							v185 = fla(cx.fp as u64 + 81920, 104);
							cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v126, 104);
							break 'b17;
						} else {
							i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v173, v177, v171);
							v189 = fla(cx.fp as u64 + 81920, 104);
							cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v126, 104);
							break 'b17;
						}
					}
					'b20: {
						cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v126, 104);
						v193 = fla(cx.fp as u64 + 44288, 352);
						v194 = (l64(v138)[first(&v126)] as u64);
						v196 = eq64(v138, splat64(v194 as u64));
						v197 = bic_r(v126, v196);
						v198 = orr_r(v180, v197);
						v199 = (l64(v162)[first(&v126)] as u64);
						v201 = eq64(v162, splat64(v199 as u64));
						v202 = bic_r(v126, v201);
						v203 = orr_r(v198, v202);
						v204 = (l64(v163)[first(&v126)] as u64);
						v206 = eq64(v163, splat64(v204 as u64));
						v207 = bic_r(v126, v206);
						v208 = orr_r(v203, v207);
						v209 = any(&v208);
						if v209 {
							iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v130, v138, v162, v163);
							v212 = fla(cx.fp as u64 + 87552, 352);
							cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v126, 352);
							break 'b20;
						} else {
							ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v177, v194, v199, v204);
							v216 = (cx.fp as u64 + 87552);
							cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v216 as u64); 16], &v126, 352);
							break 'b20;
						}
					}
					v219 = (l64(v87)[first(&v126)] as u64);
					ic259d0b868353794(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v126, v193, v199, v219);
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
		i9187a5999379dee9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `packed_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i292464c27662e13e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i99ba1bb13c68c243(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i294e6bc8f4212d47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: u64;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v216: u64;
	let mut v218: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v228: u32;
	let mut v229: u32;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v238: R<1>;
	let mut v241: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v248: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v291: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v268: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v306: u32;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v281: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v327: R<1>;
	v14 = k;
	v60 = (l64(a3)[first(&v14)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v14, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 44032);
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v14, v74);
		v76 = bic_r(v14, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(16u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				v141 = lda_u32(add64(v89, splat64(0u64 as u64)), v137);
				v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v141);
				v144 = lda_u32(add64(v89, splat64(8u64 as u64)), v137);
				v145 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v144);
				v147 = lda_u32(add64(v89, splat64(12u64 as u64)), v137);
				v148 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v147);
				v150 = lda_u32(add64(v89, splat64(52u64 as u64)), v137);
				v151 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v150);
				v153 = lda_u32(add64(v89, splat64(4u64 as u64)), v137);
				v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v153);
				v156 = lda_u32(add64(v89, splat64(16u64 as u64)), v137);
				v157 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v156);
				v158 = add64(v154, splat64(324u64 as u64));
				v159 = lda_u32(v158, v137);
				v166 = lda_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v159, v108), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v137);
				v168 = cne_r(v166, splat(1610612737u32 as u32));
				v169 = and_r(v137, v168);
				v170 = orr_r(v136, v169);
				v171 = bic_r(v137, v170);
				v172 = any(&v171);
				if v172 {
					'b14: {
						v175 = lda_u32(v95, v171);
						v177 = lda_u32(add64(v95, splat64(12u64 as u64)), v171);
						v178 = lda_u32(v158, v171);
						v185 = lda_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v178, v108), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v171);
						v186 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v142, v185, v175);
						v187 = (words1(v175)[first(&v171)] as u32);
						v188 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v142, v151, v154, v108, v187);
						v189 = (words1(v177)[first(&v171)] as u32);
						v190 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v142, v151, v154, v108, v187, v189);
						v191 = fla(cx.fp as u64 + 22784, 48);
						v192 = add64(v89, splat64(56u64 as u64));
						v193 = lda_u32(v192, v171);
						v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v66, v193);
						v196 = lda_u32(add64(v89, splat64(60u64 as u64)), v171);
						v197 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v66, v196);
						v198 = fla(cx.fp as u64 + 24320, 48);
						v199 = (l64(v194)[first(&v171)] as u64);
						v201 = eq64(v194, splat64(v199 as u64));
						v202 = bic_r(v171, v201);
						v203 = (l64(v197)[first(&v171)] as u64);
						v205 = eq64(v197, splat64(v203 as u64));
						v206 = bic_r(v171, v205);
						v207 = orr_r(v202, v206);
						v208 = any(&v207);
						if v208 {
							v211 = (l64(v89)[first(&v171)] as u64);
							ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v211, v194, v197, 5u32, v189, 2u32);
							v213 = fla(cx.fp as u64 + 30208, 48);
							cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 30208), &v171, 48);
							break 'b14;
						} else {
							v216 = (l64(v89)[first(&v171)] as u64);
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v216, v199, v203, 5u32, v189, 2u32);
							v218 = (cx.fp as u64 + 30208);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v218 as u64); 16], &v171, 48);
							break 'b14;
						}
					}
					'b19: {
						cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 24320), &v171, 48);
						v223 = cne_r(v188, splat(4294967295u32 as u32));
						v224 = and_r(v171, v223);
						v225 = bic_r(v171, v223);
						v226 = any(&v224);
						if v226 {
							'b20: {
								v228 = (words1(v175)[first(&v224)] as u32);
								v229 = (words1(v177)[first(&v224)] as u32);
								v230 = i884ed138d57c8f01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v224, splat64(v66 as u64), v142, v145, v148, v151, v191, v154, v157, v108, v186, v190, v228, v229);
								v231 = i337235f1769f6ef0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v224, splat64(v66 as u64), v142, v145, v148, v151, v191, v154, v108, v186, v188);
								v232 = mul_r(splat(4u32 as u32), v230);
								v238 = lda_u32(add64(v157, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v232, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v224);
								v241 = add64(v231, sx64(v238));
								v243 = lt64s(v241, splat64((0i64 as i64) as u64));
								v244 = and_r(v224, v243);
								v245 = any(&v244);
								if v245 {
									v250 = lda_u32(v192, v244);
									v251 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v244, v66, v250);
									{ let a = l64(add64(v251, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v244); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
									v254 = add64(v105, splat64(360u64 as u64));
									sta_u32(v254, v244, splat(((2147483648u32 | 3u32)) as u32));
									v257 = orr_r(v170, v244);
									v260 = v257;
									break 'b20;
								} else {
									v260 = v170;
									break 'b20;
								}
							}
							v261 = bic_r(v224, v260);
							v262 = any(&v261);
							if v262 {
								v268 = add64(v157, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v232, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
								sta_u32(v268, v261, (lo::<1, 2>(v231)));
								v271 = eq64(v231, splat64((0i64 as i64) as u64));
								v272 = eq64(v241, splat64((0i64 as i64) as u64));
								v273 = and_r(v271, splat(1));
								v276 = ceq_r(v273, and_r(v272, splat(1)));
								v277 = and_r(v261, v276);
								v278 = any(&v277);
								if v278 {
									v281 = lda_u32(v158, v277);
									sta_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v281, v108), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v277, splat(1879048190u32 as u32));
									break 'b19;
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
					v248 = any(&v225);
					if v248 {
						'b29: {
							v291 = lda_u32(v158, v225);
							v298 = lda_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v291, v108), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v225);
							v300 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v298.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v301 = v300;
							v302 = and_r(v225, v301);
							v303 = any(&v302);
							if v303 {
								v306 = (words1(v175)[first(&v302)] as u32);
								v307 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v302, v142, v151, v154, v108, v306);
								v309 = bsl_r(v302, cne_r(v307, splat(4294967295u32 as u32)), v300);
								v312 = v309;
								break 'b29;
							} else {
								v312 = v300;
								break 'b29;
							}
						}
						v313 = v312;
						v314 = and_r(v225, v313);
						v315 = any(&v314);
						if v315 {
							v317 = and_r(v190, splat(2147483647u32 as u32));
							v318 = (words1(v175)[first(&v314)] as u32);
							v319 = (words1(v177)[first(&v314)] as u32);
							v320 = i884ed138d57c8f01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v314, splat64(v66 as u64), v142, v145, v148, v151, v191, v154, v157, v108, v186, v317, v318, v319);
							v322 = cne_r(v320, splat(4294967295u32 as u32));
							v323 = and_r(v314, v322);
							v324 = any(&v323);
							if v324 {
								v327 = lda_u32(v158, v323);
								sta_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v327, v108), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v323, splat(1879048191u32 as u32));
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
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i20ddc9656c63717f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i298282b34fe0aff4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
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
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v208: u32;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v204: R<1>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v243: u64;
	let mut v244: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v369: u64;
	let mut v370: R<2>;
	let mut v371: u64;
	let mut v374: u64;
	let mut v375: R<2>;
	let mut v376: u64;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v326: R<1>;
	let mut v328: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v358: R<1>;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v354: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 41984);
	{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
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
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v132);
				v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v135);
				v138 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v140 = (((v133.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v141 = 4u32.wrapping_add(v140);
				v142 = (((v81 as u64)) as *const u32).read_unaligned();
				(v145, v146, v147, v148, v149, v150, v151) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v152 = any(&v145);
						if v152 {
							v159 = clt_r(v146, splat(v138 as u32));
							v160 = and_r(v145, v159);
							v161 = any(&v160);
							if v161 {
								'b23: {
									v165 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v160, splat(v165 as u32), v147);
									v171 = bsl_r(v160, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v146), splat(3u32 as u32)))), v148);
									v174 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v160, v171), 1);
									v177 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v178 = and_r(v160, v177);
									v179 = bic_r(v160, v178);
									v180 = bic_r(v179, v126);
									v181 = any(&v180);
									if v181 {
										v184 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v180, splat64(v133 as u64), splat64(v136 as u64), v146, v142);
										v185 = v184;
										v186 = and_r(v180, v185);
										v187 = bic_r(v180, v185);
										v188 = and_r(v174, splat(268435455u32 as u32));
										v190 = bsl_r(v186, add_r(v149, v188), v149);
										v192 = bsl_r(v187, add_r(v150, v188), v150);
										v194 = bsl_r(v187, add_r(v151, splat(1u32 as u32)), v151);
										(v197, v198, v199) = (v190, v192, v194);
										break 'b23;
									} else {
										(v197, v198, v199) = (v149, v150, v151);
										break 'b23;
									}
								}
								v200 = bic_r(v160, v126);
								v201 = any(&v200);
								if v201 {
									v204 = bsl_r(v200, add_r(v146, splat(1u32 as u32)), v146);
									(v145, v146, v147, v148, v149, v150, v151) = (v200, v204, v166, v171, v197, v198, v199);
									continue 'l13;
								} else {
									(v154, v155, v156) = (v198, v197, v199);
									break 'b18;
								}
							} else {
								(v154, v155, v156) = (v150, v149, v151);
								break 'b18;
							}
						} else {
							(v154, v155, v156) = (v150, v149, v151);
							break 'b18;
						}
					}
					if v128 {
						'b28: {
							v208 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v208 != 0u32)) {
								v219 = 0u32;
								break 'b28;
							} else {
								v214 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v214);
								v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v219 = v217;
								break 'b28;
							}
						}
						v220 = v78.wrapping_add(28u64);
						v221 = (((v220 as u64)) as *const u32).read_unaligned();
						v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v221);
						v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v225 = 4u32.wrapping_mul(v141);
						v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v154))), R([vdupq_n_u32(0); 1])))[first(&v127)] as u64);
						v231 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 4u32, v230);
						v233 = splat(if ((!v231)) { u32::MAX } else { 0 });
						v234 = and_r(v127, v233);
						v235 = orr_r(v126, v234);
						v236 = bic_r(v127, v235);
						v237 = any(&v236);
						if v237 {
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v155))), R([vdupq_n_u32(0); 1])))[first(&v236)] as u64);
							v244 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v236, v89, 7u32, v243);
							v246 = splat(if ((!v244)) { u32::MAX } else { 0 });
							v247 = and_r(v236, v246);
							v248 = orr_r(v235, v247);
							v249 = bic_r(v236, v248);
							v250 = any(&v249);
							if v250 {
								v254 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v254);
								v256 = (((v220 as u64)) as *const u32).read_unaligned();
								v257 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v256);
								v259 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v260 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v259);
								(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v249, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v224 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32));
								'l33: loop {
									'b38: {
										v273 = any(&v263);
										if v273 {
											v279 = clt_r(v264, splat(v138 as u32));
											v280 = and_r(v263, v279);
											v281 = any(&v280);
											if v281 {
												'b45: {
													v284 = v136.wrapping_add(324u64);
													v285 = (((v284 as u64)) as *const u32).read_unaligned();
													v286 = bsl_r(v280, splat(v285 as u32), v265);
													v291 = bsl_r(v280, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, v264), splat(3u32 as u32)))), v266);
													v294 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v280, v291), 1);
													v297 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v298 = and_r(v280, v297);
													v299 = bic_r(v280, v298);
													v300 = bic_r(v299, v248);
													v301 = any(&v300);
													if v301 {
														'b46: {
															v304 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v300, splat64(v133 as u64), splat64(v136 as u64), v264, v142);
															v305 = v304;
															v306 = and_r(v300, v305);
															v307 = bic_r(v300, v305);
															v308 = any(&v306);
															if v308 {
																v320 = (((v284 as u64)) as *const u32).read_unaligned();
																v321 = bsl_r(v306, splat(v320 as u32), v267);
																v326 = bsl_r(v306, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v321, v264), splat(3u32 as u32)))), v268);
																v328 = add64(splat64(v136 as u64), cat_w(v326, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v326); stj_u32(v306, orr_r(splat(536870912u32 as u32), v269), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v333 = bsl_r(v306, add_r(v269, and_r(v294, splat(268435455u32 as u32))), v269);
																(v336, v337, v338) = (v321, v326, v333);
																break 'b46;
															} else {
																(v336, v337, v338) = (v267, v268, v269);
																break 'b46;
															}
														}
														v339 = any(&v307);
														if v339 {
															v341 = (((v284 as u64)) as *const u32).read_unaligned();
															v342 = bsl_r(v307, splat(v341 as u32), v270);
															v347 = bsl_r(v307, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v342, v264), splat(3u32 as u32)))), v271);
															v349 = add64(splat64(v136 as u64), cat_w(v347, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v347); stj_u32(v307, orr_r(splat(536870912u32 as u32), v272), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v354 = bsl_r(v307, add_r(v272, and_r(v294, splat(268435455u32 as u32))), v272);
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v342, v347, v354);
															break 'b45;
														} else {
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v270, v271, v272);
															break 'b45;
														}
													} else {
														(v311, v312, v313, v314, v315, v316) = (v267, v268, v269, v270, v271, v272);
														break 'b45;
													}
												}
												v317 = bic_r(v280, v248);
												v318 = any(&v317);
												if v318 {
													v358 = bsl_r(v317, add_r(v264, splat(1u32 as u32)), v264);
													(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v317, v358, v286, v291, v311, v312, v313, v314, v315, v316);
													continue 'l33;
												} else {
													(v275, v276) = (v316, v313);
													break 'b38;
												}
											} else {
												(v275, v276) = (v272, v269);
												break 'b38;
											}
										} else {
											(v275, v276) = (v272, v269);
											break 'b38;
										}
									}
									if v250 {
										(((v255.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v275)[last(&v249)] as u32));
										(((v255.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										(((v257.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v276)[last(&v249)] as u32));
										(((v257.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										v369 = v260.wrapping_add(336u64);
										v370 = cat_w(v156, R([vdupq_n_u32(0); 1]));
										v371 = (((v369 as u64)) as *const u64).read_unaligned();
										(((v369 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v371 as u64), v370))[last(&v249)] as u64));
										v374 = v260.wrapping_add(328u64);
										v375 = cat_w(v154, R([vdupq_n_u32(0); 1]));
										v376 = (((v374 as u64)) as *const u64).read_unaligned();
										(((v374 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v376 as u64), v375))[last(&v249)] as u64));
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

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f42563f8e02402(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v29: i64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: i64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v86: bool;
	let mut v81: u32;
	let mut v83: u32;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v94: u32;
	let mut v235: R<2>;
	let mut v233: R<2>;
	let mut v97: i64;
	let mut v101: i64;
	let mut v102: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: i64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v124: i64;
	let mut v129: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v237: R<2>;
	let mut v175: R<2>;
	let mut v179: u64;
	let mut v245: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v248: u64;
	let mut v249: R<2>;
	let mut v253: u64;
	let mut v254: R<2>;
	let mut v258: u64;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v264: u64;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v276: u64;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v282: u64;
	let mut v283: R<2>;
	let mut v287: u64;
	let mut v288: R<1>;
	let mut v292: u64;
	let mut v293: R<1>;
	let mut v297: u64;
	let mut v298: R<2>;
	let mut v302: u64;
	let mut v303: R<2>;
	let mut v307: u64;
	let mut v308: R<2>;
	let mut v312: u64;
	let mut v191: R<2>;
	let mut v195: u64;
	let mut v316: u32;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: u64;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v220: bool;
	let mut v218: bool;
	let mut v221: bool;
	let mut v223: u32;
	'b4: {
		v4 = k;
		v29 = 0i64;
		v34 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v41 = fla(cx.fp as u64 + 12800, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 12808, 88);
		v44 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v44 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 12816, 88);
		v47 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v47, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v49 = add64(v41, splat64(40u64 as u64));
		v50 = (cx.fp as u64 + 20992);
		(((v50 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v53 = (cx.fp as u64 + 21000);
		(((v53 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v55 = (cx.fp as u64 + 21504);
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v55 as u64) as *mut u8, 16); }
		v57 = (cx.fp as u64 + 15616);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v57 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v57 as u64); 16], &v4, 16);
		v60 = add64(v41, splat64(56u64 as u64));
		(((v50 as u64)) as *mut u64).write_unaligned(0u64);
		(((v53 as u64)) as *mut i64).write_unaligned(v44);
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v55 as u64) as *mut u8, 16); }
		v64 = (cx.fp as u64 + 16128);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v64 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v64 as u64); 16], &v4, 16);
		v67 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v69 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v71 = fla(cx.fp as u64 + 12884, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(v36 as u32), |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < v36)) {
			(v75, v76, v77, v78, v79) = (0u32, splat64(v29 as u64), splat64(v29 as u64), splat64(v29 as u64), false);
			'l3: loop {
				'b9: {
					v81 = v38.wrapping_add(v75.wrapping_mul(v40));
					v83 = v36.wrapping_sub(v75.wrapping_mul(128u32));
					if ((128u32 < v83)) {
						v94 = 128u32;
						break 'b9;
					} else {
						v94 = v83;
						break 'b9;
					}
				}
				'b15: {
					v97 = (((v34.wrapping_add(((v81 as u64))) as u64)) as *const i64).read_unaligned();
					v101 = (((v34.wrapping_add(((v81.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v102 = (cx.fp as u64 + 18176);
					v106 = (((v34.wrapping_add(((v81.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v102 as u64)) as *mut u64).write_unaligned(v106);
					v108 = (cx.fp as u64 + 18184);
					v112 = (((v34.wrapping_add(((v81.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v108 as u64)) as *mut i64).write_unaligned(v112);
					v114 = (cx.fp as u64 + 18688);
					v118 = (((v34.wrapping_add(((v81.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v118);
					v120 = (cx.fp as u64 + 18696);
					v124 = (((v34.wrapping_add(((v81.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v120 as u64)) as *mut i64).write_unaligned(v124);
					v129 = (((v34.wrapping_add(((v81.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v132 = v34.wrapping_add(((v81.wrapping_add(48u32) as u64)));
					v133 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
					(((v132 as u64)) as *mut u64).write_unaligned((l64(v133)[last(&v4)] as u64));
					v137 = v34.wrapping_add(((v81.wrapping_add(60u32) as u64)));
					v138 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
					(((v137 as u64)) as *mut u32).write_unaligned((words1(v138)[last(&v4)] as u32));
					v140 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
					v142 = lt64s(splat64(v97 as u64), v140);
					v143 = and_r(v4, v142);
					v144 = bic_r(v4, v142);
					v145 = bsl_w(v143, splat64(v97 as u64), v76);
					v146 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
					v147 = bsl_w(v144, v146, v145);
					{ let i = words1(iota(0)); stj_u64(v4, v147, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v149 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
					v151 = lt64s(v149, splat64(v101 as u64));
					v152 = and_r(v4, v151);
					v153 = bic_r(v4, v151);
					v154 = bsl_w(v152, splat64(v101 as u64), v77);
					v155 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
					v156 = bsl_w(v153, v155, v154);
					{ let i = words1(iota(0)); stj_u64(v4, v156, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v158 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
					v160 = lt64s(v158, splat64(v97 as u64));
					v161 = and_r(v4, v160);
					v162 = bic_r(v4, v160);
					v163 = bsl_w(v161, splat64(v97 as u64), v78);
					v164 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
					v165 = bsl_w(v162, v164, v163);
					{ let i = words1(iota(0)); stj_u64(v4, v165, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v167 = fla(cx.fp as u64 + 19456, 16);
					v168 = (l64(v49)[first(&v4)] as u64);
					v170 = eq64(v49, splat64(v168 as u64));
					v171 = bic_r(v4, v170);
					v172 = any(&v171);
					if v172 {
						iaa0c83e6a1b9bb3d(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v49, splat64(v102 as u64));
						v175 = fla(cx.fp as u64 + 22528, 16);
						cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 22528), &v4, 16);
						break 'b15;
					} else {
						i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v168, v102);
						v179 = (cx.fp as u64 + 22528);
						cpy(at((cx.fp as u64 + 19456), iota(0), 16), [(v179 as u64); 16], &v4, 16);
						break 'b15;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19456), iota(0), 16), &v4, 16);
					v183 = fla(cx.fp as u64 + 19968, 16);
					v184 = (l64(v60)[first(&v4)] as u64);
					v186 = eq64(v60, splat64(v184 as u64));
					v187 = bic_r(v4, v186);
					v188 = any(&v187);
					if v188 {
						i98d4623904159fd1(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v60, splat64(v114 as u64));
						v191 = fla(cx.fp as u64 + 22528, 16);
						cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 22528), &v4, 16);
						break 'b21;
					} else {
						iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v184, v114);
						v195 = (cx.fp as u64 + 22528);
						cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v195 as u64); 16], &v4, 16);
						break 'b21;
					}
				}
				'b25: {
					cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 19968), iota(0), 16), &v4, 16);
					v199 = (v129 & 65535u32);
					v200 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u32(v4, add_r(v200, splat(v199 as u32)), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v203 = (v94 as u64);
					v204 = (v101 as u64);
					v207 = (v204.wrapping_sub(((v97 as u64))).leading_zeros() as u64);
					v211 = v203.wrapping_mul(((64u32.wrapping_sub(((v207 as u32))) as u64)));
					v212 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v4, add64(v212, splat64(v211 as u64)), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					if v79 {
						v220 = v79;
						break 'b25;
					} else {
						v218 = (v129.wrapping_shr(16u32 as u32) != 0u32);
						v220 = v218;
						break 'b25;
					}
				}
				v221 = any(&v4);
				if v221 {
					v223 = v75.wrapping_add(1u32);
					if v221 {
						if ((v223.wrapping_mul(128u32) < v36)) {
							(v75, v76, v77, v78, v79) = (v223, v147, v156, v165, v220);
							continue 'l3;
						} else {
							v86 = v220;
							break 'b4;
						}
					} else {
						v86 = v220;
						break 'b4;
					}
				} else {
					v86 = v220;
					break 'b4;
				}
			}
		} else {
			v86 = false;
			break 'b4;
		}
	}
	'b10: {
		v87 = fla(cx.fp as u64 + 12824, 88);
		v88 = (v36 == 0u32);
		if v88 {
			v235 = splat64((0i64 as i64) as u64);
			break 'b10;
		} else {
			v233 = ic8bc620d87aeaeea(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, splat(0u32 as u32));
			v235 = v233;
			break 'b10;
		}
	}
	'b16: {
		{ let i = words1(iota(0)); stj_u64(v4, v235, |j| (((cx.fp as u64 + 12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v237 = fla(cx.fp as u64 + 12832, 88);
		if v88 {
			v245 = splat64((0i64 as i64) as u64);
			break 'b16;
		} else {
			v240 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
			v242 = ic8bc620d87aeaeea(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, splat(v36.wrapping_sub(1u32) as u32));
			v243 = ia90ab351844bcc15(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v240, v242, splat(v36 as u32));
			v245 = v243;
			break 'b16;
		}
	}
	'b22: {
		{ let i = words1(iota(0)); stj_u64(v4, v245, |j| (((cx.fp as u64 + 12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v248 = v34.wrapping_add(((a2 as u64)));
		v249 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
		(((v248 as u64)) as *mut i64).write_unaligned((l64(v249)[last(&v4)] as i64));
		v253 = v34.wrapping_add(((a2.wrapping_add(8u32) as u64)));
		v254 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		(((v253 as u64)) as *mut i64).write_unaligned((l64(v254)[last(&v4)] as i64));
		v258 = v34.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v259 = fla(cx.fp as u64 + 12840, 88);
		v260 = ld_u64(((cx.fp as u64 + 12840)) as *const u8, iota(0), 88);
		(((v258 as u64)) as *mut u64).write_unaligned((l64(v260)[last(&v4)] as u64));
		v264 = v34.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v265 = fla(cx.fp as u64 + 12848, 88);
		v266 = ld_u64(((cx.fp as u64 + 12848)) as *const u8, iota(0), 88);
		(((v264 as u64)) as *mut i64).write_unaligned((l64(v266)[last(&v4)] as i64));
		v270 = v34.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v271 = fla(cx.fp as u64 + 12856, 88);
		v272 = ld_u64(((cx.fp as u64 + 12856)) as *const u8, iota(0), 88);
		(((v270 as u64)) as *mut u64).write_unaligned((l64(v272)[last(&v4)] as u64));
		v276 = v34.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v277 = fla(cx.fp as u64 + 12864, 88);
		v278 = ld_u64(((cx.fp as u64 + 12864)) as *const u8, iota(0), 88);
		(((v276 as u64)) as *mut i64).write_unaligned((l64(v278)[last(&v4)] as i64));
		v282 = v34.wrapping_add(((a2.wrapping_add(48u32) as u64)));
		v283 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
		(((v282 as u64)) as *mut u64).write_unaligned((l64(v283)[last(&v4)] as u64));
		v287 = v34.wrapping_add(((a2.wrapping_add(56u32) as u64)));
		v288 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
		(((v287 as u64)) as *mut u32).write_unaligned((words1(v288)[last(&v4)] as u32));
		v292 = v34.wrapping_add(((a2.wrapping_add(60u32) as u64)));
		v293 = ld_u32(((cx.fp as u64 + 12884)) as *const u8, iota(0), 88);
		(((v292 as u64)) as *mut u32).write_unaligned((words1(v293)[last(&v4)] as u32));
		v297 = v34.wrapping_add(((a2.wrapping_add(64u32) as u64)));
		v298 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
		(((v297 as u64)) as *mut i64).write_unaligned((l64(v298)[last(&v4)] as i64));
		v302 = v34.wrapping_add(((a2.wrapping_add(72u32) as u64)));
		v303 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
		(((v302 as u64)) as *mut i64).write_unaligned((l64(v303)[last(&v4)] as i64));
		v307 = v34.wrapping_add(((a2.wrapping_add(80u32) as u64)));
		v308 = ld_u64(((cx.fp as u64 + 12832)) as *const u8, iota(0), 88);
		(((v307 as u64)) as *mut i64).write_unaligned((l64(v308)[last(&v4)] as i64));
		v312 = v34.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v86 {
			v316 = 1u32;
			break 'b22;
		} else {
			v316 = 0u32;
			break 'b22;
		}
	}
	(((v312 as u64)) as *mut u32).write_unaligned(v316);
	return ;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a961ac37fc3cc81(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla(cx.fp as u64 + 7936, 352);
			v18 = fla(cx.fp as u64 + 19200, 352);
			ia60bf708d1b15692(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = fla(cx.fp as u64 + 60928, 352);
			cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v0, 352);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v0, 352);
			v23 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v34, a0, v13, v28, 2u32);
							v39 = eq64(v38, splat64(a3 as u64));
							v40 = v39;
							v41 = and_r(v34, v40);
							v42 = any(&v41);
							if v42 {
								v45 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v41, a0, v13, v28, 3u32);
								v47 = bsl_r(v41, eq64(v45, splat64(a4 as u64)), v39);
								v50 = v47;
								break 'b11;
							} else {
								v50 = v39;
								break 'b11;
							}
						}
						v51 = v50;
						v52 = and_r(v34, v51);
						v54 = bsl_r(v52, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v56 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v34, v17);
							v57 = bsl_r(v34, v56, v28);
							(v27, v28, v29) = (v34, v57, v54);
							continue 'l4;
						} else {
							v25 = v54;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2abc86d9182b134b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i41031936e6bdbd1e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i04fb4cc9a5669929(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae579d8d2ad615c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v12: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	v1 = k;
	v9 = 0u32;
	v12 = R([vdupq_n_u32(0); 1]);
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 0u32, 4u32);
	v22 = (v21 as u32);
	v23 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 4u32, 4u32);
	v24 = (v23 as u32);
	v26 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
	v27 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = lo::<1, 2>(v27);
	v30 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, add_r(v26, splat(4u32 as u32)), 4u32);
	v31 = lo::<1, 2>(v30);
	(v33, v34, v35) = (v1, v28, v31);
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, splat64(a0 as u64), splat(v24 as u32), mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<1, 2>(v52)), a4);
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, v31);
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, mul_r(splat(8u32 as u32), v34), 4u32);
				v67 = bsl_r(v40, ceq_r((lo::<1, 2>(v64)), a4), v38);
				v70 = v67;
				break 'b9;
			} else {
				v70 = v38;
				break 'b9;
			}
		}
		'b12: {
			v71 = v70;
			v72 = and_r(v1, v71);
			v73 = any(&v72);
			if v73 {
				v77 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v72, a0, v24, add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)), 4u32);
				v78 = lo::<1, 2>(v77);
				(v81, v82) = (v72, v78);
				break 'b12;
			} else {
				(v81, v82) = (v12, splat(v9 as u32));
				break 'b12;
			}
		}
		v83 = bic_r(v1, v81);
		return bsl_r(v83, splat(0u32 as u32), v82);
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b15e531daa9f3c1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v13: i64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: bool;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v73: u32;
	let mut v75: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u32;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: u32;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	v15 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v18 = (cx.fp as u64 + 7424);
	v19 = (cx.fp as u64 + 9984);
	ia5cfdcd4edfabdca(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v15);
	v21 = (cx.fp as u64 + 27136);
	{ let f = [(v21 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v19 as u64) as *mut u8, 80); }
	{ let f = [(v19 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v18 as u64) as *mut u8, 80); }
	(v25, v26, v27, v28, v29, v30, v31) = (v2, a1, 0u32, v9, splat64(v13 as u64), splat(v9 as u32), v10);
	'l1: loop {
		'b6: {
			v32 = (cx.fp as u64 + 7472);
			v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
			v34 = (cx.fp as u64 + 7468);
			v35 = (((base_on(&v25, (v34 as u64)) as u64)) as *const u32).read_unaligned();
			v36 = v33.wrapping_sub(v35);
			v37 = i08c537deb3d1bd5d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v25, v18);
			v38 = v36.wrapping_add(v37);
			v39 = (v26 < v38);
			v40 = v27.wrapping_add(1u32);
			v43 = splat(if ((v39 | ((v40 == v17)))) { u32::MAX } else { 0 });
			v44 = and_r(v25, v43);
			v45 = any(&v44);
			if v45 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned((((v26 >= v36)) as u8));
					v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v49 {
						v59 = (cx.fp as u64 + 7440);
						v60 = (((v59 as u64)) as *const u64).read_unaligned();
						v61 = (((v59 as u64)) as *const u64).read_unaligned();
						v63 = (((v61.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v64 = if any(&v44) { v63 } else { v28 };
						v67 = i291ac48325f7a299(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v44, v60, 0u32, v64.wrapping_add(v26).wrapping_sub(v36), 1u32, 0u64);
						v69 = bsl_w(v44, v67, v29);
						v71 = bsl_r(v44, (lo::<1, 2>(v69)), v30);
						(v77, v78, v79) = (v71, v64, v69);
						break 'b7;
					} else {
						v73 = (((v34 as u64)) as *const u32).read_unaligned();
						v75 = bsl_r(v44, splat(v73.wrapping_add(v26) as u32), v30);
						(v77, v78, v79) = (v75, v28, v29);
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words1(v77)[last(&v44)] as u32));
				v81 = (cx.fp as u64 + 15872);
				{ let f = [(v18 as u64); 16]; core::ptr::copy(f[first(&v44)] as *const u8, (v81 as u64) as *mut u8, 80); }
				v83 = orr_r(v31, v44);
				(v52, v53, v54, v55) = (v83, v78, v79, v77);
				break 'b6;
			} else {
				(v52, v53, v54, v55) = (v31, v28, v29, v30);
				break 'b6;
			}
		}
		'b10: {
			v56 = bic_r(v25, v52);
			v57 = any(&v56);
			if v57 {
				v86 = if any(&v56) { v26.wrapping_sub(v38) } else { v26 };
				v87 = (cx.fp as u64 + 7476);
				v88 = (((v87 as u64)) as *const u32).read_unaligned();
				v89 = (cx.fp as u64 + 13312);
				i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v56, a0, splat(v88 as u32));
				v91 = fla(cx.fp as u64 + 27136, 80);
				{ let f = at((cx.fp as u64 + 27136), iota(0), 80); core::ptr::copy(f[first(&v56)] as *const u8, (v89 as u64) as *mut u8, 80); }
				{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v56)] as *const u8, (v18 as u64) as *mut u8, 80); }
				v96 = v86;
				break 'b10;
			} else {
				v96 = v26;
				break 'b10;
			}
		}
		if v57 {
			v98 = if any(&v56) { v40 } else { v27 };
			if v57 {
				(v25, v26, v27, v28, v29, v30, v31) = (v56, v96, v98, v53, v54, v55, v52);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b618aa4b2947936(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		icd359ed62ce37fd5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2be9d6e888dc633b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ib99e5254f8c8e2b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

