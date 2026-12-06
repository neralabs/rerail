//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida2fdd89e1586fe9(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	v0 = k;
	v13 = (((a0 as u64)) as *const u64).read_unaligned();
	v15 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v19 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v22 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v19), 1);
	v25 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v28 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v25), 1);
	v30 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v22));
	v33 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v30), 1);
	v35 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v28));
	v38 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v35), 1);
	v39 = sub_r(v38, v33);
	v41 = sub_r(sub_r(v28, v22), v39);
	v42 = sub_r(v22, v33);
	v43 = fla((cx.fp as u64).wrapping_add(3072), 24);
	{ let i = words1(iota(0)); stj_u32(v0, v22, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v42, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	return ;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida41139fd218e46f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v74: R<1>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(180u64 as u64));
			v20 = lda_u32(v19, v2);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v2, v22);
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((cx.fp as u64).wrapping_add(8960), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((cx.fp as u64).wrapping_add(40704), 368);
					v34 = fla((cx.fp as u64).wrapping_add(52480), 368);
					v35 = (l64(a0)[first(&v24) & 15] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v24, a0, v32);
						v43 = fla((cx.fp as u64).wrapping_add(94208), 368);
						cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					} else {
						ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v24, v35, v32);
						v47 = fla((cx.fp as u64).wrapping_add(94208), 368);
						cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52480), &v24, 368);
				v51 = fla((cx.fp as u64).wrapping_add(41008), 368);
				{ let i = words1(iota(0)); stj_u32(v24, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(41008)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v53 = fla((cx.fp as u64).wrapping_add(40984), 368);
				{ let i = words1(iota(0)); stj_u64(v24, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(40984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v55 = fla((cx.fp as u64).wrapping_add(40968), 368);
				{ let i = words1(iota(0)); stj_u64(v24, a1, |j| (((cx.fp as u64).wrapping_add(40968)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v57 = fla((cx.fp as u64).wrapping_add(40976), 368);
				{ let i = words1(iota(0)); stj_u64(v24, a2, |j| (((cx.fp as u64).wrapping_add(40976)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v59 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(64512), (cx.fp as u64).wrapping_add(40704), &v24, 368);
				v61 = fla((cx.fp as u64).wrapping_add(20736), 368);
				cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v24, 368);
				cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v24, 368);
				v64 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v24, v31);
				(v66, v67, v68, v69, v70) = (v24, v64, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v71 = any(&v66);
						if v71 {
							v77 = cne_r(v67, splat(4294967295u32 as u32));
							v78 = and_r(v66, v77);
							v79 = any(&v78);
							if v79 {
								'b17: {
									v82 = lda_u32(v19, v78);
									v83 = i144a040a8436897a(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v82, v67);
									v84 = fla((cx.fp as u64).wrapping_add(40192), 80);
									v85 = (l64(a0)[first(&v78) & 15] as u64);
									v87 = eq64(a0, splat64(v85 as u64));
									v88 = bic_r(v78, v87);
									v89 = any(&v88);
									if v89 {
										i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v83);
										v93 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b17;
									} else {
										i087d32066042467e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v85, v83);
										v97 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b17;
									}
								}
								'b20: {
									v100 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v84, v67, splat(2u32 as u32));
									v101 = lda_u32(v19, v78);
									v102 = i144a040a8436897a(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v101, v67);
									if v89 {
										i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v102);
										v105 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b20;
									} else {
										i087d32066042467e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v85, v102);
										v109 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b20;
									}
								}
								'b23: {
									v112 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v84, v67, splat(3u32 as u32));
									v113 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
									v114 = v113;
									v115 = and_r(v78, v114);
									v116 = any(&v115);
									if v116 {
										v118 = lt64s(a4, v100);
										v119 = eq64(a4, v100);
										v124 = bsl_r(v115, ceq_r(orr_r(v118, and_r(v119, lt64s(a5, v112))), R([vdupq_n_u32(0); 1])), v113);
										v127 = v124;
										break 'b23;
									} else {
										v127 = v113;
										break 'b23;
									}
								}
								'b28: {
									v128 = v127;
									v129 = and_r(v78, v128);
									v130 = bic_r(v78, v129);
									v131 = bic_r(v130, v23);
									v132 = any(&v131);
									if v132 {
										'b29: {
											v134 = ceq_r(v68, splat(4294967295u32 as u32));
											v135 = v134;
											v136 = bic_r(v131, v135);
											v137 = any(&v136);
											if v137 {
												v146 = lt64s(v100, v69);
												v147 = eq64(v100, v69);
												v151 = bsl_r(v136, orr_r(v146, and_r(v147, lt64s(v112, v70))), v134);
												v154 = v151;
												break 'b29;
											} else {
												v154 = v134;
												break 'b29;
											}
										}
										v155 = v154;
										v156 = and_r(v131, v155);
										v157 = bsl_r(v156, v67, v68);
										v158 = bsl_w(v156, v100, v69);
										v159 = bsl_w(v156, v112, v70);
										(v140, v141, v142) = (v157, v158, v159);
										break 'b28;
									} else {
										(v140, v141, v142) = (v68, v69, v70);
										break 'b28;
									}
								}
								v143 = bic_r(v78, v23);
								v144 = any(&v143);
								if v144 {
									v161 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v143, v31);
									(v66, v67, v68, v69, v70) = (v143, v161, v140, v141, v142);
									continue 'l9;
								} else {
									v73 = v140;
									break 'b14;
								}
							} else {
								v73 = v68;
								break 'b14;
							}
						} else {
							v73 = v68;
							break 'b14;
						}
					}
					v74 = bsl_r(v24, v73, splat(4294967295u32 as u32));
					v29 = v74;
					break 'b5;
				}
			} else {
				v29 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i4961748fda265aec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, a3, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida5498f74ceb3f2b(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v18: u32;
	let mut v14: u32;
	let mut v15: i64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: bool;
	'b4: {
		v1 = k;
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, v8);
			'l3: loop {
				'b7: {
					v14 = v11.wrapping_add(v12).checked_div(2u32).unwrap_or(0);
					v15 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v14);
					if ((v15 < a1)) {
						v22 = v14.wrapping_add(1u32);
						(v25, v26) = (v22, v12);
						break 'b7;
					} else {
						(v25, v26) = (v11, v14);
						break 'b7;
					}
				}
				v27 = any(&v1);
				if v27 {
					if ((v25 < v26)) {
						(v11, v12) = (v25, v26);
						continue 'l3;
					} else {
						v18 = v25;
						break 'b4;
					}
				} else {
					v18 = v25;
					break 'b4;
				}
			}
		} else {
			v18 = 0u32;
			break 'b4;
		}
	}
	return v18;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida6312d0ce3456bc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn::<_, 1, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i3d6bb5194f0c1250(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida85156ce6244de3(cx: Cx) {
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
	i0ed4c3b1a63f467a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaa67baeb7248e54(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	v3 = k;
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64).wrapping_add(3584);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v27.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v27.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v27.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v27.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v27.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v27.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v27.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v27.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v27.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaa778e3be693ed5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 480);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v1, 480);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 480);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
		v19 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(v18); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 480);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 480);
			v35 = i3ece6bbbfb622513(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v19);
			v39 = lda_u32(add64(a0, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v30);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(v50); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = i7ca3687277ebc941(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64(v26, v1, v64);
	return ;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idacf8dcfbd9b4509(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v11 = if2b366d342bdbda5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v15 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v11 < v16)) {
			v21 = v11;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		v22 = if2b366d342bdbda5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v23 = i1ec06c078bd0d199(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, a3);
		v25 = (v23.wrapping_shr(32u64 as u32) as u32);
		v27 = i973bc2c86ddd31e3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, v25, ((v23 as u32)), 2u32, 3u32, a3);
		v28 = v22.wrapping_add(v27);
		if ((v28 < v21)) {
			v33 = v21;
			break 'b6;
		} else {
			v33 = v28;
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v33 < v34)) {
			v39 = v33;
			break 'b9;
		} else {
			v39 = v34;
			break 'b9;
		}
	}
	return v39;
}

