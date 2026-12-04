//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibebb6bfaa3126378(cx: Cx) {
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
	i5d6cf7f726cab475(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `stats_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibeee391b0d8f9f1d(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v60: R<1>;
	let mut v70: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: R<2>;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = fla(cx.fp as u64 + 6912, 280);
	v23 = add64(v22, splat64(40u64 as u64));
	v24 = fla(cx.fp as u64 + 16128, 240);
	i26bac63310e2fd54(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
	v26 = fla(cx.fp as u64 + 50176, 240);
	cpy(at((cx.fp as u64 + 16128), iota(0), 240), at((cx.fp as u64 + 50176), iota(0), 240), &v4, 240);
	cpy(at((cx.fp as u64 + 6912).wrapping_add(40u64), iota(0), 280), at((cx.fp as u64 + 16128), iota(0), 240), &v4, 240);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v30 as u32)) as u32), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6916, 280);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v35 as u32)) as u32), |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 6920, 280);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v40 as u32)) as u32), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6924, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(v21 as u32), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 6928, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64 + 6928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 6932, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64 + 6932)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = add64(v22, splat64(24u64 as u64));
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			if ((v50 == 0u32)) {
				v60 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = ld_u32(((cx.fp as u64 + 6912).wrapping_add((v53 as u64))) as *const u8, iota(0), 280);
				v65 = add_r(add_r(v63, splat(40u32 as u32)), splat(0u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v65), 1);
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words1(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v70, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64 + 6912).wrapping_add(24u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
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
		v57 = fla(cx.fp as u64 + 24064, 280);
		cpy(at((cx.fp as u64 + 24064), iota(0), 280), at((cx.fp as u64 + 6912), iota(0), 280), &v4, 280);
		return ;
	}
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibef2f339f000c9e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i090d7bed47581029(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf0d2cc8e240571a(cx: Cx) {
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
	ibb156d1a75460b3a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf1386fd0f2e818b(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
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

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf16893f2ff5baef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v199: u32;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v210: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v195: R<1>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v216: u32;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v275: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v358: u64;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v363: u64;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v309: u32;
	let mut v310: R<1>;
	let mut v315: R<1>;
	let mut v317: R<2>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v328: bool;
	let mut v347: R<1>;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v343: R<1>;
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
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v132 = 4u32.wrapping_add(v131);
			v133 = (((v80 as u64)) as *const u32).read_unaligned();
			(v136, v137, v138, v139, v140, v141, v142) = (v110, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v143 = any(&v136);
					if v143 {
						v150 = clt_r(v137, splat(v129 as u32));
						v151 = and_r(v136, v150);
						v152 = any(&v151);
						if v152 {
							'b21: {
								v156 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v151, splat(v156 as u32), v138);
								v162 = bsl_r(v151, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v157, v137), splat(3u32 as u32)))), v139);
								v165 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v151, v162), 1);
								v168 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
								v169 = and_r(v151, v168);
								v170 = bic_r(v151, v169);
								v171 = bic_r(v170, v109);
								v172 = any(&v171);
								if v172 {
									v175 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v171, splat64(v124 as u64), splat64(v127 as u64), v137, v133);
									v176 = v175;
									v177 = and_r(v171, v176);
									v178 = bic_r(v171, v176);
									v179 = and_r(v165, splat(268435455u32 as u32));
									v181 = bsl_r(v177, add_r(v140, v179), v140);
									v183 = bsl_r(v178, add_r(v141, v179), v141);
									v185 = bsl_r(v178, add_r(v142, splat(1u32 as u32)), v142);
									(v188, v189, v190) = (v181, v183, v185);
									break 'b21;
								} else {
									(v188, v189, v190) = (v140, v141, v142);
									break 'b21;
								}
							}
							v191 = bic_r(v151, v109);
							v192 = any(&v191);
							if v192 {
								v195 = bsl_r(v191, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137, v138, v139, v140, v141, v142) = (v191, v195, v157, v162, v188, v189, v190);
								continue 'l11;
							} else {
								(v145, v146, v147) = (v189, v188, v190);
								break 'b16;
							}
						} else {
							(v145, v146, v147) = (v141, v140, v142);
							break 'b16;
						}
					} else {
						(v145, v146, v147) = (v141, v140, v142);
						break 'b16;
					}
				}
				if v111 {
					'b26: {
						v199 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v199 != 0u32)) {
							v210 = 0u32;
							break 'b26;
						} else {
							v205 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v205);
							v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v210 = v208;
							break 'b26;
						}
					}
					v211 = v77.wrapping_add(28u64);
					v212 = (((v211 as u64)) as *const u32).read_unaligned();
					v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v212);
					v215 = (((v213.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v216 = 4u32.wrapping_mul(v132);
					v221 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v88, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v216 as u32), add_r(splat(v210 as u32), v145))), R([vdupq_n_u32(0); 1])));
					v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
					v224 = and_r(v110, v223);
					v225 = orr_r(v109, v224);
					v226 = bic_r(v110, v225);
					v227 = any(&v226);
					if v227 {
						v233 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v226, v88, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v216 as u32), add_r(splat(v215 as u32), v146))), R([vdupq_n_u32(0); 1])));
						v235 = ceq_r(v233, R([vdupq_n_u32(0); 1]));
						v236 = and_r(v226, v235);
						v237 = orr_r(v225, v236);
						v238 = bic_r(v226, v237);
						v239 = any(&v238);
						if v239 {
							v243 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v243);
							v245 = (((v211 as u64)) as *const u32).read_unaligned();
							v246 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v245);
							v248 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v248);
							(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v238, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v215 as u32), splat(v43 as u32), splat(v43 as u32), splat(v210 as u32));
							'l31: loop {
								'b36: {
									v262 = any(&v252);
									if v262 {
										v268 = clt_r(v253, splat(v129 as u32));
										v269 = and_r(v252, v268);
										v270 = any(&v269);
										if v270 {
											'b43: {
												v273 = v127.wrapping_add(324u64);
												v274 = (((v273 as u64)) as *const u32).read_unaligned();
												v275 = bsl_r(v269, splat(v274 as u32), v254);
												v280 = bsl_r(v269, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v275, v253), splat(3u32 as u32)))), v255);
												v283 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v269, v280), 1);
												v286 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v283.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
												v287 = and_r(v269, v286);
												v288 = bic_r(v269, v287);
												v289 = bic_r(v288, v237);
												v290 = any(&v289);
												if v290 {
													'b44: {
														v293 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v289, splat64(v124 as u64), splat64(v127 as u64), v253, v133);
														v294 = v293;
														v295 = and_r(v289, v294);
														v296 = bic_r(v289, v294);
														v297 = any(&v295);
														if v297 {
															v309 = (((v273 as u64)) as *const u32).read_unaligned();
															v310 = bsl_r(v295, splat(v309 as u32), v256);
															v315 = bsl_r(v295, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v310, v253), splat(3u32 as u32)))), v257);
															v317 = add64(splat64(v127 as u64), cat_w(v315, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v315); stj_u32(v295, orr_r(splat(268435456u32 as u32), v258), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v322 = bsl_r(v295, add_r(v258, and_r(v283, splat(268435455u32 as u32))), v258);
															(v325, v326, v327) = (v310, v315, v322);
															break 'b44;
														} else {
															(v325, v326, v327) = (v256, v257, v258);
															break 'b44;
														}
													}
													v328 = any(&v296);
													if v328 {
														v330 = (((v273 as u64)) as *const u32).read_unaligned();
														v331 = bsl_r(v296, splat(v330 as u32), v259);
														v336 = bsl_r(v296, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v331, v253), splat(3u32 as u32)))), v260);
														v338 = add64(splat64(v127 as u64), cat_w(v336, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v336); stj_u32(v296, orr_r(splat(268435456u32 as u32), v261), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v343 = bsl_r(v296, add_r(v261, and_r(v283, splat(268435455u32 as u32))), v261);
														(v300, v301, v302, v303, v304, v305) = (v325, v326, v327, v331, v336, v343);
														break 'b43;
													} else {
														(v300, v301, v302, v303, v304, v305) = (v325, v326, v327, v259, v260, v261);
														break 'b43;
													}
												} else {
													(v300, v301, v302, v303, v304, v305) = (v256, v257, v258, v259, v260, v261);
													break 'b43;
												}
											}
											v306 = bic_r(v269, v237);
											v307 = any(&v306);
											if v307 {
												v347 = bsl_r(v306, add_r(v253, splat(1u32 as u32)), v253);
												(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v306, v347, v275, v280, v300, v301, v302, v303, v304, v305);
												continue 'l31;
											} else {
												(v264, v265) = (v305, v302);
												break 'b36;
											}
										} else {
											(v264, v265) = (v261, v258);
											break 'b36;
										}
									} else {
										(v264, v265) = (v261, v258);
										break 'b36;
									}
								}
								if v239 {
									(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v264)[last(&v238)] as u32));
									(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v265)[last(&v238)] as u32));
									(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									v358 = v249.wrapping_add(336u64);
									v359 = cat_w(v147, R([vdupq_n_u32(0); 1]));
									v360 = (((v358 as u64)) as *const u64).read_unaligned();
									(((v358 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v360 as u64), v359))[last(&v238)] as u64));
									v363 = v249.wrapping_add(328u64);
									v364 = cat_w(v145, R([vdupq_n_u32(0); 1]));
									v365 = (((v363 as u64)) as *const u64).read_unaligned();
									(((v363 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v365 as u64), v364))[last(&v238)] as u64));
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
	}
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf2c3c1a4b20636b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v4 = add64(a1, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a1, v15);
	v17 = lda_u64(a0, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v4, v23);
	v31 = lda_u64(v6, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 3328), iota(0), 16), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpy(at((cx.fp as u64 + 1024), iota(0), 16), at((cx.fp as u64 + 4096), iota(0), 16), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf4dfd6669d5545f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf7721c08824cbe4(cx: Cx) {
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
	if32254d55225ad72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf79e7cec734dec5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v47: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (((v14.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, splat(v16 as u32));
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i41b58f88f7c1bbc8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a1, a2, v19);
					v36 = ib781d73966044e85(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf7f357e7acf2b7a(cx: Cx) {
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
	let mut v56: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: u64;
	let mut v131: u32;
	let mut v132: bool;
	let mut v146: R<1>;
	let mut v143: u32;
	let mut v144: bool;
	let mut v137: u32;
	let mut v138: bool;
	let mut v147: bool;
	let mut v155: R<1>;
	let mut v151: u32;
	let mut v153: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v163: u32;
	let mut v157: i32;
	let mut v159: R<1>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v263: u32;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v274: R<2>;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v482: R<2>;
	let mut v483: u64;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v492: R<2>;
	let mut v493: u64;
	let mut v497: u64;
	let mut v499: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: u64;
	let mut v510: u32;
	let mut v513: u32;
	let mut v294: R<1>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v516: u32;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: u64;
	let mut v541: u64;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: bool;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: u32;
	let mut v545: R<2>;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v567: R<1>;
	let mut v569: R<2>;
	let mut v570: u32;
	let mut v667: R<2>;
	let mut v668: u64;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: u32;
	let mut v675: u64;
	let mut v676: u64;
	let mut v678: R<2>;
	let mut v679: u64;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v451: u32;
	let mut v452: u32;
	let mut v453: u32;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v369: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v578: R<1>;
	let mut v581: R<2>;
	let mut v584: R<1>;
	let mut v587: R<2>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v424: u32;
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v408: R<2>;
	let mut v412: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v415: u32;
	let mut v416: u32;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: u64;
	let mut v624: R<2>;
	let mut v625: u64;
	let mut v626: R<2>;
	let mut v419: u64;
	let mut v420: u32;
	let mut v422: u32;
	let mut v600: u32;
	let mut v605: u32;
	let mut v607: u64;
	let mut v611: u32;
	let mut v613: u64;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v628: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v639: bool;
	let mut v435: u32;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v649: R<2>;
	let mut v650: u64;
	let mut v651: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: u64;
	let mut v661: u64;
	let mut v662: u32;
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
		v46 = (cx.tg as u64 + 528);
		v47 = 0u32;
		v56 = 0u64;
		v58 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v68 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v64 >= v68)) {
				return;
			} else {
				v73 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v78 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v73 >= v78)) {
					return;
				} else {
					v82 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v87 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v82 >= v87)) {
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
	v92 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v95 = (cx.fp as u64 + 16896);
	v96 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v98 = (cx.fp as u64 + 71168);
	{ let f = [(v98 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v96 as u64) as *mut u8, 176); }
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v95 as u64) as *mut u8, 176); }
	v101 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v18, v16, v92);
	if ((v101 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v105 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v18, v16, v101);
			v109 = v14.wrapping_add((((v101.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v112 = v15.wrapping_add(((v101.wrapping_mul(v60) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = v17.wrapping_add(v118);
			v120 = v18.wrapping_add(v118);
			v121 = v92.wrapping_sub(v105);
			v123 = ceq_r(v93, splat(0u32 as u32));
			v124 = any(&v123);
			if v124 {
				'b17: {
					v126 = v45.wrapping_add(0u64);
					v131 = (((v119.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = (v121 >= v131);
					if v132 {
						v146 = splat(if v132 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v143 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v144 = (v143 != 0u32);
							if v144 {
								v155 = splat(if v144 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v151 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v153 = bsl_r(v123, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), splat(if v144 { u32::MAX } else { 0 }));
								v155 = v153;
								break 'b24;
							}
						}
						v157 = (words1(and_r(v155, splat(1)))[first(&v123)] as i32);
						v159 = bsl_r(v123, splat(if ((v157 != 0)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v146 = v159;
						break 'b17;
					}
				}
				'b27: {
					v147 = (words1(v146)[first(&v123)] != 0);
					if v147 {
						v163 = 1u32;
						break 'b27;
					} else {
						v163 = 0u32;
						break 'b27;
					}
				}
				(((v126 as u64)) as *mut u32).write_unaligned(v163);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v137 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v138 = (v137 != 0u32);
		if v138 {
			return;
		} else {
			'b28: {
				v167 = fla(cx.fp as u64 + 29184, 208);
				v168 = fla(cx.fp as u64 + 35840, 208);
				i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v109, v112, true);
				v170 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v12, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v12, 208);
				v173 = fla(cx.fp as u64 + 42496, 64);
				v174 = v109.wrapping_add(4u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v175);
				v177 = fla(cx.fp as u64 + 29388, 208);
				v178 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v179 = (((cx.fp as u64 + 29388).wrapping_add(first(&v12) as u64 * 208)) as *const u32).read_unaligned();
				v180 = fla(cx.fp as u64 + 44544, 64);
				v182 = splat(if ((v176 == v176)) { u32::MAX } else { 0 });
				v183 = bic_r(v12, v182);
				v184 = any(&v183);
				if v184 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, splat64(v176 as u64), splat(v179 as u32));
					v187 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v12, 64);
					break 'b28;
				} else {
					i52579fc71ee38056(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v176, v179);
					v191 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v12, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v12, 64);
				v195 = (((v174 as u64)) as *const u32).read_unaligned();
				v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v195);
				v197 = fla(cx.fp as u64 + 46848, 104);
				v199 = (((v109.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v200 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v199);
				v201 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v12, 64);
				v203 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v204 = (((cx.fp as u64 + 54272).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v206 = (((v204.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v207 = fla(cx.fp as u64 + 50176, 104);
				v209 = splat(if ((v200 == v200)) { u32::MAX } else { 0 });
				v210 = bic_r(v12, v209);
				v211 = (l64(v167)[first(&v12)] as u64);
				v213 = eq64(v167, splat64(v211 as u64));
				v214 = bic_r(v12, v213);
				v215 = orr_r(v210, v214);
				v216 = any(&v215);
				if v216 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, splat64(v200 as u64), v167, splat(v206 as u32));
					v219 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v12, 104);
					break 'b31;
				} else {
					iaaa3b598193ab762(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v200, v211, v206);
					v223 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v12, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v12, 104);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v12, 64);
				v228 = fla(cx.fp as u64 + 59904, 64);
				cpy(at((cx.fp as u64 + 59904), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v12, 64);
				v230 = ld_u64(((cx.fp as u64 + 59904)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 59904).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v233 = (((v231.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v236, v237, v238, v239, v240, v241, v242) = (0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
					'l34: loop {
						'b49: {
							v243 = add_r(splat(v236 as u32), v93);
							v245 = clt_r(v243, splat(v233 as u32));
							v246 = bic_r(v12, v245);
							v247 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v248 = fla(cx.fp as u64 + 54324, 64);
							v249 = ld_u32(((cx.fp as u64 + 54324)) as *const u8, iota(0), 64);
							v250 = mul_r(splat(4u32 as u32), v243);
							v254 = lda_u32(add64(v247, cat_w(add_r(v249, v250), R([vdupq_n_u32(0); 1]))), v245);
							v256 = bsl_r(v246, splat(0u32 as u32), bsl_r(v245, v254, v237));
							v257 = fla(cx.fp as u64 + 58880, 8);
							v258 = and_r(v93, splat(7));
							v259 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-3))));
							v260 = v94.checked_div(8u32).unwrap_or(0);
							if ((v260 <= 1u32)) {
								v271 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
								(v276, v277, v278) = (v256, 1u32, v238);
								'l40: loop {
									v279 = { let v = words1(v276); let l = words1(splat(v277 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v280 = iota(cx.lid0 % 32);
									v282 = cge_r(v280, splat(v277 as u32));
									v283 = bic_r(v12, v282);
									v285 = bsl_r(v283, v276, bsl_r(v282, v279, v278));
									v287 = cge_r(v258, splat(v277 as u32));
									v289 = bsl_r(v287, add_r(v276, v285), v276);
									v290 = v277.wrapping_shl(1u32 as u32);
									if ((v290 < 8u32)) {
										(v276, v277, v278) = (v289, v290, v285);
										continue 'l40;
									} else {
										v294 = { let v = words1(v289); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v294; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
										v296 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v289, v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v299 = fla(cx.fp as u64 + 61700, 8);
										v300 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
										v301 = (((cx.fp as u64 + 61952).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v301 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v303 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v12, 8);
										(v306, v307, v308, v309) = (v285, v239, v240, v241);
										break 'b49;
									}
								}
							} else {
								v274 = fla(cx.fp as u64 + 61952, 4);
								(v316, v317, v318) = (v256, 1u32, v239);
								'l41: loop {
									v319 = { let v = words1(v316); let l = words1(splat(v317 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v320 = iota(cx.lid0 % 32);
									v322 = cge_r(v320, splat(v317 as u32));
									v323 = bic_r(v12, v322);
									v325 = bsl_r(v323, v316, bsl_r(v322, v319, v318));
									v327 = cge_r(v258, splat(v317 as u32));
									v329 = bsl_r(v327, add_r(v316, v325), v316);
									v330 = v317.wrapping_shl(1u32 as u32);
									if ((v330 < 8u32)) {
										(v316, v317, v318) = (v329, v330, v325);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v329; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
											v336 = ceq_r(v258, splat(7u32 as u32));
											v337 = any(&v336);
											if v337 {
												v341 = add64(splat64(v45 as u64), mul64(cat_w(v259, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(v259); stj_u32(v336, v342, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v260 <= 8u32)) {
												v350 = clt_r(v258, splat(v260 as u32));
												v351 = bic_r(v12, v350);
												v355 = ld_u32(base_on(&v350, 0u64.wrapping_add((v45 as u64))), ix_on(v350, v258), 4);
												v357 = bsl_r(v351, splat(0u32 as u32), bsl_r(v350, v355, v240));
												(v367, v368, v369) = (v357, 1u32, v241);
												'l70: loop {
													v370 = { let v = words1(v367); let l = words1(splat(v368 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v372 = cge_r(v320, splat(v368 as u32));
													v373 = bic_r(v12, v372);
													v375 = bsl_r(v373, v367, bsl_r(v372, v370, v369));
													v377 = cge_r(v258, splat(v368 as u32));
													v379 = bsl_r(v377, add_r(v367, v375), v367);
													v380 = v368.wrapping_shl(1u32 as u32);
													if ((v380 < 8u32)) {
														(v367, v368, v369) = (v379, v380, v375);
														continue 'l70;
													} else {
														v384 = fla(cx.fp as u64 + 61696, 8);
														v385 = sub_r(v379, v357);
														v387 = { let v = words1(v385); let l = words1(and_r(v259, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v388 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v387, v388), v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v392 = fla(cx.fp as u64 + 61700, 8);
														v393 = { let v = words1(v379); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v393, |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v360, v361) = (v357, v375);
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v124 {
														'b84: {
															if v124 {
																if ((0u32 < v260)) {
																	(v415, v416) = (0u32, 0u32);
																	'l87: loop {
																		v419 = v45.wrapping_add((((v415 as u64)).wrapping_mul(4u64)));
																		v420 = (((v419 as u64)) as *const u32).read_unaligned();
																		(((v419 as u64)) as *mut u32).write_unaligned(v416);
																		v422 = v416.wrapping_add(v420);
																		if v124 {
																			v435 = v415.wrapping_add(1u32);
																			if v124 {
																				if ((v435 < v260)) {
																					(v415, v416) = (v435, v422);
																					continue 'l87;
																				} else {
																					v424 = v422;
																					break 'b84;
																				}
																			} else {
																				v424 = v422;
																				break 'b84;
																			}
																		} else {
																			v424 = v422;
																			break 'b84;
																		}
																	}
																} else {
																	v424 = 0u32;
																	break 'b84;
																}
															} else {
																v424 = 0u32;
																break 'b84;
															}
														}
														(((v45.wrapping_add((((v260 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v424);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v399 = fla(cx.fp as u64 + 61696, 8);
												v403 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v259, 4);
												v404 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v403, v404), v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v408 = fla(cx.fp as u64 + 61700, 8);
												v412 = (((v45.wrapping_add((((v260 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v412 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v360, v361) = (v240, v241);
												break 'b81;
											}
										}
										v363 = fla(cx.fp as u64 + 61696, 8);
										v364 = fla(cx.fp as u64 + 62976, 8);
										cpy(at((cx.fp as u64 + 62976), iota(0), 8), at((cx.fp as u64 + 61696), iota(0), 8), &v12, 8);
										(v306, v307, v308, v309) = (v238, v325, v360, v361);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v310 = fla(cx.fp as u64 + 62976, 8);
							v311 = fla(cx.fp as u64 + 59136, 8);
							cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 62976), iota(0), 8), &v12, 8);
							cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v12, 8);
							v314 = any(&v245);
							if v314 {
								'b67: {
									v444 = cne_r(v256, splat(0u32 as u32));
									v445 = and_r(v245, v444);
									v446 = any(&v445);
									if v446 {
										v456 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
										v457 = fla(cx.fp as u64 + 54328, 64);
										v458 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
										v459 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
										sta_u32(add64(v456, cat_w(add_r(v458, mul_r(splat(4u32 as u32), add_r(splat(v242 as u32), v459))), R([vdupq_n_u32(0); 1]))), v445, v243);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v468 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v469 = fla(cx.fp as u64 + 54296, 64);
								v470 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
								v473 = add64(v468, cat_w(add_r(v470, v250), R([vdupq_n_u32(0); 1])));
								v474 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
								sta_u32(v473, v245, sub_r(add_r(add_r(splat(v242 as u32), v474), v256), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v449 = fla(cx.fp as u64 + 58884, 8);
						v450 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
						v451 = (((cx.fp as u64 + 58884).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
						v452 = v242.wrapping_add(v451);
						v453 = v236.wrapping_add(v94);
						if ((v453 < v233)) {
							(v236, v237, v238, v239, v240, v241, v242) = (v453, v256, v306, v307, v308, v309, v452);
							continue 'l34;
						} else {
							v263 = v452;
							break 'b35;
						}
					}
				} else {
					v263 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v265 = cne_r(v93, splat(0u32 as u32));
				v266 = bic_r(v12, v265);
				v267 = any(&v266);
				if v267 {
					v482 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v483 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
					v484 = fla(cx.fp as u64 + 54328, 64);
					v485 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
					v486 = (((cx.fp as u64 + 54328).wrapping_add(first(&v266) as u64 * 64)) as *const u32).read_unaligned();
					(((v483.wrapping_add(((v486.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *mut u32).write_unaligned(v233);
					v492 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v493 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
					(((v493.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v263);
					v497 = (((v196.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v499 = i1899f3445df6aa08(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v266, v196, v120, 1u32, ((v497 as u32)), v263);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v12, 64);
				v503 = fla(cx.fp as u64 + 56320, 104);
				cpy(at((cx.fp as u64 + 56320), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v12, 104);
				v505 = fla(cx.fp as u64 + 63488, 64);
				cpy(at((cx.fp as u64 + 63488), iota(0), 64), at((cx.fp as u64 + 54272), iota(0), 64), &v12, 64);
				v507 = ld_u64(((cx.fp as u64 + 63488)) as *const u8, iota(0), 64);
				v508 = (((cx.fp as u64 + 63488).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v510 = (((v508.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v513 = v510.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v513)) {
					(v516, v517, v518, v519, v520, v521) = (0u32, splat64(v56 as u64), splat(v47 as u32), splat(v47 as u32), splat64(v56 as u64), 0u64);
					'l52: loop {
						v522 = add_r(splat(v516 as u32), v93);
						v524 = clt_r(v522, splat(v513 as u32));
						v525 = bic_r(v12, v524);
						v526 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
						v527 = fla(cx.fp as u64 + 56332, 104);
						v528 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
						v529 = mul_r(splat(8u32 as u32), v522);
						v533 = lda_u64(add64(v526, cat_w(add_r(v528, v529), R([vdupq_n_u32(0); 1]))), v524);
						v535 = bsl_w(v525, splat64(0u64 as u64), bsl_w(v524, v533, v517));
						v536 = fla(cx.fp as u64 + 61696, 16);
						v537 = and_r(v93, splat(7));
						v538 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-3))));
						v539 = v94.checked_div(8u32).unwrap_or(0);
						(v545, v546, v547, v548) = (v535, 1u32, v518, v519);
						'l57: loop {
							v549 = lo::<1, 2>(v545);
							v550 = { let v = words1(v549); let l = words1(splat(v546 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v551 = iota(cx.lid0 % 32);
							v553 = cge_r(v551, splat(v546 as u32));
							v554 = bic_r(v12, v553);
							v556 = bsl_r(v554, v549, bsl_r(v553, v550, v547));
							v558 = lo::<1, 2>(shr64(v545, (32u64 as u32) % 64));
							v559 = { let v = words1(v558); let l = words1(splat(v546 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v561 = bsl_r(v554, v558, bsl_r(v553, v559, v548));
							v563 = shl64(cat_w(v561, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v565 = orr_r(v563, cat_w(v556, R([vdupq_n_u32(0); 1])));
							v567 = cge_r(v537, splat(v546 as u32));
							v569 = bsl_w(v567, add64(v545, v565), v545);
							v570 = v546.wrapping_shl(1u32 as u32);
							if ((v570 < 8u32)) {
								(v545, v546, v547, v548) = (v569, v570, v556, v561);
								continue 'l57;
							} else {
								'b80: {
									v575 = ceq_r(v537, splat(7u32 as u32));
									v576 = any(&v575);
									if v576 {
										v578 = mul_r(splat(2u32 as u32), v538);
										v581 = add64(splat64(v46 as u64), mul64(cat_w(v578, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v578); stj_u32(v575, (lo::<1, 2>(v569)), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v584 = add_r(v578, splat(1u32 as u32));
										v587 = add64(splat64(v46 as u64), mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v584); stj_u32(v575, (lo::<1, 2>(shr64(v569, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v539)) {
										(v596, v597, v598, v599) = (0u32, v520, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v600 = 2u32.wrapping_mul(v596);
											v605 = (((v46.wrapping_add((((v600.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v607 = ((v605 as u64)).wrapping_shl(32u64 as u32);
											v611 = (((v46.wrapping_add((((v600 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v613 = (v607 | ((v611 as u64)));
											v615 = clt_r(splat(v596 as u32), v538);
											v616 = bic_r(v12, v615);
											v618 = bsl_w(v616, splat64(0u64 as u64), bsl_w(v615, splat64(v613 as u64), v597));
											v619 = add64(v598, v618);
											v620 = v599.wrapping_add(v613);
											v621 = v596.wrapping_add(1u32);
											if ((v621 < v539)) {
												(v596, v597, v598, v599) = (v621, v618, v619, v620);
												continue 'l88;
											} else {
												(v624, v625, v626) = (v619, v620, v618);
												break 'b89;
											}
										}
									} else {
										(v624, v625, v626) = (splat64(0u64 as u64), 0u64, v520);
										break 'b89;
									}
								}
								'b98: {
									v628 = fla(cx.fp as u64 + 66048, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v624, v569), v535), |j| (((cx.fp as u64 + 66048)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v632 = fla(cx.fp as u64 + 66056, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v625 as u64), |j| (((cx.fp as u64 + 66056)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v634 = fla(cx.fp as u64 + 66560, 16);
									cpy(at((cx.fp as u64 + 66560), iota(0), 16), at((cx.fp as u64 + 66048), iota(0), 16), &v12, 16);
									v636 = fla(cx.fp as u64 + 62208, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v12, 16);
									cpy(at((cx.fp as u64 + 61696), iota(0), 16), at((cx.fp as u64 + 62208), iota(0), 16), &v12, 16);
									v639 = any(&v524);
									if v639 {
										v645 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
										v646 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
										v649 = add64(v645, cat_w(add_r(v646, v529), R([vdupq_n_u32(0); 1])));
										v650 = (v521 as u64);
										v651 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 16);
										sta_u64(v649, v524, add64(splat64(v650 as u64), v651));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v656 = fla(cx.fp as u64 + 61704, 16);
								v657 = ld_u64(((cx.fp as u64 + 61704)) as *const u8, iota(0), 16);
								v658 = (((cx.fp as u64 + 61704).wrapping_add(first(&v12) as u64 * 16)) as *const u64).read_unaligned();
								v661 = ((((v521 as u64)).wrapping_add(v658)) as u64);
								v662 = v516.wrapping_add(v94);
								if ((v662 < v513)) {
									(v516, v517, v518, v519, v520, v521) = (v662, v535, v556, v561, v626, v661);
									continue 'l52;
								} else {
									v541 = v661;
									break 'b53;
								}
							}
						}
					}
				} else {
					v541 = 0u64;
					break 'b53;
				}
			}
			if v267 {
				v667 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
				v668 = (((cx.fp as u64 + 56320).wrapping_add(first(&v266) as u64 * 104)) as *const u64).read_unaligned();
				v669 = fla(cx.fp as u64 + 56332, 104);
				v670 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
				v671 = (((cx.fp as u64 + 56332).wrapping_add(first(&v266) as u64 * 104)) as *const u32).read_unaligned();
				v675 = v668.wrapping_add(((v671.wrapping_add(8u32.wrapping_mul(v513)) as u64)));
				v676 = (v541 as u64);
				(((v675 as u64)) as *mut u64).write_unaligned(v676);
				v678 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v679 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
				(((v679.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v676);
				return;
			} else {
				return;
			}
		}
	}
}

/// `probe_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf83b3efdbaf51e8(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v124: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v158: bool;
	let mut v306: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v190: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v171: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v204: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v248: R<1>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v216: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	'b4: {
		v0 = k;
		v2 = R([vdupq_n_u32(0); 1]);
		v25 = 0u32;
		v26 = (l64(a0)[first(&v0)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = any(&v29);
		if v30 {
			(v37, v38, v39, v40, v41, v42) = (v0, v2, splat(v25 as u32), splat(v25 as u32), splat(v25 as u32), splat(v25 as u32));
			'l3: loop {
				(v44, v45, v46) = (v37, v38, v39);
				'l5: loop {
					'b10: {
						v47 = any(&v44);
						if v47 {
							v53 = lda_u32(add64(a0, splat64(316u64 as u64)), v44);
							v54 = ceq_r(v53, splat(3u32 as u32));
							v55 = v54;
							v56 = and_r(v44, v55);
							v57 = add64(a0, splat64(324u64 as u64));
							v58 = lda_u32(v57, v56);
							v61 = and_r(v54, cne_r(v58, splat(0u32 as u32)));
							v62 = and_r(v44, v61);
							v63 = any(&v62);
							if v63 {
								'b15: {
									v66 = lda_u32(v57, v62);
									v67 = sub_r(v66, splat(1u32 as u32));
									v68 = add64(a0, splat64(184u64 as u64));
									v70 = lda_u32(add64(v68, splat64(44u64 as u64)), v62);
									v71 = add_r(v70, v67);
									v72 = lda_u64(v68, v62);
									v74 = lda_u64(add64(a0, splat64(344u64 as u64)), v62);
									v80 = lda_u32(add64(v72, add64(v74, cat_w(mul_r(splat(4u32 as u32), v67), R([vdupq_n_u32(0); 1])))), v62);
									sta_u32(v57, v62, v80);
									v83 = lda_u32(add64(a0, splat64(300u64 as u64)), v62);
									v84 = ia0565c3b2149330f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v62, a0, v68, v71, v83);
									v86 = cne_r(v84, splat((0i64 as i32) as u32));
									v87 = and_r(v62, v86);
									v88 = bic_r(v62, v87);
									v89 = bic_r(v88, v45);
									v90 = any(&v89);
									if v90 {
										v94 = lda_u32(add64(a0, splat64(304u64 as u64)), v89);
										v96 = lda_u32(add64(a0, splat64(308u64 as u64)), v89);
										v97 = i7795454dd9655afe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v89, a0, v94, v96, v68, v71);
										v98 = v97;
										v99 = and_r(v89, v98);
										v100 = bsl_r(v99, v71, v46);
										v101 = orr_r(v45, v99);
										(v104, v105) = (v101, v100);
										break 'b15;
									} else {
										(v104, v105) = (v45, v46);
										break 'b15;
									}
								}
								v106 = bic_r(v62, v104);
								(v44, v45, v46) = (v106, v104, v105);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v49 = bic_r(v37, v45);
						v50 = any(&v49);
						if v50 {
							(v118, v119, v120, v121, v122, v123) = (v49, v40, v41, v42, v45, v46);
							'l16: loop {
								'b24: {
									v124 = any(&v118);
									if v124 {
										v129 = add64(a0, splat64(324u64 as u64));
										v130 = lda_u32(v129, v118);
										v131 = add64(a0, splat64(328u64 as u64));
										v132 = lda_u32(v131, v118);
										v134 = clt_r(v130, v132);
										v135 = and_r(v118, v134);
										v136 = any(&v135);
										if v136 {
											'b29: {
												v139 = add64(a0, splat64(316u64 as u64));
												v140 = lda_u32(v139, v135);
												v142 = ceq_r(v140, splat(1u32 as u32));
												v143 = and_r(v135, v142);
												v144 = bic_r(v135, v142);
												v145 = any(&v143);
												if v145 {
													v149 = lda_u64(add64(a0, splat64(184u64 as u64)), v143);
													v151 = lda_u32(add64(a0, splat64(320u64 as u64)), v143);
													v152 = lda_u32(v129, v143);
													v153 = i131407c22659f3bd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, v149, 0u32, v151, v152);
													v154 = bsl_r(v143, v153, v119);
													v157 = v154;
													break 'b29;
												} else {
													v157 = v119;
													break 'b29;
												}
											}
											'b36: {
												v158 = any(&v144);
												if v158 {
													'b37: {
														v160 = lda_u32(v139, v144);
														v162 = ceq_r(v160, splat(4u32 as u32));
														v163 = and_r(v144, v162);
														v164 = bic_r(v144, v162);
														v165 = any(&v163);
														if v165 {
															v190 = lda_u32(v129, v163);
															v192 = lda_u64(add64(a0, splat64(184u64 as u64)), v163);
															v194 = lda_u32(add64(a0, splat64(336u64 as u64)), v163);
															v199 = lda_u32(add64(v192, cat_w(add_r(v194, mul_r(splat(4u32 as u32), v190)), R([vdupq_n_u32(0); 1]))), v163);
															v200 = bsl_r(v163, v199, v120);
															v203 = v200;
															break 'b37;
														} else {
															v203 = v120;
															break 'b37;
														}
													}
													'b47: {
														v204 = any(&v164);
														if v204 {
															'b49: {
																v206 = lda_u32(v139, v164);
																v208 = ceq_r(v206, splat(5u32 as u32));
																v209 = and_r(v164, v208);
																v210 = bic_r(v164, v208);
																v211 = any(&v209);
																if v211 {
																	v218 = add64(a0, splat64(184u64 as u64));
																	v220 = lda_u32(add64(v218, splat64(44u64 as u64)), v209);
																	v222 = lda_u64(add64(v218, splat64(32u64 as u64)), v209);
																	v224 = lda_u32(add64(a0, splat64(336u64 as u64)), v209);
																	v226 = add64(v222, cat_w(v224, R([vdupq_n_u32(0); 1])));
																	v227 = lda_u32(v129, v209);
																	v228 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v209, v226, v227);
																	v231 = bsl_r(v209, add_r(v220, (lo::<1, 2>(v228))), v121);
																	v234 = v231;
																	break 'b49;
																} else {
																	v234 = v121;
																	break 'b49;
																}
															}
															v235 = lda_u32(v129, v210);
															v236 = bsl_r(v210, v235, v234);
															v237 = bsl_r(v164, v236, v203);
															(v214, v215) = (v237, v236);
															break 'b47;
														} else {
															(v214, v215) = (v203, v121);
															break 'b47;
														}
													}
													v216 = bsl_r(v144, v214, v157);
													(v168, v169, v170) = (v216, v214, v215);
													break 'b36;
												} else {
													(v168, v169, v170) = (v157, v120, v121);
													break 'b36;
												}
											}
											'b44: {
												v171 = lda_u32(v129, v135);
												sta_u32(v129, v135, add_r(v171, splat(1u32 as u32)));
												v174 = add64(a0, splat64(184u64 as u64));
												v176 = lda_u32(add64(v174, splat64(44u64 as u64)), v135);
												v177 = clt_r(v168, v176);
												v178 = v177;
												v179 = bic_r(v135, v178);
												v181 = lda_u32(add64(v174, splat64(48u64 as u64)), v179);
												v184 = orr_r(v177, cge_r(v168, v181));
												v185 = and_r(v135, v184);
												v186 = bic_r(v135, v185);
												v187 = bic_r(v186, v122);
												v188 = any(&v187);
												if v188 {
													'b48: {
														v239 = lda_u32(v139, v187);
														v240 = ceq_r(v239, splat(0u32 as u32));
														v241 = v240;
														v242 = and_r(v187, v241);
														v243 = any(&v242);
														if v243 {
															v251 = lda_u32(add64(a0, splat64(332u64 as u64)), v242);
															v252 = ia0565c3b2149330f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v242, a0, v174, v168, v251);
															v254 = bsl_r(v242, cne_r(v252, splat((0i64 as i32) as u32)), v240);
															v257 = v254;
															break 'b48;
														} else {
															v257 = v240;
															break 'b48;
														}
													}
													'b52: {
														v258 = v257;
														v259 = and_r(v187, v258);
														v260 = any(&v259);
														if v260 {
															v262 = lda_u32(v131, v259);
															sta_u32(v129, v259, v262);
															v264 = orr_r(v185, v259);
															v267 = v264;
															break 'b52;
														} else {
															v267 = v185;
															break 'b52;
														}
													}
													v268 = bic_r(v187, v267);
													v269 = bic_r(v268, v122);
													v270 = any(&v269);
													if v270 {
														v273 = lda_u32(add64(a0, splat64(300u64 as u64)), v269);
														v274 = ia0565c3b2149330f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v174, v168, v273);
														v276 = cne_r(v274, splat((0i64 as i32) as u32));
														v277 = and_r(v269, v276);
														v278 = orr_r(v267, v277);
														v279 = bic_r(v269, v278);
														v280 = bic_r(v279, v122);
														v281 = any(&v280);
														if v281 {
															v285 = lda_u32(add64(a0, splat64(304u64 as u64)), v280);
															v287 = lda_u32(add64(a0, splat64(308u64 as u64)), v280);
															v288 = i7795454dd9655afe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v280, a0, v285, v287, v174, v168);
															v289 = v288;
															v290 = and_r(v280, v289);
															v291 = bsl_r(v290, v168, v123);
															v292 = orr_r(v122, v290);
															(v246, v247) = (v292, v291);
															break 'b44;
														} else {
															(v246, v247) = (v122, v123);
															break 'b44;
														}
													} else {
														(v246, v247) = (v122, v123);
														break 'b44;
													}
												} else {
													(v246, v247) = (v122, v123);
													break 'b44;
												}
											}
											v248 = bic_r(v135, v246);
											(v118, v119, v120, v121, v122, v123) = (v248, v168, v169, v170, v246, v247);
											continue 'l16;
										} else {
											break 'b24;
										}
									} else {
										break 'b24;
									}
								}
								v126 = bic_r(v49, v122);
								v127 = any(&v126);
								if v127 {
									v295 = add64(a0, splat64(312u64 as u64));
									v296 = lda_u32(v295, v126);
									v298 = ceq_r(v296, splat(4294967295u32 as u32));
									v299 = and_r(v126, v298);
									v300 = bsl_r(v299, splat(4294967295u32 as u32), v123);
									v301 = orr_r(v122, v299);
									v302 = bic_r(v126, v301);
									v303 = any(&v302);
									if v303 {
										v306 = lda_u32(v295, v302);
										i0a1e20d087fb329d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v302, a0, v306);
										(v110, v111, v112, v113, v114) = (v301, v300, v119, v120, v121);
										break 'b17;
									} else {
										(v110, v111, v112, v113, v114) = (v301, v300, v119, v120, v121);
										break 'b17;
									}
								} else {
									(v110, v111, v112, v113, v114) = (v122, v123, v119, v120, v121);
									break 'b17;
								}
							}
						} else {
							(v110, v111, v112, v113, v114) = (v45, v46, v40, v41, v42);
							break 'b17;
						}
					}
					v115 = bic_r(v37, v110);
					v116 = any(&v115);
					if v116 {
						(v37, v38, v39, v40, v41, v42) = (v115, v110, v111, v112, v113, v114);
						continue 'l3;
					} else {
						v35 = v111;
						break 'b4;
					}
				}
			}
		} else {
			v33 = icea6e3f94a3d529e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v26);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf8da59207cf7ce5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v167 = icf784aa5dda0eb28(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i55ec1b4c8cf795ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfae45c222d288eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v17 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])));
			v18 = lda_u32(v17, v0);
			v19 = ceq_r(v18, splat(6u32 as u32));
			v22 = orr_r(v19, ceq_r(v18, splat(8u32 as u32)));
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				v30 = lda_u32(v17, v23);
				v32 = ceq_r(v30, splat(4u32 as u32));
				v33 = bic_r(v23, v32);
				v35 = ceq_r(v30, splat(7u32 as u32));
				v36 = bic_r(v33, v35);
				v38 = ceq_r(v30, splat(8u32 as u32));
				v39 = bic_r(v36, v38);
				v43 = bsl_r(v23, bsl_r(v33, bsl_r(v36, bsl_r(v39, v30, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
				v28 = v43;
				break 'b5;
			} else {
				v28 = splat(5u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i40409016b43e81e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfbca435a49c6f0c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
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

/// `phase_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfd7f7143136e73a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = i5ec3809ea4152468(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i9c67590cc808a019(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	{ let i = words1(v89); stj_u32(v2, bsl_r(v93, splat(4294967295u32 as u32), v36), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfe45352177ef7f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v20 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v1, v20), 1);
		v24 = ifa3944691c4f05c9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
		v26 = ceq_r(v24, splat(4294967295u32 as u32));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add_r(a8, splat(8u32 as u32));
			v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v27, v30), 1);
			v34 = i3804ebe29818d823(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v27, a0, v23, v24, v33);
			v35 = bsl_w(v27, v34, splat64((0i64 as i64) as u64));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v38;
}

