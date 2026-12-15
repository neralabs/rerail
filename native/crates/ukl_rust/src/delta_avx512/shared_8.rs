//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_holds_key`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ac67f354bdddf79(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v87: R<2>;
	let mut v93: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v115: bool;
	let mut v125: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v143: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v145: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v188: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u32;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v20 = 0i64;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = ceq_r(a4, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = add_r(a2, splat(8u32 as u32));
				v34 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v28, v31), 1);
				v35 = sub_r(v34, splat(1u32 as u32));
				v36 = fla((fp as u64).wrapping_add(11264), 384);
				v37 = fla((fp as u64).wrapping_add(23552), 384);
				v38 = (fp as u64).wrapping_add(23552);
				v39 = (fp as u64).wrapping_add(55808);
				ica855d72ba1e090d(cx, fp.wrapping_add(37376), v28, a0, a4, v38.wrapping_sub(v39));
				cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v28, 384);
				v43 = fla((fp as u64).wrapping_add(11568), 384);
				v45 = clt_r(v35, splat(2u32 as u32));
				v46 = bic_r(v28, v45);
				stj_u32(v28, bsl_r(v46, splat(2u32 as u32), v35), |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 384)) as *mut u8);
				v49 = fla((fp as u64).wrapping_add(11544), 384);
				v50 = i8f83d4e606c4f511(cx, fp.wrapping_add(37376), v28, v24, a3, 0u32);
				v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
				v53 = cgt_r(v35, splat(1u32 as u32));
				v54 = and_r(v28, v53);
				v55 = bic_r(v28, v53);
				v56 = any(&v54);
				if v56 {
					v61 = i8f83d4e606c4f511(cx, fp.wrapping_add(37376), v54, v24, a3, 1u32);
					v64 = v61;
					break 'b6;
				} else {
					v64 = splat(v15 as u32);
					break 'b6;
				}
			}
			'b11: {
				stj_u64(v28, orr_r(v51, shl64(cat_w(bsl_r(v55, splat(0u32 as u32), v64), R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 384)) as *mut u8);
				v70 = fla((fp as u64).wrapping_add(11528), 384);
				v72 = cgt_r(v35, splat(0u32 as u32));
				v73 = and_r(v28, v72);
				v74 = bic_r(v28, v72);
				v75 = any(&v73);
				if v75 {
					'b12: {
						v78 = ceq_r(a6, splat(4294967295u32 as u32));
						v79 = and_r(v73, v78);
						v80 = bic_r(v73, v78);
						v81 = any(&v79);
						if v81 {
							v89 = ied1a4bc7001a42d3(cx, fp.wrapping_add(49152), v79, a0, a1, a2, 0u32);
							v92 = v89;
							break 'b12;
						} else {
							v92 = splat64(v20 as u64);
							break 'b12;
						}
					}
					v93 = any(&v80);
					if v93 {
						v95 = i7c394c3a49423126(cx, fp.wrapping_add(49152), v80, a0, v24, a3, a5, a6, 0u32);
						v96 = bsl_w(v80, v95, v92);
						v84 = v96;
						break 'b11;
					} else {
						v84 = v92;
						break 'b11;
					}
				} else {
					v84 = splat64(v20 as u64);
					break 'b11;
				}
			}
			'b19: {
				stj_u64(v28, bsl_w(v74, splat64((0i64 as i64) as u64), v84), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 384)) as *mut u8);
				v87 = fla((fp as u64).wrapping_add(11536), 384);
				if v56 {
					'b20: {
						v100 = ceq_r(a6, splat(4294967295u32 as u32));
						v101 = and_r(v54, v100);
						v102 = bic_r(v54, v100);
						v103 = any(&v101);
						if v103 {
							v111 = ied1a4bc7001a42d3(cx, fp.wrapping_add(49152), v101, a0, a1, a2, 1u32);
							v114 = v111;
							break 'b20;
						} else {
							v114 = splat64(v20 as u64);
							break 'b20;
						}
					}
					v115 = any(&v102);
					if v115 {
						v117 = i7c394c3a49423126(cx, fp.wrapping_add(49152), v102, a0, v24, a3, a5, a6, 1u32);
						v118 = bsl_w(v102, v117, v114);
						v106 = v118;
						break 'b19;
					} else {
						v106 = v114;
						break 'b19;
					}
				} else {
					v106 = splat64(v20 as u64);
					break 'b19;
				}
			}
			stj_u64(v28, bsl_w(v55, splat64((0i64 as i64) as u64), v106), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 384)) as *mut u8);
			v109 = id8de6f534f9a2dfd(cx, fp.wrapping_add(37376), v28, v36);
			(v121, v122, v123, v124) = (v28, v109, v27, splat(if false { u32::MAX } else { 0 }));
			'l21: loop {
				'b28: {
					v125 = any(&v121);
					if v125 {
						v133 = cne_r(v122, splat(4294967295u32 as u32));
						v134 = and_r(v121, v133);
						v135 = any(&v134);
						if v135 {
							(v140, v141, v142) = (v134, 2u32, splat(if true { u32::MAX } else { 0 }));
							'l29: loop {
								'b34: {
									v143 = any(&v140);
									if v143 {
										v156 = and_r(clt_r(splat(v141 as u32), v35), v142);
										v157 = and_r(v140, v156);
										v158 = any(&v157);
										if v158 {
											'b39: {
												v161 = ide8d86897436bd34(cx, fp.wrapping_add(37376), v157, a0, v24, a3, a4, v122, splat(v141 as u32));
												v163 = ceq_r(a6, splat(4294967295u32 as u32));
												v164 = and_r(v157, v163);
												v165 = bic_r(v157, v163);
												v166 = any(&v164);
												if v166 {
													v169 = ied1a4bc7001a42d3(cx, fp.wrapping_add(49152), v164, a0, a1, a2, v141);
													v172 = v169;
													break 'b39;
												} else {
													v172 = splat64(v20 as u64);
													break 'b39;
												}
											}
											'b42: {
												v173 = any(&v165);
												if v173 {
													v175 = i7c394c3a49423126(cx, fp.wrapping_add(49152), v165, a0, v24, a3, a5, a6, v141);
													v176 = bsl_w(v165, v175, v172);
													v179 = v176;
													break 'b42;
												} else {
													v179 = v172;
													break 'b42;
												}
											}
											v181 = bsl_r(v157, eq64(v161, v179), v142);
											v182 = bic_r(v157, v123);
											v183 = any(&v182);
											if v183 {
												v185 = v141.wrapping_add(1u32);
												(v140, v141, v142) = (v182, v185, v181);
												continue 'l29;
											} else {
												v145 = v181;
												break 'b34;
											}
										} else {
											v145 = v142;
											break 'b34;
										}
									} else {
										v145 = v142;
										break 'b34;
									}
								}
								v146 = bic_r(v134, v123);
								v147 = v145;
								v148 = and_r(v146, v147);
								v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v124);
								v150 = orr_r(v123, v148);
								v151 = bic_r(v134, v150);
								v152 = any(&v151);
								if v152 {
									v188 = id8de6f534f9a2dfd(cx, fp.wrapping_add(37376), v151, v36);
									(v121, v122, v123, v124) = (v151, v188, v150, v149);
									continue 'l21;
								} else {
									(v127, v128) = (v150, v149);
									break 'b28;
								}
							}
						} else {
							(v127, v128) = (v123, v124);
							break 'b28;
						}
					} else {
						(v127, v128) = (v123, v124);
						break 'b28;
					}
				}
				v129 = bic_r(v28, v127);
				v130 = bsl_r(v129, splat(if false { u32::MAX } else { 0 }), v128);
				v59 = v130;
				break 'b5;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v59;
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ad5a1a5ac41204b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			iae575e43feb2257a(cx, fp.wrapping_add(1536), v2, a0);
			v17 = i6cf44aeabf130d8a(cx, fp.wrapping_add(1536), v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ae9e5c0bb2e6cda(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i606559b4f89b7ab8(cx, fp.wrapping_add(2560), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `chains_measure_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b16dc5e63024e07(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 15] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i87057725da760e23(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i4525387679c4c74f(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `po_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b63e1d9ffc31b4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v12 = clt_r(a2, splat(64u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v12);
		v15 = any(&v13);
		if v15 {
			v18 = lda_u64(add64(a1, splat64(16u64 as u64)), v13);
			v20 = lda_u32(add64(a1, splat64(56u64 as u64)), v13);
			v21 = add_r(v20, splat(1712u32 as u32));
			v26 = lda_u32_o(add64(v18, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v13);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v14);
		if v30 {
			v32 = lda_u64(a1, v14);
			v34 = ie9581e6f271b60a8(cx, fp.wrapping_add(11776), v14, a0, v32, add64(a1, splat64(72u64 as u64)), a2);
			v35 = bsl_r(v14, v34, v29);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v29;
			break 'b6;
		}
	}
	return v38;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b93fe494140e820(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5ff48cbd4f75713e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_rbound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bde9e9a426922c7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v67: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v159: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v254: u64;
	let mut v255: u64;
	let mut v259: u64;
	let mut v260: u64;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v292: u64;
	let mut v293: u64;
	let mut v297: u64;
	let mut v298: u64;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v339: u64;
	let mut v340: u64;
	let mut v344: u64;
	let mut v345: u64;
	let mut v337: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v357: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v376: R<2>;
	let mut v377: u64;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v384: u64;
	let mut v385: u64;
	let mut v389: u64;
	let mut v390: u64;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v404: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: u64;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v406: R<1>;
	let mut v423: u64;
	let mut v424: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	'b5: {
		v1 = k;
		v13 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v33 = i85726ac7d9e6a363(cx, fp.wrapping_add(37376), v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v38 = lda_u32_o(add64(v34, v36), v1);
		v40 = and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(200u64 as u64));
						v58 = ic90a20b75212083c(cx, fp.wrapping_add(37376), v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((fp as u64).wrapping_add(37376), 56);
							cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((fp as u64).wrapping_add(37384), 56);
							v72 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v77 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 1]))), v61);
							v78 = iaf4bf476efe83c0f(cx, fp.wrapping_add(37376), v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((fp as u64).wrapping_add(37416), 56);
						v96 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((fp as u64).wrapping_add(37420), 56);
						v101 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32_o(add64(v113, splat64(324u64 as u64)), v50);
						v122 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v115, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
						v124 = i80816d4a2262e308(cx, fp.wrapping_add(37376), v50, a0, a1, v33, v40, v122);
						v125 = lda_u64(v25, v50);
						v127 = i7f92ef7d32c74d8d(cx, fp.wrapping_add(37376), v50, v125, add64(a0, splat64(200u64 as u64)), v33);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v50, v129);
						v131 = bic_r(v50, v129);
						v132 = any(&v130);
						if v132 {
							v140 = ife49249dc659f072(cx, fp.wrapping_add(37376), v130, a0, a1, a2, v127);
							v143 = v140;
							break 'b17;
						} else {
							v143 = splat(v13 as u32);
							break 'b17;
						}
					}
					v144 = bsl_r(v131, splat(0u32 as u32), v143);
					v146 = ceq_r(v124, splat(4294967295u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bsl_r(v147, v144, v65);
					v149 = orr_r(v66, v147);
					v150 = bic_r(v50, v149);
					v151 = any(&v150);
					if v151 {
						'b29: {
							v153 = ceq_r(v40, splat(4u32 as u32));
							v154 = v153;
							v155 = and_r(v150, v154);
							v156 = any(&v155);
							if v156 {
								v159 = lda_u64(v25, v155);
								v166 = lda_u32_o(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v155);
								v168 = bsl_r(v155, ceq_r(v166, splat(4294967295u32 as u32)), v153);
								v171 = v168;
								break 'b29;
							} else {
								v171 = v153;
								break 'b29;
							}
						}
						v172 = v171;
						v173 = and_r(v150, v172);
						v174 = bsl_r(v173, splat(0u32 as u32), v148);
						v175 = orr_r(v149, v173);
						v176 = bic_r(v150, v175);
						v177 = any(&v176);
						if v177 {
							'b44: {
								v179 = fla((fp as u64).wrapping_add(11264), 384);
								v180 = fla((fp as u64).wrapping_add(23552), 384);
								v181 = (l64(a0)[first(&v176) & 15] as u64);
								v183 = eq64(a0, splat64(v181 as u64));
								v184 = bic_r(v176, v183);
								v185 = any(&v184);
								if v185 {
									v188 = (fp as u64).wrapping_add(23552);
									v189 = (fp as u64).wrapping_add(73728);
									ia36f48400955b90b(cx, fp.wrapping_add(37376), v176, a0, a1, a2, v33, v124, v188.wrapping_sub(v189));
									break 'b44;
								} else {
									v193 = (fp as u64).wrapping_add(23552);
									v194 = (fp as u64).wrapping_add(73728);
									i5d8799be08efec6f(cx, fp.wrapping_add(37376), v176, v181, a1, a2, v33, v124, v193.wrapping_sub(v194));
									break 'b44;
								}
							}
							cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v176, 384);
							i835011a9901a8c30(cx, fp.wrapping_add(37376), v176, a0, a1, v179, a2, v33, v127);
							v200 = ibf51b953cce004ec(cx, fp.wrapping_add(37376), v176, v179);
							v202 = bsl_r(v176, add_r(v200, v144), v174);
							v203 = orr_r(v175, v176);
							(v135, v136) = (v203, v202);
							break 'b16;
						} else {
							(v135, v136) = (v175, v174);
							break 'b16;
						}
					} else {
						(v135, v136) = (v149, v148);
						break 'b16;
					}
				} else {
					(v135, v136) = (v66, v65);
					break 'b16;
				}
			}
			v137 = bic_r(v44, v135);
			v138 = any(&v137);
			if v138 {
				'b28: {
					v205 = lda_u64(v25, v137);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32_o(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v137);
					v213 = lda_u64(v25, v137);
					v219 = lda_u32_o(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v137);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v137, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((fp as u64).wrapping_add(43264), 80);
							v227 = (l64(a0)[first(&v222) & 15] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								v254 = (fp as u64).wrapping_add(43264);
								v255 = (fp as u64).wrapping_add(55296);
								i23d9d4a003f669ea(cx, fp.wrapping_add(46592), v222, a0, v212, v254.wrapping_sub(v255));
								break 'b30;
							} else {
								v259 = (fp as u64).wrapping_add(43264);
								v260 = (fp as u64).wrapping_add(55296);
								i66d9b3ba0075fbd4(cx, fp.wrapping_add(46592), v222, v227, v212, v259.wrapping_sub(v260));
								break 'b30;
							}
						}
						v265 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v266 = bsl_r(v222, v265, splat(0u32 as u32));
						v234 = v266;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v137);
					v237 = lda_u32_o(add64(v235, v36), v137);
					v241 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v137, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = iaff2791fccf95b1b(cx, fp.wrapping_add(37376), v137, a0, a1);
					v245 = add64(a0, splat64(200u64 as u64));
					v246 = i08a51532e410e2d2(cx, fp.wrapping_add(37376), v137, v245, v243, v244);
					v248 = i08a51532e410e2d2(cx, fp.wrapping_add(37376), v137, v245, sub_r(R([vdupq_n_u32(0); 1]), v243), v244);
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v137, v250);
					v252 = any(&v251);
					if v252 {
						v270 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
						v271 = and_r(v251, v270);
						v272 = bsl_r(v271, splat(0u32 as u32), v136);
						v273 = orr_r(v135, v271);
						v274 = bic_r(v251, v273);
						v275 = any(&v274);
						if v275 {
							'b45: {
								v283 = fla((fp as u64).wrapping_add(12288), 384);
								v284 = fla((fp as u64).wrapping_add(24576), 384);
								v285 = (l64(a0)[first(&v274) & 15] as u64);
								v287 = eq64(a0, splat64(v285 as u64));
								v288 = bic_r(v274, v287);
								v289 = any(&v288);
								if v289 {
									v292 = (fp as u64).wrapping_add(24576);
									v293 = (fp as u64).wrapping_add(55808);
									i9cc6d374311d81e8(cx, fp.wrapping_add(37376), v274, a0, v212, v292.wrapping_sub(v293));
									break 'b45;
								} else {
									v297 = (fp as u64).wrapping_add(24576);
									v298 = (fp as u64).wrapping_add(55808);
									ica855d72ba1e090d(cx, fp.wrapping_add(37376), v274, v285, v212, v297.wrapping_sub(v298));
									break 'b45;
								}
							}
							cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v274, 384);
							v303 = ibf51b953cce004ec(cx, fp.wrapping_add(37376), v274, v283);
							v304 = bsl_r(v274, v303, v272);
							v305 = orr_r(v273, v274);
							(v278, v279) = (v305, v304);
							break 'b37;
						} else {
							(v278, v279) = (v273, v272);
							break 'b37;
						}
					} else {
						(v278, v279) = (v135, v136);
						break 'b37;
					}
				}
				v280 = bic_r(v137, v278);
				v281 = any(&v280);
				if v281 {
					'b50: {
						v307 = v246;
						v308 = and_r(v280, v307);
						v309 = bic_r(v280, v307);
						v310 = any(&v308);
						if v310 {
							'b53: {
								v313 = bic_r(v308, v250);
								v314 = any(&v313);
								if v314 {
									'b56: {
										v328 = fla((fp as u64).wrapping_add(43264), 80);
										v329 = (l64(a0)[first(&v313) & 15] as u64);
										v331 = eq64(a0, splat64(v329 as u64));
										v332 = bic_r(v313, v331);
										v333 = any(&v332);
										if v333 {
											v339 = (fp as u64).wrapping_add(43264);
											v340 = (fp as u64).wrapping_add(55296);
											i23d9d4a003f669ea(cx, fp.wrapping_add(46592), v313, a0, v219, v339.wrapping_sub(v340));
											break 'b56;
										} else {
											v344 = (fp as u64).wrapping_add(43264);
											v345 = (fp as u64).wrapping_add(55296);
											i66d9b3ba0075fbd4(cx, fp.wrapping_add(46592), v313, v329, v219, v344.wrapping_sub(v345));
											break 'b56;
										}
									}
									v350 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v351 = bsl_r(v313, v350, splat(0u32 as u32));
									v336 = v351;
									break 'b53;
								} else {
									v336 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v337 = sub_r(v336, v234);
							v317 = v337;
							break 'b50;
						} else {
							v317 = splat(v13 as u32);
							break 'b50;
						}
					}
					v318 = bsl_r(v309, splat(0u32 as u32), v317);
					v321 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
					v322 = and_r(v280, v321);
					v323 = bsl_r(v322, v318, v279);
					v324 = orr_r(v278, v322);
					v325 = bic_r(v280, v324);
					v326 = any(&v325);
					if v326 {
						(v355, v356) = (v325, v219);
						'l57: loop {
							'b62: {
								v357 = any(&v355);
								if v357 {
									v368 = cne_r(v356, splat(4294967295u32 as u32));
									v371 = and_r(v368, cne_r(v356, v212));
									v372 = and_r(v355, v371);
									v373 = any(&v372);
									if v373 {
										'b67: {
											v376 = fla((fp as u64).wrapping_add(12800), 80);
											v377 = (l64(a0)[first(&v372) & 15] as u64);
											v379 = eq64(a0, splat64(v377 as u64));
											v380 = bic_r(v372, v379);
											v381 = any(&v380);
											if v381 {
												v384 = (fp as u64).wrapping_add(12800);
												v385 = (fp as u64).wrapping_add(46080);
												i23d9d4a003f669ea(cx, fp.wrapping_add(37376), v372, a0, v356, v384.wrapping_sub(v385));
												break 'b67;
											} else {
												v389 = (fp as u64).wrapping_add(12800);
												v390 = (fp as u64).wrapping_add(46080);
												i66d9b3ba0075fbd4(cx, fp.wrapping_add(37376), v372, v377, v356, v389.wrapping_sub(v390));
												break 'b67;
											}
										}
										v395 = ld_u32(((fp as u64).wrapping_add(12800).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v396 = bsl_r(v372, v395, v356);
										v397 = bic_r(v372, v324);
										(v355, v356) = (v397, v396);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v360 = cne_r(v356, v212);
							v361 = and_r(v325, v360);
							v363 = bsl_r(v361, add_r(v318, v234), v323);
							v364 = orr_r(v324, v361);
							v365 = bic_r(v325, v364);
							v366 = any(&v365);
							if v366 {
								(v401, v402, v403) = (v365, v219, v318);
								'l68: loop {
									'b73: {
										v404 = any(&v401);
										if v404 {
											v409 = cne_r(v402, v212);
											v410 = and_r(v401, v409);
											v411 = any(&v410);
											if v411 {
												'b76: {
													v414 = fla((fp as u64).wrapping_add(12800), 80);
													v415 = fla((fp as u64).wrapping_add(15360), 80);
													v416 = (l64(a0)[first(&v410) & 15] as u64);
													v418 = eq64(a0, splat64(v416 as u64));
													v419 = bic_r(v410, v418);
													v420 = any(&v419);
													if v420 {
														v423 = (fp as u64).wrapping_add(15360);
														v424 = (fp as u64).wrapping_add(46080);
														i23d9d4a003f669ea(cx, fp.wrapping_add(37376), v410, a0, v402, v423.wrapping_sub(v424));
														break 'b76;
													} else {
														v428 = (fp as u64).wrapping_add(15360);
														v429 = (fp as u64).wrapping_add(46080);
														i66d9b3ba0075fbd4(cx, fp.wrapping_add(37376), v410, v416, v402, v428.wrapping_sub(v429));
														break 'b76;
													}
												}
												cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(15360), &v410, 80);
												v435 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v436 = i317a612b8e3ead77(cx, fp.wrapping_add(37376), v410, v414);
												v438 = bsl_r(v410, add_r(v403, v436), v403);
												v439 = bsl_r(v410, v435, v402);
												v440 = bic_r(v410, v364);
												(v401, v402, v403) = (v440, v439, v438);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v406 = bsl_r(v365, v403, v363);
									v54 = v406;
									break 'b5;
								}
							} else {
								v54 = v363;
								break 'b5;
							}
						}
					} else {
						v54 = v323;
						break 'b5;
					}
				} else {
					v54 = v279;
					break 'b5;
				}
			} else {
				v54 = v136;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `k0_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c378bc640bedc4f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 428u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `stats_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c53ac3c84fb7faf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v4: R<1>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v62: u32;
	let mut v72: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v77: bool;
	let mut v79: u32;
	let mut v58: u64;
	let mut v59: u64;
	v4 = k;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v22 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v23 = (fp as u64).wrapping_add(7168);
	v24 = v23.wrapping_add(40u64);
	v25 = (fp as u64).wrapping_add(16640);
	v26 = (fp as u64).wrapping_add(51712);
	i56eb558026a52ee4(cx, fp.wrapping_add(34304), v4, a0, a1, v25.wrapping_sub(v26));
	core::ptr::copy((v25 as u64) as *const u8, (v24 as u64) as *mut u8, 248);
	v31 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v23 as u64)) as *mut u32).write_unaligned(((v31 as u32)));
	v34 = (fp as u64).wrapping_add(7172);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v34 as u64)) as *mut u32).write_unaligned(((v36 as u32)));
	v39 = (fp as u64).wrapping_add(7176);
	v41 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v39 as u64)) as *mut u32).write_unaligned(((v41 as u32)));
	v44 = (fp as u64).wrapping_add(7180);
	(((v44 as u64)) as *mut u32).write_unaligned(v22);
	v46 = (fp as u64).wrapping_add(7184);
	(((v46 as u64)) as *mut u32).write_unaligned(6u32);
	v48 = (fp as u64).wrapping_add(7188);
	(((v48 as u64)) as *mut u32).write_unaligned(2u32);
	v51 = 0u32;
	'l1: loop {
		'b4: {
			v52 = v23.wrapping_add(24u64);
			v54 = ((v51 as u64)).wrapping_mul(4u64);
			v55 = v52.wrapping_add(v54);
			if ((v51 == 0u32)) {
				v62 = iadadb7d63f025492(cx, fp.wrapping_add(34304), v4, v24);
				v72 = v62;
				break 'b4;
			} else {
				v65 = (((v23.wrapping_add(v54) as u64)) as *const u32).read_unaligned();
				v70 = (((a1.wrapping_add(((v65.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v72 = v70;
				break 'b4;
			}
		}
		'b9: {
			(((v55 as u64)) as *mut u32).write_unaligned(v72.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v77 = any(&v4);
			if v77 {
				v79 = v51.wrapping_add(1u32);
				if v77 {
					if ((v79 < 3u32)) {
						v51 = v79;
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
		v58 = (fp as u64).wrapping_add(25088);
		v59 = a2.wrapping_add(v58);
		core::ptr::copy((v23 as u64) as *const u8, (v59 as u64) as *mut u8, 288);
		return ;
	}
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c6705a92736013d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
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
	let mut v108: u64;
	let mut v104: R<2>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i9e49908103704b56(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ib1c45eee33ebe147(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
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
								v57 = R([{ let r = 0usize; vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)) }]);
								v58 = i1f2015cd5a109b93(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = lda_u32(add64(splat64(a3 as u64), add64(splat64(v66 as u64), mul64(splat64(4u64 as u64), cat_w(v57, R([vdupq_n_u32(0); 1]))))), v61);
									v74 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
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
											v104 = ib1c45eee33ebe147(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											i76fd32ebd62b92a9(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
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
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v108.wrapping_add(4u64.wrapping_mul(((a7 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
							i710c4105a591c876(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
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

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c9e7a3b96f93dcf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let mut v5: R<1>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v113: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v136: u32;
	let mut v139: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = (fp as u64).wrapping_add(19968);
		v66 = a4.wrapping_add(v65);
		v67 = v66.wrapping_add(0u64);
		v68 = v29.wrapping_add(0u64);
		core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
		(((v66.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v66.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v66.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v39);
		(((v66.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((v66.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v66.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v40);
		(((v66.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v64);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (v90, 0u32, 0u32);
				'l11: loop {
					v97 = (fp as u64).wrapping_add(14592);
					v98 = (fp as u64).wrapping_add(35840);
					icdb6baaa31da4b6c(cx, fp.wrapping_add(27136), v5, a0, v94, v97.wrapping_sub(v98));
					v102 = (((v97.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = (((v97.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v106 = (((v97.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = v104.wrapping_sub(v102);
					v108 = i5b7e25f3344996a1(cx, fp.wrapping_add(27136), v5, v97);
					v110 = v95.wrapping_add(v107.wrapping_add(v108));
					v111 = any(&v5);
					if v111 {
						v136 = v96.wrapping_add(1u32);
						if v111 {
							v139 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v136 < v139)) {
								(v94, v95, v96) = (v106, v110, v136);
								continue 'l11;
							} else {
								v113 = v110;
								break 'b12;
							}
						} else {
							v113 = v110;
							break 'b12;
						}
					} else {
						v113 = v110;
						break 'b12;
					}
				}
			} else {
				v113 = 0u32;
				break 'b12;
			}
		}
		v114 = (fp as u64).wrapping_add(19968);
		v115 = a4.wrapping_add(v114);
		v116 = v115.wrapping_add(0u64);
		v117 = v29.wrapping_add(0u64);
		core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 176);
		(((v115.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v115.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v115.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v89);
		(((v115.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v49);
		(((v115.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v51);
		(((v115.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v53);
		(((v115.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v113);
		return ;
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ca3842877c4990f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `ch_keep`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ce0d26cbe85db5d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v189: bool;
	let mut v118: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v242: R<2>;
	let mut v247: R<1>;
	let mut v310: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v254: R<2>;
	let mut v260: R<2>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v265: R<1>;
	let mut v322: R<2>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v327: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v270: bool;
	let mut v331: bool;
	let mut v173: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v305: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v299: R<1>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v333: R<1>;
	let mut v302: u32;
	let mut v365: u32;
	'b3: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v42 = add64(a2, splat64(28u64 as u64));
		v43 = lda_u32(v42, v3);
		v44 = ceq_r(v43, splat(2u32 as u32));
		v45 = v44;
		v46 = and_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v50 = lda_u32(add64(a2, splat64(32u64 as u64)), v46);
			v54 = lda_u32_o(add64(a1, cat_w(add_r(v50, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
			v56 = bsl_r(v46, cne_r(v54, splat(0u32 as u32)), v44);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v44;
			break 'b3;
		}
	}
	'b6: {
		v60 = v59;
		v61 = and_r(v3, v60);
		v62 = add64(a2, splat64(52u64 as u64));
		v63 = lda_u32(v62, v61);
		v66 = and_r(v59, cne_r(v63, splat(1u32 as u32)));
		v67 = and_r(v3, v66);
		v68 = any(&v67);
		if v68 {
			sta_u32_o(add64(a3, cat_w(a4, R([vdupq_n_u32(0); 1]))), v67, splat(4294967294u32 as u32));
			v73 = bsl_r(v67, splat(1u32 as u32), splat(0u32 as u32));
			v76 = v73;
			break 'b6;
		} else {
			v76 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b11: {
		v77 = lda_u32(v62, v3);
		v79 = cne_r(v77, splat(2u32 as u32));
		v80 = and_r(v3, v79);
		v81 = any(&v80);
		if v81 {
			'b12: {
				v83 = lda_u32(v42, v80);
				v85 = ceq_r(v83, splat(2u32 as u32));
				v86 = and_r(v80, v85);
				v87 = bic_r(v80, v85);
				v88 = any(&v86);
				if v88 {
					v98 = lda_u32(add64(a2, splat64(32u64 as u64)), v86);
					v102 = lda_u32_o(add64(a1, cat_w(add_r(v98, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					v105 = v102;
					break 'b12;
				} else {
					v105 = splat(v15 as u32);
					break 'b12;
				}
			}
			v109 = cat_w(R([{ let r = 0usize; vshlq_u32(and_r(bsl_r(v87, splat(0u32 as u32), v105), splat(1008u32 as u32)).0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1]));
			v110 = lda_u64(a2, v80);
			v111 = add64(a2, splat64(8u64 as u64));
			v112 = lda_u64(v111, v80);
			v113 = i3e31466506a2f09f(cx, fp.wrapping_add(12800), v80, a0, v110, v112, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v115, v116, v117) = (v80, v113, v76);
			'l14: loop {
				v118 = any(&v115);
				if v118 {
					v121 = cne_r(v116, splat(4294967295u32 as u32));
					v122 = and_r(v115, v121);
					v123 = any(&v122);
					if v123 {
						'b34: {
							v126 = lda_u32(v42, v122);
							v128 = lda_u32(add64(a2, splat64(32u64 as u64)), v122);
							v129 = i73ade79a61da5bb3(cx, fp.wrapping_add(12800), v122, a0, a1, v126, v128, v116);
							v130 = ceq_r(v129, R([vdupq_n_u32(0); 1]));
							v131 = v130;
							v132 = bic_r(v122, v131);
							v133 = any(&v132);
							if v133 {
								'b39: {
									v136 = lda_u32(v62, v132);
									v137 = ceq_r(v136, splat(1u32 as u32));
									v138 = v137;
									v139 = and_r(v132, v138);
									v140 = any(&v139);
									if v140 {
										v150 = lda_u32(add64(a0, splat64(180u64 as u64)), v139);
										v151 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(20480), v139, a0, v150, v116, splat(3u32 as u32));
										v153 = bsl_r(v139, eq64(v151, v109), v137);
										v156 = v153;
										break 'b39;
									} else {
										v156 = v137;
										break 'b39;
									}
								}
								v157 = bsl_r(v132, v156, v130);
								v143 = v157;
								break 'b34;
							} else {
								v143 = v130;
								break 'b34;
							}
						}
						'b48: {
							v144 = v143;
							v145 = and_r(v122, v144);
							v146 = bic_r(v122, v145);
							v147 = any(&v146);
							if v147 {
								v160 = clt_r(v117, splat(64u32 as u32));
								v161 = and_r(v146, v160);
								v162 = any(&v161);
								if v162 {
									sta_u32(add64(a3, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v117)), R([vdupq_n_u32(0); 1]))), v161, v116);
									v173 = bsl_r(v161, add_r(v117, splat(1u32 as u32)), v117);
									v165 = v173;
									break 'b48;
								} else {
									v165 = v117;
									break 'b48;
								}
							} else {
								v165 = v117;
								break 'b48;
							}
						}
						if v123 {
							v176 = lda_u64(a2, v122);
							v177 = lda_u64(v111, v122);
							v178 = add64(a0, splat64(180u64 as u64));
							v179 = lda_u32(v178, v122);
							v180 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(20480), v122, a0, v179, v116, splat(2u32 as u32));
							v181 = lda_u32(v178, v122);
							v182 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(20480), v122, a0, v181, v116, splat(3u32 as u32));
							v183 = i3e31466506a2f09f(cx, fp.wrapping_add(12800), v122, a0, v176, v177, splat(if false { u32::MAX } else { 0 }), v180, v182);
							(v115, v116, v117) = (v122, v183, v165);
							continue 'l14;
						} else {
							v91 = v165;
							break 'b11;
						}
					} else {
						v91 = v117;
						break 'b11;
					}
				} else {
					v91 = v117;
					break 'b11;
				}
			}
		} else {
			v91 = v76;
			break 'b11;
		}
	}
	v93 = clt_r(v91, splat(64u32 as u32));
	v94 = bic_r(v3, v93);
	v95 = bsl_r(v94, splat(64u32 as u32), v91);
	(v186, v187, v188) = (v3, 0u32, splat(0u32 as u32));
	'l13: loop {
		'b21: {
			v189 = any(&v186);
			if v189 {
				v198 = clt_r(splat(v187 as u32), v95);
				v199 = and_r(v186, v198);
				v200 = any(&v199);
				if v200 {
					'b30: {
						v207 = lda_u32(add64(a3, cat_w(add_r(a4, splat(4u32.wrapping_mul(v187) as u32)), R([vdupq_n_u32(0); 1]))), v199);
						v208 = if88d7a458a3a11fe(cx, fp.wrapping_add(12800), v199, a0, a1, a2, v207);
						v209 = i32975de5eda1ad70(cx, fp.wrapping_add(12800), v199, a0, a1, a2, v207);
						v210 = add_r(a4, splat(1688u32 as u32));
						v211 = 8u32.wrapping_mul(v187);
						v214 = add64(a3, cat_w(add_r(v210, splat(v211 as u32)), R([vdupq_n_u32(0); 1])));
						v215 = i780f8425db9b4fb6(cx, fp.wrapping_add(12800), v199, a0, a1, a2, v207);
						sta_u64(v214, v199, v215);
						sta_u64(add64(a3, cat_w(add_r(add_r(a4, splat(2200u32 as u32)), splat(v211 as u32)), R([vdupq_n_u32(0); 1]))), v199, v209);
						v225 = add64(a3, cat_w(add_r(add_r(a4, splat(2712u32 as u32)), splat(v187 as u32)), R([vdupq_n_u32(0); 1])));
						v226 = i68619ab233eca445(cx, fp.wrapping_add(12800), v199, a0, v209);
						v227 = v226;
						v228 = bic_r(v199, v227);
						sta_u8(v225, v199, and_r(bsl_r(v228, splat(0u32 as u32), splat(1u32 as u32)), splat(0xff)));
						v234 = cgt_r(add_r(v188, v208), splat(128u32 as u32));
						v235 = and_r(v199, v234);
						v236 = any(&v235);
						if v236 {
							v242 = add64(a3, cat_w(add_r(add_r(a4, splat(256u32 as u32)), splat(v187 as u32)), R([vdupq_n_u32(0); 1])));
							sta_u8(v242, v235, splat(((255u32 as u8)) as u32));
							v247 = v235;
							break 'b30;
						} else {
							v247 = v12;
							break 'b30;
						}
					}
					'b43: {
						v248 = bic_r(v199, v247);
						v249 = any(&v248);
						if v249 {
							v254 = add64(a3, cat_w(add_r(add_r(a4, splat(256u32 as u32)), splat(v187 as u32)), R([vdupq_n_u32(0); 1])));
							sta_u8(v254, v248, and_r(v208, splat(0xff)));
							v260 = add64(a3, cat_w(add_r(add_r(a4, splat(320u32 as u32)), splat(v187 as u32)), R([vdupq_n_u32(0); 1])));
							sta_u8(v260, v248, and_r(v188, splat(0xff)));
							(v267, v268, v269) = (v248, 0u32, v188);
							'l42: loop {
								v270 = any(&v267);
								if v270 {
									v273 = clt_r(splat(v268 as u32), v208);
									v274 = and_r(v267, v273);
									v275 = any(&v274);
									if v275 {
										v278 = fla((fp as u64).wrapping_add(11520), 8);
										{ let o = ld64n((fp as u64).wrapping_add(11520) as u64); st64n((fp as u64).wrapping_add(11520) as u64, bsl_w(v274, splat64((0i64 as i64) as u64), o)); }
										v280 = if1fcfe414d18a761(cx, fp.wrapping_add(12800), v274, a0, a1, a2, v207, splat(v268 as u32), v278);
										v284 = add64(a3, cat_w(add_r(add_r(a4, splat(384u32 as u32)), v269), R([vdupq_n_u32(0); 1])));
										v286 = ceq_r(v280, splat(0u32 as u32));
										v287 = bic_r(v274, v286);
										sta_u8(v284, v274, and_r(bsl_r(v287, v280, splat(254u32 as u32)), splat(0xff)));
										v291 = add_r(a4, splat(512u32 as u32));
										v295 = add64(a3, cat_w(add_r(v291, mul_r(splat(8u32 as u32), v269)), R([vdupq_n_u32(0); 1])));
										v296 = ld64n((fp as u64).wrapping_add(11520) as u64);
										sta_u64(v295, v274, v296);
										v299 = bsl_r(v274, add_r(v269, splat(1u32 as u32)), v269);
										if v275 {
											v302 = v268.wrapping_add(1u32);
											(v267, v268, v269) = (v274, v302, v299);
											continue 'l42;
										} else {
											v265 = v299;
											break 'b43;
										}
									} else {
										v265 = v269;
										break 'b43;
									}
								} else {
									v265 = v269;
									break 'b43;
								}
							}
						} else {
							v265 = v188;
							break 'b43;
						}
					}
					if v200 {
						v305 = v187.wrapping_add(1u32);
						(v186, v187, v188) = (v199, v305, v265);
						continue 'l13;
					} else {
						break 'b21;
					}
				} else {
					break 'b21;
				}
			} else {
				break 'b21;
			}
		}
		'b31: {
			v191 = i1164bf405aba4365(cx, fp.wrapping_add(12800), v3, a0, a1, a2);
			v193 = cgt_r(v191, splat(16u32 as u32));
			v194 = and_r(v3, v193);
			v195 = any(&v194);
			if v195 {
				v310 = add64(a3, cat_w(add_r(a4, splat(1536u32 as u32)), R([vdupq_n_u32(0); 1])));
				sta_u8_o(v310, v194, splat(((255u32 as u8)) as u32));
				(v315, v316) = (v194, v91);
				break 'b31;
			} else {
				(v315, v316) = (v12, splat(v15 as u32));
				break 'b31;
			}
		}
		'b45: {
			v317 = bic_r(v3, v315);
			v318 = any(&v317);
			if v318 {
				v322 = add64(a3, cat_w(add_r(a4, splat(1536u32 as u32)), R([vdupq_n_u32(0); 1])));
				sta_u8_o(v322, v317, and_r(v191, splat(0xff)));
				(v329, v330) = (v317, 0u32);
				'l44: loop {
					'b61: {
						v331 = any(&v329);
						if v331 {
							v336 = clt_r(splat(v330 as u32), v191);
							v337 = and_r(v329, v336);
							v338 = any(&v337);
							if v338 {
								v341 = fla((fp as u64).wrapping_add(10752), 8);
								{ let o = ld64n((fp as u64).wrapping_add(10752) as u64); st64n((fp as u64).wrapping_add(10752) as u64, bsl_w(v337, splat64((0i64 as i64) as u64), o)); }
								v343 = i4b4bc7232ee53740(cx, fp.wrapping_add(12800), v337, a0, a1, a2, v330, v341);
								v347 = add64(a3, cat_w(add_r(add_r(a4, splat(1544u32 as u32)), splat(v330 as u32)), R([vdupq_n_u32(0); 1])));
								v349 = ceq_r(v343, splat(0u32 as u32));
								v350 = bic_r(v337, v349);
								sta_u8(v347, v337, and_r(bsl_r(v350, v343, splat(254u32 as u32)), splat(0xff)));
								v354 = add_r(a4, splat(1560u32 as u32));
								v358 = add64(a3, cat_w(add_r(v354, splat(8u32.wrapping_mul(v330) as u32)), R([vdupq_n_u32(0); 1])));
								v359 = ld64n((fp as u64).wrapping_add(10752) as u64);
								sta_u64(v358, v337, v359);
								v361 = bic_r(v337, v315);
								v362 = any(&v361);
								if v362 {
									v365 = v330.wrapping_add(1u32);
									(v329, v330) = (v361, v365);
									continue 'l44;
								} else {
									break 'b61;
								}
							} else {
								break 'b61;
							}
						} else {
							break 'b61;
						}
					}
					v333 = bsl_r(v317, v91, v316);
					v327 = v333;
					break 'b45;
				}
			} else {
				v327 = v316;
				break 'b45;
			}
		}
		return v327;
	}
}

/// `wv_add64s`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d3a566465d17d4f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	v2 = k;
	v8 = a2;
	v9 = lo::<1, 2>(v8);
	v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
	v12 = { let mut b = bits(&v2); let mut o = [0; 16]; if b != 0 { let _ix = words1(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words1(v9);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
	v14 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v17 = clt_r(add_r(v12, v9), v12);
	v18 = bic_r(v2, v17);
	v20 = add_r(v14, bsl_r(v18, splat(0u32 as u32), splat(1u32 as u32)));
	v22 = cne_r(v20, splat(0u32 as u32));
	v23 = and_r(v2, v22);
	v24 = any(&v23);
	if v24 {
		{ let mut b = bits(&v23); if b != 0 { let _ix = words1(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)).wrapping_add(4u64); let xs = words1(v20);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
		return ;
	} else {
		return ;
	}
}

/// `ch_has_var`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d65810644309adc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: i64, a3: i64, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v30: R<1>;
	let mut v55: u32;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v15 = false;
	v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v18 = ib1c45eee33ebe147(cx, fp.wrapping_add(17408), v2, a0, v17, a4, 2u32);
	v19 = ib1c45eee33ebe147(cx, fp.wrapping_add(17408), v2, a0, v17, a4, 3u32);
	v20 = id7c64e627b6b7f5f(cx, fp.wrapping_add(9728), v2, a0, a2, a3, v18, v19);
	(v22, v23, v24, v25) = (v2, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), v20);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					v39 = fla((fp as u64).wrapping_add(8704), 8);
					v40 = ib56d2e35cdc7a906(cx, fp.wrapping_add(9728), v35, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, splat(v23 as u32), v39);
					v41 = ceq_r(v40, splat(1u32 as u32));
					v42 = v41;
					v43 = and_r(v35, v42);
					v44 = ld64n((fp as u64).wrapping_add(8704) as u64);
					v47 = and_r(v41, eq64(v44, a5));
					v48 = and_r(v35, v47);
					v49 = bsl_r(v48, splat(if true { u32::MAX } else { 0 }), v24);
					v50 = orr_r(v25, v48);
					v51 = bic_r(v35, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v28, v29) = (v50, v49);
						break 'b6;
					}
				} else {
					(v28, v29) = (v25, v24);
					break 'b6;
				}
			} else {
				(v28, v29) = (v25, v24);
				break 'b6;
			}
		}
		v30 = bic_r(v2, v28);
		return bsl_r(v30, splat(if false { u32::MAX } else { 0 }), v29);
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d763e698459c915(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let mut b = bits(&v1); let mut o = [0; 16]; if b != 0 { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i890bf98c898ed151(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_xsame`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d96107606ff19fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32, a13: u32) -> bool {
	let mut v3: R<1>;
	let mut v23: u64;
	let mut v24: bool;
	let mut v50: bool;
	let mut v28: u64;
	let mut v29: u32;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v71: bool;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: bool;
	let mut v67: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v83: bool;
	'b3: {
		v3 = k;
		v23 = (fp as u64).wrapping_add(10496);
		v24 = i6cd84d9e57f0367a(cx, fp.wrapping_add(12800), v3, a1, a4, a6, a11, a12, a13, v23);
		if ((!v24)) {
			v50 = false;
			break 'b3;
		} else {
			v28 = (fp as u64).wrapping_add(10512);
			v29 = (((v28 as u64)) as *const u32).read_unaligned();
			if ((v29 != a10)) {
				v50 = false;
				break 'b3;
			} else {
				v33 = (fp as u64).wrapping_add(10500);
				v34 = (((v33 as u64)) as *const u32).read_unaligned();
				if ((v34 != a9)) {
					v50 = false;
					break 'b3;
				} else {
					'b10: {
						v39 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v46 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v39.wrapping_mul(a11).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v47 = i09f775682f7a3f4e(cx, fp.wrapping_add(12800), v3, a1, v46, a12);
						v48 = (0u32 < a9);
						if v48 {
							v71 = true;
							break 'b10;
						} else {
							v71 = v48;
							break 'b10;
						}
					}
					if v71 {
						v52 = 0u32;
						'l13: loop {
							v53 = (fp as u64).wrapping_add(22272);
							v54 = (fp as u64).wrapping_add(59904);
							v55 = v53.wrapping_sub(v54);
							ie37bba28a353b905(cx, fp.wrapping_add(32256), v3, a0, a1, a2, a3, a4, a5, a6, v55);
							v59 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v52)));
							v61 = icb4d77e0affa92c5(cx, fp.wrapping_add(32256), v3, v53, a7, a8.wrapping_add(v59));
							ie37bba28a353b905(cx, fp.wrapping_add(32256), v3, a0, a1, a2, a3, a4, a5, a6, v55);
							v64 = icb4d77e0affa92c5(cx, fp.wrapping_add(32256), v3, v53, a11, v47.wrapping_add(v59));
							v66 = (words1(eq64(v61, v64))[first(&v3) & 15] != 0);
							v67 = any(&v3);
							if v67 {
								v75 = v52.wrapping_add(1u32);
								if v67 {
									'b20: {
										v78 = (v75 < a9);
										if v78 {
											v83 = v66;
											break 'b20;
										} else {
											v83 = v78;
											break 'b20;
										}
									}
									if v83 {
										v52 = v75;
										continue 'l13;
									} else {
										v50 = v66;
										break 'b3;
									}
								} else {
									v50 = v66;
									break 'b3;
								}
							} else {
								v50 = v66;
								break 'b3;
							}
						}
					} else {
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d982350b62235c8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v7 = ia553c1569e802ad2(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v8 = lda_u64(a1, v3);
		v10 = lda_u32_o(add64(v8, splat64(424u64 as u64)), v3);
		v12 = ne64(v7, cat_w(v10, R([vdupq_n_u32(0); 1])));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v14);
			v19 = lda_u32_o(add64(v17, splat64(420u64 as u64)), v14);
			v22 = bsl_r(v14, ne64(v7, cat_w(v19, R([vdupq_n_u32(0); 1]))), v12);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v12;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a1, v27);
			v32 = lda_u32_o(add64(v30, splat64(428u64 as u64)), v27);
			v35 = bsl_r(v27, ne64(v7, cat_w(v32, R([vdupq_n_u32(0); 1]))), v25);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v25;
			break 'b6;
		}
	}
	return v38;
}

/// `src_written`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da1e25d5c7dee03(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ddf26122bc9f811(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64) {
	let mut v7: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: u32;
	let mut v81: u32;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v93: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v161: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	'b3: {
		v7 = k;
		v52 = fla((fp as u64).wrapping_add(11520), 20);
		v53 = (l64(a1)[first(&v7) & 15] as u64);
		v55 = eq64(a1, splat64(v53 as u64));
		v56 = bic_r(v7, v55);
		v57 = any(&v56);
		if v57 {
			v59 = (fp as u64).wrapping_add(11520);
			v60 = (fp as u64).wrapping_add(27136);
			i295a5688b184c3af(cx, fp.wrapping_add(17408), v7, a1, v59.wrapping_sub(v60));
			break 'b3;
		} else {
			v64 = (fp as u64).wrapping_add(11520);
			v65 = (fp as u64).wrapping_add(27136);
			i12a18a083a27f78d(cx, fp.wrapping_add(17408), v7, v53, v64.wrapping_sub(v65));
			break 'b3;
		}
	}
	'b6: {
		v70 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(0u64)) as *const u8, iota(0), 20);
		v72 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(8u64)) as *const u8, iota(0), 20);
		v74 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(12u64)) as *const u8, iota(0), 20);
		v76 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
		v78 = mul_r(add_r(v70, v72), a2);
		v79 = (!63u32);
		v81 = ((383u32 & v79)).wrapping_add(4194304u32);
		v84 = R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v76, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
		v88 = and_r(add_r(add_r(splat(v81 as u32), mul_r(splat(8u32 as u32), v76)), splat(63u32 as u32)), splat(v79 as u32));
		v93 = and_r(add_r(add_r(v88, mul_r(splat(8u32 as u32), add_r(v84, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v79 as u32));
		v100 = and_r(add_r(add_r(v93, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R([{ let r = 0usize; vshlq_u32(v76.0[r], vdupq_n_s32(-10)) }]), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v79 as u32));
		v104 = and_r(add_r(add_r(v100, mul_r(splat(8u32 as u32), v78)), splat(63u32 as u32)), splat(v79 as u32));
		v105 = mul_r(splat(4u32 as u32), v78);
		v108 = and_r(add_r(add_r(v104, v105), splat(63u32 as u32)), splat(v79 as u32));
		v111 = and_r(add_r(add_r(v108, v105), splat(63u32 as u32)), splat(v79 as u32));
		v112 = add64(a1, splat64(184u64 as u64));
		v113 = lda_u64(v112, v7);
		v115 = lda_u32_o(add64(v113, splat64(0u64 as u64)), v7);
		v116 = lda_u64(v112, v7);
		v118 = lda_u32_o(add64(v116, splat64(12u64 as u64)), v7);
		v119 = add_r(a2, splat(128u32 as u32));
		v121 = R([{ let r = 0usize; vshlq_u32(sub_r(v119, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)) }]);
		v122 = R([{ let r = 0usize; vshlq_u32(v119.0[r], vdupq_n_s32(-7)) }]);
		v124 = ceq_r(v118, splat(2u32 as u32));
		v125 = bic_r(v7, v124);
		v129 = bsl_r(v125, splat(1u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
		v131 = ceq_r(v118, splat(0u32 as u32));
		v132 = bic_r(v7, v131);
		v135 = bsl_r(v132, add_r(v115, mul_r(splat(2u32 as u32), v72)), splat(0u32 as u32));
		v137 = mul_r(mul_r(splat(2u32 as u32), v115), v129);
		v138 = any(&v125);
		if v138 {
			v140 = mul_r(splat(4u32 as u32), v115);
			v143 = bsl_r(v125, add_r(v140, mul_r(splat(6u32 as u32), v74)), v137);
			v146 = v143;
			break 'b6;
		} else {
			v146 = v137;
			break 'b6;
		}
	}
	v151 = and_r(add_r(add_r(v111, mul_r(mul_r(splat(384u32 as u32), v135), v121)), splat(63u32 as u32)), splat(v79 as u32));
	v156 = and_r(add_r(add_r(v151, mul_r(mul_r(splat(768u32 as u32), v135), v129)), splat(63u32 as u32)), splat(v79 as u32));
	v161 = and_r(add_r(add_r(v156, mul_r(mul_r(splat(128u32 as u32), v74), v122)), splat(63u32 as u32)), splat(v79 as u32));
	v165 = and_r(add_r(add_r(v161, mul_r(splat(256u32 as u32), v74)), splat(63u32 as u32)), splat(v79 as u32));
	v166 = mul_r(splat(4u32 as u32), v72);
	v171 = and_r(add_r(add_r(v165, mul_r(v166, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v79 as u32));
	v176 = and_r(add_r(add_r(v171, mul_r(mul_r(splat(8u32 as u32), v72), a2)), splat(63u32 as u32)), splat(v79 as u32));
	v177 = add_r(v176, splat(64u32 as u32));
	v181 = and_r(add_r(add_r(v177, mul_r(splat(32u32 as u32), v146)), splat(63u32 as u32)), splat(v79 as u32));
	v182 = fla((fp as u64).wrapping_add(13824), 104);
	v183 = add64(splat64(a3 as u64), v182);
	stj_u64(v7, a0, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v81 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v88, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v93, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v100, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v104, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v108, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v181, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v111, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v151, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v156, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v161, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v165, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v171, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v176, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, a2, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v115, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v118, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v74, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v72, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v70, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v121, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v122, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v129, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v135, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `po_subset`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e9f7276d614d763(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v16: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: u32;
	v2 = k;
	(v11, v12, v13) = (v2, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(splat(v12 as u32), a2);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v28 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), splat(v12 as u32)), R([vdupq_n_u32(0); 1]))), v20);
					v33 = ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v28, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
					v34 = and_r(v20, v33);
					v37 = bsl_r(v34, orr_r(v13, splat(1u32.wrapping_shl(v12 as u32) as u32)), v13);
					if v21 {
						v40 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v20, v40, v37);
						continue 'l1;
					} else {
						v16 = v37;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ed22fbbe803aa22(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i4667aac400f50025(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = i4f883250c1c0d909(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i6ac58c6ae4116f6d(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ee17035c7f7c3a8(cx: &Cx, fp: *mut u8, k: R<1>) {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ee19d14607ee515(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i2f0f15fa8d13abcc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f2015cd5a109b93(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
	v15 = add_r(splat(376u32 as u32), a2);
	v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
	v21 = cne_r(v18, splat(0u32 as u32));
	v22 = and_r(v0, v21);
	v23 = bic_r(v0, v21);
	v24 = cat_w(a1, R([vdupq_n_u32(0); 1]));
	v29 = lda_u64_o(add64(splat64(a0 as u64), add64(v14, mul64(splat64(8u64 as u64), v24))), v22);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v14, mul64(splat64(4u64 as u64), v24))), v23);
	return bsl_w(v23, sx64(v34), v29);
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f3ea33d2b2fec7f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ie7b2c751f4eb943e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5a99f493794a90(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = iae93df420e2e78ac(cx, fp.wrapping_add(2048), v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, ({ let w0 = l64(v73); let w1 = l64(a0); let mut _o = [0u64; 16]; let mut _m = bits(&v37); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