/// `probe_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idad1b6dd8bead6ad(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v37: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: bool;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v156: R<2>;
	let mut v157: i64;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v176: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v178: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v179: R<1>;
	let mut v263: u32;
	let mut v197: R<2>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v268: R<1>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v213: i64;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v220: R<1>;
	let mut v228: R<1>;
	let mut v275: bool;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: u64;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v277: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v313: R<1>;
	let mut v326: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v349: bool;
	let mut v389: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v391: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: u32;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: u32;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v426: u32;
	let mut v427: bool;
	let mut v419: R<1>;
	let mut v486: u64;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v509: R<2>;
	let mut v510: i64;
	let mut v511: R<2>;
	let mut v512: u64;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v537: bool;
	let mut v438: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v445: u64;
	let mut v452: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v539: R<1>;
	let mut v455: u32;
	let mut v467: u32;
	let mut v555: R<2>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v563: u32;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v571: bool;
	let mut v580: u32;
	let mut v581: bool;
	let mut v573: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v614: R<1>;
	let mut v592: R<2>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v599: u64;
	let mut v606: R<1>;
	let mut v627: u32;
	let mut v622: R<2>;
	let mut v609: u32;
	let mut v616: R<2>;
	let mut v617: u32;
	let mut v623: R<2>;
	let mut v625: R<1>;
	let mut v642: u32;
	let mut v618: i64;
	let mut v620: R<2>;
	let mut v633: u32;
	let mut v636: u32;
	v11 = k;
	v32 = 0u32;
	v37 = false;
	v42 = 0u64;
	v44 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v11, splat(v44 as u32), splat64(v42 as u64), splat64(v42 as u64), splat64(v42 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v37 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v58 = any(&v46);
		if v58 {
			v61 = cne_r(v47, splat(4294967295u32 as u32));
			v62 = and_r(v46, v61);
			v63 = any(&v62);
			if v63 {
				v66 = fla((cx.fp as u64).wrapping_add(768), 80);
				v67 = fla((cx.fp as u64).wrapping_add(3328), 80);
				i087d32066042467e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v47);
				v69 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v62, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v62, 80);
				v73 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v75 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v77 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v79 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v81 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v83 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v85 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v87 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v89 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v90 = bsl_w(v62, v73, v48);
				v91 = bsl_w(v62, v75, v49);
				v92 = bsl_w(v62, v77, v50);
				v93 = bsl_r(v62, v79, v51);
				v94 = bsl_r(v62, v81, v52);
				v95 = bsl_r(v62, v83, v53);
				v96 = bsl_r(v62, v85, v54);
				v97 = bsl_r(v62, v87, v55);
				v98 = bsl_r(v62, v89, v56);
				v99 = sub_r(v95, v94);
				v100 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v62) & 15] as *const u8, (v100 as u64) as *mut u8, 80); }
				v103 = ceq_r(v99, splat(0u32 as u32));
				v104 = and_r(v62, v103);
				v105 = bic_r(v62, v104);
				v106 = any(&v105);
				if v106 {
					'b12: {
						v109 = v98;
						v110 = and_r(v105, v109);
						v111 = any(&v110);
						if v111 {
							'b13: {
								v114 = a0.wrapping_add(304u64);
								v115 = (((v114 as u64)) as *const u32).read_unaligned();
								if ((v115 != 0u32)) {
									v125 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v133 = lda_u64(add64(v90, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v125.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v110);
									v136 = v133;
									break 'b13;
								} else {
									v136 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v138 = eq64(v136, splat64(0u64 as u64));
							v139 = and_r(v110, v138);
							v141 = bsl_r(v139, add_r(v57, v99), v57);
							v142 = orr_r(v104, v139);
							v143 = bic_r(v110, v142);
							v144 = any(&v143);
							if v144 {
								v147 = lda_u32(add64(v90, splat64(632u64 as u64)), v143);
								v149 = v136;
								v156 = mul64(shr64(add64(add64(v149, mul64(splat64(4u64 as u64), add64(cat_w(v147, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v157 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v143, a0, 0u32);
								v170 = lda_u32(add64(v90, add64(v136, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v157 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v147)), R([vdupq_n_u32(0); 1])))), v143);
								(v173, v174, v175) = (v143, v170, v141);
								'l20: loop {
									'b28: {
										v176 = any(&v173);
										if v176 {
											v182 = cne_r(v174, splat(0u32 as u32));
											v183 = and_r(v173, v182);
											v184 = any(&v183);
											if v184 {
												'b37: {
													v188 = sub_r(add_r(v94, v174), splat(1u32 as u32));
													v189 = (((v114 as u64)) as *const u32).read_unaligned();
													v190 = i31d26d0b5fc0aa36(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v183, splat64(a0 as u64), v66, v188, splat(v189 as u32));
													v191 = ceq_r(v190, splat((0i64 as i32) as u32));
													v192 = v191;
													v193 = and_r(v183, v192);
													v194 = any(&v193);
													if v194 {
														'b40: {
															v197 = fla((cx.fp as u64).wrapping_add(9472), 80);
															cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(768), &v193, 80);
															v199 = a0.wrapping_add(352u64);
															v200 = (((v199 as u64)) as *const u32).read_unaligned();
															v201 = (v200 != 4294967295u32);
															if v201 {
																v210 = (((v199 as u64)) as *const u32).read_unaligned();
																v211 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v193, v197, v188, splat(v210 as u32));
																v213 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v215 = bsl_r(v193, ge64s(v211, splat64(v213 as u64)), splat(if v201 { u32::MAX } else { 0 }));
																v218 = v215;
																break 'b40;
															} else {
																v218 = splat(if v201 { u32::MAX } else { 0 });
																break 'b40;
															}
														}
														v220 = bsl_r(v193, ceq_r(v218, R([vdupq_n_u32(0); 1])), v191);
														v204 = v220;
														break 'b37;
													} else {
														v204 = v191;
														break 'b37;
													}
												}
												v205 = v204;
												v206 = and_r(v183, v205);
												v208 = bsl_r(v206, add_r(v175, splat(1u32 as u32)), v175);
												if v184 {
													v228 = lda_u32(add64(v90, add64(v156, cat_w(mul_r(splat(4u32 as u32), sub_r(v174, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v183);
													(v173, v174, v175) = (v183, v228, v208);
													continue 'l20;
												} else {
													v178 = v208;
													break 'b28;
												}
											} else {
												v178 = v175;
												break 'b28;
											}
										} else {
											v178 = v175;
											break 'b28;
										}
									}
									v179 = orr_r(v142, v143);
									(v119, v120) = (v179, v178);
									break 'b12;
								}
							} else {
								(v119, v120) = (v142, v141);
								break 'b12;
							}
						} else {
							(v119, v120) = (v104, v57);
							break 'b12;
						}
					}
					v121 = bic_r(v105, v119);
					v122 = any(&v121);
					if v122 {
						'b21: {
							v231 = a0.wrapping_add(304u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = (v232 != 0u32);
							if v233 {
								v236 = i187d1537f88e7dd0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v121, a0, v47);
								v238 = bsl_r(v121, ceq_r(v236, R([vdupq_n_u32(0); 1])), splat(if v233 { u32::MAX } else { 0 }));
								v241 = v238;
								break 'b21;
							} else {
								v241 = splat(if v233 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v242 = v241;
						v243 = and_r(v121, v242);
						v244 = orr_r(v119, v243);
						v245 = bic_r(v121, v244);
						v246 = any(&v245);
						if v246 {
							v248 = iaa249958bb9528f2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v245, splat64(a0 as u64), v66);
							v249 = v248;
							v250 = and_r(v245, v249);
							v251 = a0.wrapping_add(332u64);
							v252 = (((base_on(&v250, (v251 as u64)) as u64)) as *const u32).read_unaligned();
							v253 = a0.wrapping_add(328u64);
							v254 = (((base_on(&v250, (v253 as u64)) as u64)) as *const u32).read_unaligned();
							v257 = bsl_r(v250, add_r(v120, splat(v252.wrapping_sub(v254) as u32)), v120);
							v258 = orr_r(v244, v250);
							v259 = bic_r(v245, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (((v231 as u64)) as *const u32).read_unaligned();
								if ((v263 == 0u32)) {
									v268 = bsl_r(v259, add_r(v257, v99), v257);
									(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v268);
									continue 'l1;
								} else {
									if v260 {
										(v273, v274) = (v259, splat(0u32 as u32));
										'l43: loop {
											'b48: {
												v275 = any(&v273);
												if v275 {
													'b49: {
														v283 = (((v231 as u64)) as *const u32).read_unaligned();
														v284 = clt_r(v274, splat(v283 as u32));
														v286 = and_r(v284, clt_r(v274, v97));
														v287 = v286;
														v288 = and_r(v273, v287);
														v289 = any(&v288);
														if v289 {
															v294 = lda_u8(add64(v91, cat_w(v274, R([vdupq_n_u32(0); 1]))), v288);
															v295 = v294;
															v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v304 = bsl_r(v288, ceq_r(v295, and_r((lo::<1, 2>(shrv64(splat64(v297 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v274), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v286);
															v307 = v304;
															break 'b49;
														} else {
															v307 = v286;
															break 'b49;
														}
													}
													v308 = v307;
													v309 = and_r(v273, v308);
													v310 = any(&v309);
													if v310 {
														v313 = bsl_r(v309, add_r(v274, splat(1u32 as u32)), v274);
														(v273, v274) = (v309, v313);
														continue 'l43;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
											'b55: {
												v277 = (((v231 as u64)) as *const u32).read_unaligned();
												v279 = ceq_r(v274, splat(v277 as u32));
												v280 = and_r(v259, v279);
												v281 = any(&v280);
												if v281 {
													(v323, v324, v325) = (v280, v94, v95);
													'l54: loop {
														'b62: {
															v326 = any(&v323);
															if v326 {
																v329 = clt_r(v324, v325);
																v330 = and_r(v323, v329);
																v331 = any(&v330);
																if v331 {
																	v335 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v324, v325).0[r], vdupq_n_s32(-1))));
																	v336 = i31d26d0b5fc0aa36(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v330, splat64(a0 as u64), v66, v335, v274);
																	v338 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v336.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v339 = and_r(v330, v338);
																	v340 = bic_r(v330, v338);
																	v342 = bsl_r(v339, add_r(v335, splat(1u32 as u32)), v324);
																	v343 = bsl_r(v340, v335, v325);
																	(v323, v324, v325) = (v330, v342, v343);
																	continue 'l54;
																} else {
																	(v346, v347, v348) = (v280, v324, v95);
																	break 'b62;
																}
															} else {
																(v346, v347, v348) = (v280, v324, v95);
																break 'b62;
															}
														}
														'l62: loop {
															'b70: {
																v349 = any(&v346);
																if v349 {
																	v357 = clt_r(v347, v348);
																	v358 = and_r(v346, v357);
																	v359 = any(&v358);
																	if v359 {
																		v363 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v347, v348).0[r], vdupq_n_s32(-1))));
																		v364 = i31d26d0b5fc0aa36(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v358, splat64(a0 as u64), v66, v363, v274);
																		v366 = R(core::array::from_fn::<_, 1, _>(|r| vcleq_s32(vreinterpretq_s32_u32(v364.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v367 = and_r(v358, v366);
																		v368 = bic_r(v358, v366);
																		v370 = bsl_r(v367, add_r(v363, splat(1u32 as u32)), v347);
																		v371 = bsl_r(v368, v363, v348);
																		(v346, v347, v348) = (v358, v370, v371);
																		continue 'l62;
																	} else {
																		break 'b70;
																	}
																} else {
																	break 'b70;
																}
															}
															v353 = bsl_r(v280, add_r(v257, sub_r(v347, v324)), v257);
															v354 = orr_r(v258, v280);
															(v318, v319) = (v354, v353);
															break 'b55;
														}
													}
												} else {
													(v318, v319) = (v258, v257);
													break 'b55;
												}
											}
											v320 = bic_r(v259, v318);
											v321 = any(&v320);
											if v321 {
												v374 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
												v376 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v377 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v378 = v377;
												v379 = bic_r(v320, v378);
												v380 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v382 = lda_u32(add64(v380, splat64(36u64 as u64)), v379);
												v383 = bsl_r(v379, v382, splat(0u32 as u32));
												(v386, v387, v388) = (v320, 0u32, splat(4294967295u32 as u32));
												'l63: loop {
													'b73: {
														v389 = any(&v386);
														if v389 {
															v393 = clt_r(splat(v387 as u32), v383);
															v396 = and_r(v393, ceq_r(v388, splat(4294967295u32 as u32)));
															v397 = and_r(v386, v396);
															v398 = any(&v397);
															if v398 {
																v401 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v397, v66, v387);
																v403 = lda_u32(add64(v401, splat64(4u64 as u64)), v397);
																v404 = ceq_r(v403, splat(2u32 as u32));
																v405 = v404;
																v406 = and_r(v397, v405);
																v408 = lda_u32(add64(v401, splat64(0u64 as u64)), v406);
																v409 = (((base_on(&v406, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																v411 = and_r(v404, cge_r(v408, splat(v409 as u32)));
																(v414, v415, v416) = (v397, 0u32, v411);
																'l74: loop {
																	'b83: {
																		v417 = any(&v414);
																		if v417 {
																			'b87: {
																				v426 = (((v231 as u64)) as *const u32).read_unaligned();
																				v427 = (v415 < v426);
																				if v427 {
																					v430 = bsl_r(v414, v416, splat(if v427 { u32::MAX } else { 0 }));
																					v433 = v430;
																					break 'b87;
																				} else {
																					v433 = splat(if v427 { u32::MAX } else { 0 });
																					break 'b87;
																				}
																			}
																			v434 = v433;
																			v435 = and_r(v414, v434);
																			v436 = any(&v435);
																			if v436 {
																				v438 = add64(v401, splat64(8u64 as u64));
																				v442 = lda_u16(add64(v438, splat64(((2u32.wrapping_mul(v415) as u64)) as u64)), v435);
																				v443 = v442;
																				v445 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v452 = bsl_r(v435, ceq_r(v443, splat(((((v445.wrapping_shr(((4u32.wrapping_mul(v415) as u64)) as u32) as u32)) & 15u32)) as u32)), v416);
																				if v436 {
																					v455 = v415.wrapping_add(1u32);
																					(v414, v415, v416) = (v435, v455, v452);
																					continue 'l74;
																				} else {
																					v419 = v452;
																					break 'b83;
																				}
																			} else {
																				v419 = v416;
																				break 'b83;
																			}
																		} else {
																			v419 = v416;
																			break 'b83;
																		}
																	}
																	'b95: {
																		v421 = ceq_r(v419, R([vdupq_n_u32(0); 1]));
																		v422 = and_r(v397, v421);
																		v423 = bic_r(v397, v422);
																		v424 = any(&v423);
																		if v424 {
																			ib9f5d42e8885d650(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v423, splat64(a0 as u64), v401);
																			v459 = (((v251 as u64)) as *const u32).read_unaligned();
																			v460 = (((v253 as u64)) as *const u32).read_unaligned();
																			v462 = bsl_r(v423, splat(v459.wrapping_sub(v460) as u32), v388);
																			v465 = v462;
																			break 'b95;
																		} else {
																			v465 = v388;
																			break 'b95;
																		}
																	}
																	if v398 {
																		v467 = v387.wrapping_add(1u32);
																		(v386, v387, v388) = (v397, v467, v465);
																		continue 'l63;
																	} else {
																		v391 = v465;
																		break 'b73;
																	}
																}
															} else {
																v391 = v388;
																break 'b73;
															}
														} else {
															v391 = v388;
															break 'b73;
														}
													}
													if v321 {
														'b86: {
															v470 = ceq_r(v391, splat(4294967295u32 as u32));
															v471 = v470;
															v472 = and_r(v320, v471);
															v473 = (((base_on(&v472, (v231 as u64)) as u64)) as *const u32).read_unaligned();
															v475 = and_r(v470, splat(if ((v473 == 1u32)) { u32::MAX } else { 0 }));
															v477 = and_r(v475, ne64(v92, splat64(0u64 as u64)));
															v480 = and_r(v477, cne_r(v93, splat(2u32 as u32)));
															v481 = and_r(v320, v480);
															v482 = any(&v481);
															if v482 {
																v486 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v490 = ia0a74b207867a644(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v481, v92, splat(((((v486.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v492 = v490;
																v494 = ne64(v492, splat64(0u64 as u64));
																v495 = and_r(v481, v494);
																v496 = any(&v495);
																if v496 {
																	'b96: {
																		v509 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v510 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, a0, 0u32);
																		v511 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v512 = (l64(v492)[first(&v495) & 15] as u64);
																		v514 = eq64(v492, splat64(v512 as u64));
																		v515 = bic_r(v495, v514);
																		v516 = any(&v515);
																		if v516 {
																			i56828dd0d377b056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v492, splat64(v510 as u64));
																			v520 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		} else {
																			i1d127e81ac343c5f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v512, splat64(v510 as u64));
																			v524 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v495, 8);
																	v528 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v529 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v530 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v532 = bsl_r(v495, sub_r(v529, v530), v391);
																	v499 = v532;
																	break 'b86;
																} else {
																	v499 = v391;
																	break 'b86;
																}
															} else {
																v499 = v391;
																break 'b86;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
														v501 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v502 = v501;
														v503 = bic_r(v320, v502);
														v504 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v506 = lda_u32(add64(v504, splat64(36u64 as u64)), v503);
														v507 = bsl_r(v503, v506, splat(0u32 as u32));
														(v534, v535, v536) = (v320, 0u32, v499);
														'l92: loop {
															'b105: {
																v537 = any(&v534);
																if v537 {
																	v547 = clt_r(splat(v535 as u32), v507);
																	v550 = and_r(v547, ceq_r(v536, splat(4294967295u32 as u32)));
																	v551 = and_r(v534, v550);
																	v552 = any(&v551);
																	if v552 {
																		v555 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v66, v535);
																		v557 = lda_u32(add64(v555, splat64(4u64 as u64)), v551);
																		v558 = ceq_r(v557, splat(0u32 as u32));
																		v559 = v558;
																		v560 = and_r(v551, v559);
																		v562 = lda_u32(add64(v555, splat64(0u64 as u64)), v560);
																		v563 = (((base_on(&v560, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																		v565 = and_r(v558, ceq_r(v562, splat(v563 as u32)));
																		(v568, v569, v570) = (v551, 0u32, v565);
																		'l106: loop {
																			'b111: {
																				v571 = any(&v568);
																				if v571 {
																					'b112: {
																						v580 = (((v231 as u64)) as *const u32).read_unaligned();
																						v581 = (v569 < v580);
																						if v581 {
																							v584 = bsl_r(v568, v570, splat(if v581 { u32::MAX } else { 0 }));
																							v587 = v584;
																							break 'b112;
																						} else {
																							v587 = splat(if v581 { u32::MAX } else { 0 });
																							break 'b112;
																						}
																					}
																					v588 = v587;
																					v589 = and_r(v568, v588);
																					v590 = any(&v589);
																					if v590 {
																						v592 = add64(v555, splat64(8u64 as u64));
																						v596 = lda_u16(add64(v592, splat64(((2u32.wrapping_mul(v569) as u64)) as u64)), v589);
																						v597 = v596;
																						v599 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v606 = bsl_r(v589, ceq_r(v597, splat(((((v599.wrapping_shr(((4u32.wrapping_mul(v569) as u64)) as u32) as u32)) & 15u32)) as u32)), v570);
																						if v590 {
																							v609 = v569.wrapping_add(1u32);
																							(v568, v569, v570) = (v589, v609, v606);
																							continue 'l106;
																						} else {
																							v573 = v606;
																							break 'b111;
																						}
																					} else {
																						v573 = v570;
																						break 'b111;
																					}
																				} else {
																					v573 = v570;
																					break 'b111;
																				}
																			}
																			'b119: {
																				v575 = ceq_r(v573, R([vdupq_n_u32(0); 1]));
																				v576 = and_r(v551, v575);
																				v577 = bic_r(v551, v576);
																				v578 = any(&v577);
																				if v578 {
																					'b124: {
																						if v578 {
																							v627 = (((v231 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v627)) {
																								(v616, v617) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l127: loop {
																									v618 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, a0, v617);
																									v620 = iea3a9dd75b696ade(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v616, splat64(((v618 as u64)) as u64));
																									if v578 {
																										v633 = v617.wrapping_add(1u32);
																										if v578 {
																											v636 = (((v231 as u64)) as *const u32).read_unaligned();
																											if ((v633 < v636)) {
																												(v616, v617) = (v620, v633);
																												continue 'l127;
																											} else {
																												v622 = v620;
																												break 'b124;
																											}
																										} else {
																											v622 = v620;
																											break 'b124;
																										}
																									} else {
																										v622 = v620;
																										break 'b124;
																									}
																								}
																							} else {
																								v622 = splat64(2611923443488327891u64 as u64);
																								break 'b124;
																							}
																						} else {
																							v622 = splat64(2611923443488327891u64 as u64);
																							break 'b124;
																						}
																					}
																					v623 = i627a9f05ee21029c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v535, v622);
																					v625 = bsl_r(v577, (lo::<1, 2>(v623)), v536);
																					v614 = v625;
																					break 'b119;
																				} else {
																					v614 = v536;
																					break 'b119;
																				}
																			}
																			if v552 {
																				v642 = v535.wrapping_add(1u32);
																				(v534, v535, v536) = (v551, v642, v614);
																				continue 'l92;
																			} else {
																				v539 = v614;
																				break 'b105;
																			}
																		}
																	} else {
																		v539 = v536;
																		break 'b105;
																	}
																} else {
																	v539 = v536;
																	break 'b105;
																}
															}
															v541 = ceq_r(v539, splat(4294967295u32 as u32));
															v542 = bic_r(v320, v541);
															v545 = bsl_r(v320, add_r(v319, bsl_r(v542, v539, v99)), v319);
															(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v545);
															continue 'l1;
														}
													} else {
														(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
														continue 'l1;
													}
												}
											} else {
												(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
												continue 'l1;
											}
										}
									} else {
										(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
										continue 'l1;
									}
								}
							} else {
								(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
								continue 'l1;
							}
						} else {
							(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
							continue 'l1;
						}
					} else {
						(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
						continue 'l1;
					}
				} else {
					(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v57);
					continue 'l1;
				}
			} else {
				return v57;
			}
		} else {
			return v57;
		}
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb0bb58b06119695(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v15: R<1>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v185: R<1>;
	'b3: {
		v15 = k;
		v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v47 = ib10dd1dcffd1c5bd(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, splat(v46 as u32));
		v48 = (((a2 as u64)) as *const u64).read_unaligned();
		v50 = ib10dd1dcffd1c5bd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v15, a0, splat(((v48 as u32)) as u32));
		v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v53 = ib10dd1dcffd1c5bd(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, splat(v52 as u32));
		v55 = lda_u64(add64(v50, splat64(328u64 as u64)), v15);
		v56 = lo::<1, 2>(v55);
		v59 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v56, splat(1u32 as u32))));
		v63 = add64(v47, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v56)), R([vdupq_n_u32(0); 1])));
		v64 = lda_u32(v63, v15);
		v66 = add_r(v59, mul_r(splat(36u32 as u32), v64));
		v67 = mul_r(splat(2u32 as u32), a3);
		v73 = lda_u32(add64(v47, cat_w(add_r(v66, mul_r(splat(4u32 as u32), add_r(v67, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
		sta_u32(a5, v15, v73);
		v75 = lda_u32(a5, v15);
		v76 = fla((cx.fp as u64).wrapping_add(7936), 176);
		v77 = (l64(a0)[first(&v15) & 15] as u64);
		v79 = eq64(a0, splat64(v77 as u64));
		v80 = bic_r(v15, v79);
		v81 = (l64(v50)[first(&v15) & 15] as u64);
		v83 = eq64(v50, splat64(v81 as u64));
		v84 = bic_r(v15, v83);
		v85 = orr_r(v80, v84);
		v86 = (l64(v53)[first(&v15) & 15] as u64);
		v88 = eq64(v53, splat64(v86 as u64));
		v89 = bic_r(v15, v88);
		v90 = orr_r(v85, v89);
		v91 = any(&v90);
		if v91 {
			i44423854c3025669(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v50, v53, v75);
			v94 = fla((cx.fp as u64).wrapping_add(26624), 176);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		} else {
			i775c8782f2ddff3a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, v77, v81, v86, v75);
			v98 = fla((cx.fp as u64).wrapping_add(26624), 176);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		}
	}
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 176), &v15, 176);
	v102 = add64(a4, splat64(176u64 as u64));
	v103 = lda_u32(a5, v15);
	v110 = lda_u64(add64(v50, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v103), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
	sta_u64(v102, v15, v110);
	v113 = add64(a4, splat64(184u64 as u64));
	v115 = lda_u32(add64(v47, splat64(388u64 as u64)), v15);
	sta_u64(v113, v15, cat_w(v115, R([vdupq_n_u32(0); 1])));
	v118 = add64(a4, splat64(192u64 as u64));
	v120 = lda_u32(add64(v47, splat64(392u64 as u64)), v15);
	sta_u64(v118, v15, cat_w(v120, R([vdupq_n_u32(0); 1])));
	v123 = add64(a4, splat64(200u64 as u64));
	v125 = lda_u32(add64(v47, splat64(396u64 as u64)), v15);
	sta_u64(v123, v15, cat_w(v125, R([vdupq_n_u32(0); 1])));
	v128 = add64(a4, splat64(208u64 as u64));
	v130 = lda_u32(add64(v47, splat64(412u64 as u64)), v15);
	sta_u64(v128, v15, cat_w(v130, R([vdupq_n_u32(0); 1])));
	v133 = add64(a4, splat64(216u64 as u64));
	v135 = lda_u32(add64(v47, splat64(416u64 as u64)), v15);
	sta_u64(v133, v15, cat_w(v135, R([vdupq_n_u32(0); 1])));
	v138 = add64(a4, splat64(224u64 as u64));
	v140 = lda_u32(add64(v47, splat64(400u64 as u64)), v15);
	sta_u64(v138, v15, cat_w(v140, R([vdupq_n_u32(0); 1])));
	v143 = add64(a4, splat64(232u64 as u64));
	v145 = lda_u32(add64(v47, splat64(404u64 as u64)), v15);
	sta_u64(v143, v15, cat_w(v145, R([vdupq_n_u32(0); 1])));
	v148 = add64(a4, splat64(240u64 as u64));
	v150 = lda_u32(add64(v47, splat64(408u64 as u64)), v15);
	sta_u64(v148, v15, cat_w(v150, R([vdupq_n_u32(0); 1])));
	v153 = add64(a4, splat64(248u64 as u64));
	v155 = lda_u32(add64(v47, splat64(420u64 as u64)), v15);
	sta_u64(v153, v15, cat_w(v155, R([vdupq_n_u32(0); 1])));
	v158 = add64(a4, splat64(256u64 as u64));
	v160 = lda_u32(add64(v47, splat64(424u64 as u64)), v15);
	sta_u64(v158, v15, cat_w(v160, R([vdupq_n_u32(0); 1])));
	v163 = add64(a4, splat64(264u64 as u64));
	v165 = lda_u32(add64(v47, splat64(428u64 as u64)), v15);
	sta_u64(v163, v15, cat_w(v165, R([vdupq_n_u32(0); 1])));
	sta_u64(add64(a4, splat64(272u64 as u64)), v15, v47);
	sta_u32(add64(a4, splat64(280u64 as u64)), v15, v56);
	sta_u32(add64(a4, splat64(284u64 as u64)), v15, a3);
	v174 = add64(a4, splat64(288u64 as u64));
	v175 = lda_u32(a5, v15);
	sta_u32(v174, v15, v175);
	v177 = lda_u32(v63, v15);
	v179 = add_r(v59, mul_r(splat(36u32 as u32), v177));
	v185 = lda_u32(add64(v47, cat_w(add_r(v179, mul_r(splat(4u32 as u32), add_r(v67, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
	return v185;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb39f4477f1b0bde(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb60ba3b740675e4(cx: Cx) {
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
	iec1bb1d08edee67c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb9a3603d09b9052(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idba13801f40282af(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v20: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i087d32066042467e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v25, a0, v12);
					v31 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(splat(a2 as u32), v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(splat(a2 as u32), v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idba57b2a73374499(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbecd188e407360f(cx: Cx) {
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
	ie7c5021fe3d62351(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

