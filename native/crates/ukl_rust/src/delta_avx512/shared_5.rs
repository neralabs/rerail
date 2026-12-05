//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a9641871f008615(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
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
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v61, v114);
							if v116 {
								v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 16], &v115, 176);
								v149 = (((v142.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v150 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v149 as u32));
								v152 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v153 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v152 as u32));
								v155 = (((v142.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v156 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v155 as u32));
								v158 = (((v142.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v159 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v158 as u32));
								v161 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v162 = (l64(v150)[first(&v115) & 15] as u64);
								v163 = (l64(v153)[first(&v115) & 15] as u64);
								v164 = (l64(v156)[first(&v115) & 15] as u64);
								v165 = (l64(v159)[first(&v115) & 15] as u64);
								v166 = i7270e103039ec035(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v162, v163, v164, v165, v161);
								v169 = v166;
								break 'b25;
							} else {
								v169 = v44;
								break 'b25;
							}
						}
						v171 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v169 as u32)))[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v171);
						if v62 {
							v174 = v85.wrapping_add(1u32);
							if v62 {
								if ((v174 < v47)) {
									v85 = v174;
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

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ac1a45e35521c25(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b0e408776ad1d64(cx: Cx) {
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
	i7e3c9b052602f604(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b22a6ab8b08746c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b356250f9241345(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v52: R<2>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(v24, cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v52 = bsl_w(v43, mul64(v24, splat64(16u64 as u64)), v24);
								(v23, v24, v25) = (v43, v52, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = i17f594a1b0a79e33(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b4ae1c1e4d6a888(cx: Cx) {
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
	i46992657ac54ba04(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b83eb3b3e29cbb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1) & 15] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v27);
					i04f1fd60992acbad(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd151574423c9cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v216: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v219: R<2>;
	let mut v221: R<2>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(107008);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v114 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v68, v71, true);
				v116 = fla((cx.fp as u64).wrapping_add(110080), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(110080), &v101, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v101, 216);
				v119 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v121);
				v123 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v122, v124);
				v127 = fla((cx.fp as u64).wrapping_add(93184), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(93184), &v101, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v101, 64);
				v130 = (((v120 as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v130);
				v132 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v134 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v134);
				v136 = fla((cx.fp as u64).wrapping_add(90112), 64);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v138 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v101);
				v141 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v135 as u64), v113, v140);
				v143 = fla((cx.fp as u64).wrapping_add(116224), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(116224), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(0u64 as u64)), v101);
				v151 = clt_r(v82, v149);
				v152 = and_r(v101, v151);
				v153 = any(&v152);
				if v153 {
					ie3d117069d0fb645(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v152, v113, v119, v82);
					i1bb24103d676bb9e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v152, v113, v119, v82);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v160 = fla((cx.fp as u64).wrapping_add(44800), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
				v162 = fla((cx.fp as u64).wrapping_add(105984), 216);
				cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(105984), &v101, 216);
				v164 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
				v165 = fla((cx.fp as u64).wrapping_add(51712), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
				cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(105984), &v101, 216);
				v169 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v170 = add_r(v164, v169);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(4u64 as u64)), v101);
				v177 = clt_r(v82, mul_r(v170, v174));
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(58624), 480);
					ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, splat64(v131 as u64));
					v183 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(127488), &v178, 480);
					ib24c268dd0d075e9(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, splat64(v131 as u64), v132, v181, v82);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(20152), 216);
			v189 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 216);
			v190 = i9fb1d658080966a8(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v189);
			cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
			v192 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
			v194 = lda_u32(add64(v192, splat64(4u64 as u64)), v101);
			v197 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v194, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v199, v200) = (v101, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v201 = any(&v199);
					if v201 {
						v210 = clt_r(v200, v197);
						v211 = and_r(v199, v210);
						v212 = any(&v211);
						if v212 {
							v216 = bsl_r(v211, mul_r(v200, splat(2u32 as u32)), v200);
							(v199, v200) = (v211, v216);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v205 = clt_r(v82, mul_r(v190, v200));
				v206 = and_r(v101, v205);
				v207 = any(&v206);
				if v207 {
					v219 = fla((cx.fp as u64).wrapping_add(73984), 480);
					ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v206, v113, splat64(v131 as u64));
					v221 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(73984), (cx.fp as u64).wrapping_add(127488), &v206, 480);
					i9bbfa3de7de6073a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v206, v113, splat64(v131 as u64), v219, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c0f598197c5f4cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v58, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v58, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v58, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v58, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v140 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v112, 176);
								v143 = (((v139.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v144 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v112, v140, splat(v143 as u32));
								v146 = lda_u32(add64(v144, splat64(452u64 as u64)), v112);
								v149 = v146;
								break 'b25;
							} else {
								v149 = splat(v43 as u32);
								break 'b25;
							}
						}
						v151 = (words1(bsl_r(v134, splat(0u32 as u32), v149))[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v89, a3, v151);
						if v59 {
							v154 = v82.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									v82 = v154;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c21385287542a36(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `ch_maps_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c617d972c27c76f(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v25: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: u32;
	'b4: {
		v1 = k;
		v10 = a1.wrapping_add(48u32);
		v14 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v14)) {
			(v17, v18, v19) = (v10, 0u32, 0u32);
			'l3: loop {
				'b7: {
					v22 = (((a0.wrapping_add(((v17 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v22 == 9u32)) {
						v29 = v18.wrapping_add(1u32);
						v32 = v29;
						break 'b7;
					} else {
						v32 = v18;
						break 'b7;
					}
				}
				v36 = (((a0.wrapping_add(((v17.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v43 = v19.wrapping_add(1u32);
					if v41 {
						if ((v43 < v14)) {
							(v17, v18, v19) = (v40, v32, v43);
							continue 'l3;
						} else {
							v25 = v32;
							break 'b4;
						}
					} else {
						v25 = v32;
						break 'b4;
					}
				} else {
					v25 = v32;
					break 'b4;
				}
			}
		} else {
			v25 = 0u32;
			break 'b4;
		}
	}
	return v25;
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c709b542a8aca15(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v161: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: R<1>;
	let mut v185: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(53760);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let i = words1(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29696)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v119 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v120 = ia51ba20d82ff8711(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(36864);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(31232), 152);
				zrob((cx.fp as u64).wrapping_add(31232), &v104, 152);
				zro(at((cx.fp as u64).wrapping_add(31232), iota(0), 152), &v104, 36);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(31268), 152);
				zro(at((cx.fp as u64).wrapping_add(31268), iota(0), 152), &v104, 36);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31268)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(31304), 152);
				zro(at((cx.fp as u64).wrapping_add(31304), iota(0), 152), &v104, 72);
				{ let i = words1(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(31304)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(31376), 152);
				{ let i = words1(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(31376)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(31380), 152);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(31380)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v105 {
					v154 = 0u32;
					'l13: loop {
						v155 = add64(v135, splat64(36u64 as u64));
						v156 = (v154 as u64);
						v157 = v156.wrapping_mul(4u64);
						v158 = add64(v155, splat64(v157 as u64));
						v161 = 436u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32)));
						v165 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v85), splat(v154 as u32))));
						v168 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v165), 1);
						{ let i = words1(iota(0)); stj_u32(v104, v168, |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(36u64).wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v170 = add64(v135, splat64(72u64 as u64));
						v171 = v156.wrapping_mul(8u64);
						v172 = add64(v170, splat64(v171 as u64));
						v177 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v177);
						{ let i = words1(iota(0)); stj_u64(v104, splat64(v178 as u64), |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(72u64).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						if v105 {
							v185 = v154.wrapping_add(1u32);
							if v105 {
								if ((v185 < 9u32)) {
									v154 = v185;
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
			v181 = i0c9b1273f54412e2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c902ac755b93c55(cx: Cx) {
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
	i21e98d949d3fbedb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c9b1273f54412e2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v301: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v328: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v388: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: i64;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v627: bool;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v474: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: u32;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: i64;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: i64;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: i64;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v546: bool;
	let mut v675: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: u32;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v594: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v53 = i3d922ae18dd8627f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = ib5de9f662bc50873(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v55, a0, a1, a2, a3);
			(v61, v62) = (v55, v58);
			break 'b3;
		} else {
			(v61, v62) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b9: {
				v66 = i1f13fa9688dbd3c9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v63, a0, a2);
				v69 = cne_r(and_r(v66, splat(65535u32 as u32)), splat(21u32 as u32));
				v70 = and_r(v63, v69);
				v71 = any(&v70);
				if v71 {
					sta_u32(a3, v70, a2);
					v77 = bsl_r(v70, splat(4u32 as u32), v62);
					v78 = orr_r(v61, v70);
					(v81, v82) = (v78, v77);
					break 'b9;
				} else {
					(v81, v82) = (v61, v62);
					break 'b9;
				}
			}
			v83 = bic_r(v63, v81);
			v84 = any(&v83);
			if v84 {
				v86 = add64(a0, splat64(8u64 as u64));
				v87 = lda_u64(v86, v83);
				v88 = add64(a0, splat64(40u64 as u64));
				v89 = lda_u64(v86, v83);
				v90 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v83, v87, v88, v89, a2);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = i1f13fa9688dbd3c9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v108, a0, v94);
								v117 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = ic0e50d008ccc6053(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v126, a0, a2, v94);
									v131 = bsl_r(v126, v130, v94);
									(v93, v94, v95, v96) = (v126, v131, v125, v123);
									continue 'l12;
								} else {
									(v99, v100) = (v125, v123);
									break 'b17;
								}
							} else {
								(v99, v100) = (v95, v96);
								break 'b17;
							}
						} else {
							(v99, v100) = (v95, v96);
							break 'b17;
						}
					}
					'b22: {
						v102 = cne_r(v99, splat(1u32 as u32));
						v103 = and_r(v83, v102);
						v104 = any(&v103);
						if v104 {
							sta_u32(a3, v103, a2);
							v135 = bsl_r(v103, splat(5u32 as u32), v82);
							v136 = orr_r(v81, v103);
							(v139, v140) = (v136, v135);
							break 'b22;
						} else {
							(v139, v140) = (v81, v82);
							break 'b22;
						}
					}
					v141 = bic_r(v83, v139);
					v142 = any(&v141);
					if v142 {
						'b27: {
							v144 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v141, a0, v100, 29u32);
							v146 = cne_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v141, v146);
							v148 = any(&v147);
							if v148 {
								sta_u32(a3, v147, v100);
								v152 = bsl_r(v147, splat(6u32 as u32), v140);
								v153 = orr_r(v139, v147);
								(v156, v157) = (v153, v152);
								break 'b27;
							} else {
								(v156, v157) = (v139, v140);
								break 'b27;
							}
						}
						v158 = bic_r(v141, v156);
						v159 = any(&v158);
						if v159 {
							'b32: {
								v161 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v158, a0, a2, 28u32);
								v163 = cne_r(v161, splat(4294967295u32 as u32));
								v164 = and_r(v158, v163);
								v165 = any(&v164);
								if v165 {
									sta_u32(a3, v164, a2);
									v169 = bsl_r(v164, splat(7u32 as u32), v157);
									v170 = orr_r(v156, v164);
									(v173, v174) = (v170, v169);
									break 'b32;
								} else {
									(v173, v174) = (v156, v157);
									break 'b32;
								}
							}
							v175 = bic_r(v158, v173);
							v176 = any(&v175);
							if v176 {
								v178 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v179 = iab1bed52c3253528(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v175, a0, v100, v178, a3);
								v181 = cne_r(v179, splat(4294967295u32 as u32));
								v182 = and_r(v175, v181);
								v183 = bsl_r(v182, v179, v174);
								v184 = orr_r(v173, v182);
								v185 = bic_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b39: {
										v189 = add64(a0, splat64(176u64 as u64));
										v190 = lda_u64(v189, v185);
										v191 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v192 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v185, a1, 0u32, v190, v191, v192, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v194 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v185, a0, v100, 30u32);
										v196 = cne_r(v194, splat(4294967295u32 as u32));
										v197 = and_r(v185, v196);
										v198 = any(&v197);
										if v198 {
											v201 = ie4c426b4a29b2d2b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a1, a2, splat((-1i64 as i32) as u32), v194, a3);
											v203 = cne_r(v201, splat(4294967295u32 as u32));
											v204 = and_r(v197, v203);
											v205 = bsl_r(v204, v201, v183);
											v206 = orr_r(v184, v204);
											(v209, v210) = (v206, v205);
											break 'b39;
										} else {
											(v209, v210) = (v184, v183);
											break 'b39;
										}
									}
									v211 = bic_r(v185, v209);
									v212 = any(&v211);
									if v212 {
										v214 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v211, a0, a2, 27u32);
										v216 = ceq_r(v214, splat(4294967295u32 as u32));
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(4294967295u32 as u32), v210);
										v219 = orr_r(v209, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											'b46: {
												v224 = i1f13fa9688dbd3c9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v220, a0, v214);
												v227 = cne_r(and_r(v224, splat(65535u32 as u32)), splat(23u32 as u32));
												v228 = and_r(v220, v227);
												v229 = any(&v228);
												if v229 {
													sta_u32(a3, v228, v214);
													v233 = bsl_r(v228, splat(8u32 as u32), v218);
													v234 = orr_r(v219, v228);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v219, v218);
													break 'b46;
												}
											}
											v239 = bic_r(v220, v237);
											v240 = any(&v239);
											if v240 {
												v242 = lda_u64(v86, v239);
												v243 = lda_u64(v86, v239);
												v244 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v239, v242, v88, v243, v214);
												(v247, v248, v249, v250, v251) = (v239, v244, v237, splat((0i64 as i32) as u32), v238);
												'l49: loop {
													'b54: {
														v252 = any(&v247);
														if v252 {
															v260 = cne_r(v248, splat(4294967295u32 as u32));
															v261 = and_r(v247, v260);
															v262 = any(&v261);
															if v262 {
																'b59: {
																	v265 = i8b1489a4c1e0d71c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v261, a0, v248);
																	v267 = ceq_r(v265, R([vdupq_n_u32(0); 1]));
																	v268 = and_r(v261, v267);
																	v269 = bic_r(v261, v268);
																	v270 = bic_r(v269, v249);
																	v271 = any(&v270);
																	if v271 {
																		'b60: {
																			v274 = i1f13fa9688dbd3c9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v270, a0, v248);
																			v275 = and_r(v274, splat(65535u32 as u32));
																			v277 = ceq_r(v275, splat(25u32 as u32));
																			v278 = and_r(v270, v277);
																			v279 = bic_r(v270, v277);
																			v280 = any(&v278);
																			if v280 {
																				v290 = lda_u64(add64(a0, splat64(184u64 as u64)), v278);
																				v291 = i232acd55ff195340(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v278, a0, a1, a2, v250, v290, v248, a3);
																				v293 = cne_r(v291, splat(4294967295u32 as u32));
																				v294 = and_r(v278, v293);
																				v295 = bsl_r(v294, v291, v251);
																				v296 = orr_r(v249, v294);
																				(v299, v300) = (v295, v296);
																				break 'b60;
																			} else {
																				(v299, v300) = (v251, v249);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v301 = any(&v279);
																			if v301 {
																				'b70: {
																					v304 = ceq_r(v275, splat(26u32 as u32));
																					v305 = and_r(v279, v304);
																					v306 = bic_r(v279, v304);
																					v307 = any(&v305);
																					if v307 {
																						'b71: {
																							v319 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v305, a0, v248, 33u32);
																							v321 = ceq_r(v319, splat(4294967295u32 as u32));
																							v322 = and_r(v305, v321);
																							v323 = any(&v322);
																							if v323 {
																								sta_u32(a3, v322, v248);
																								v331 = bsl_r(v322, splat(9u32 as u32), v299);
																								v332 = orr_r(v300, v322);
																								(v335, v336) = (v332, v331);
																								break 'b71;
																							} else {
																								(v335, v336) = (v300, v299);
																								break 'b71;
																							}
																						}
																						v337 = bic_r(v305, v268);
																						v338 = bic_r(v337, v335);
																						v339 = any(&v338);
																						if v339 {
																							'b83: {
																								v341 = i1f13fa9688dbd3c9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v338, a0, v319);
																								v344 = cne_r(and_r(v341, splat(65535u32 as u32)), splat(25u32 as u32));
																								v345 = and_r(v338, v344);
																								v346 = any(&v345);
																								if v346 {
																									sta_u32(a3, v345, v319);
																									v350 = bsl_r(v345, splat(10u32 as u32), v336);
																									v351 = orr_r(v335, v345);
																									(v354, v355) = (v351, v350);
																									break 'b83;
																								} else {
																									(v354, v355) = (v335, v336);
																									break 'b83;
																								}
																							}
																							v356 = bic_r(v338, v268);
																							v357 = bic_r(v356, v354);
																							v358 = any(&v357);
																							if v358 {
																								v361 = lda_u64(add64(a0, splat64(192u64 as u64)), v357);
																								v362 = i232acd55ff195340(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v357, a0, a1, a2, v250, v361, v319, a3);
																								v364 = cne_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = bsl_r(v365, v362, v355);
																								v367 = orr_r(v354, v365);
																								(v326, v327) = (v366, v367);
																								break 'b70;
																							} else {
																								(v326, v327) = (v355, v354);
																								break 'b70;
																							}
																						} else {
																							(v326, v327) = (v336, v335);
																							break 'b70;
																						}
																					} else {
																						(v326, v327) = (v299, v300);
																						break 'b70;
																					}
																				}
																				v328 = any(&v306);
																				if v328 {
																					'b82: {
																						v371 = ceq_r(v275, splat(27u32 as u32));
																						v372 = and_r(v306, v371);
																						v373 = bic_r(v306, v371);
																						v374 = any(&v372);
																						if v374 {
																							'b84: {
																								v377 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v372, a0, v248, 35u32);
																								v379 = ceq_r(v377, splat(4294967295u32 as u32));
																								v380 = and_r(v372, v379);
																								v381 = any(&v380);
																								if v381 {
																									sta_u32(a3, v380, v248);
																									v391 = bsl_r(v380, splat(11u32 as u32), v326);
																									v392 = orr_r(v327, v380);
																									(v395, v396) = (v392, v391);
																									break 'b84;
																								} else {
																									(v395, v396) = (v327, v326);
																									break 'b84;
																								}
																							}
																							v397 = bic_r(v372, v268);
																							v398 = bic_r(v397, v395);
																							v399 = any(&v398);
																							if v399 {
																								'b93: {
																									v401 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v398, a0, v248, 36u32);
																									v403 = ceq_r(v401, splat(4294967295u32 as u32));
																									v404 = bic_r(v398, v403);
																									v405 = any(&v404);
																									if v405 {
																										v408 = i1f13fa9688dbd3c9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v404, a0, v401);
																										v410 = bsl_r(v404, and_r(v408, splat(65535u32 as u32)), splat(0u32 as u32));
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v414 = ceq_r(v413, splat(31u32 as u32));
																									v416 = orr_r(v414, ceq_r(v413, splat(32u32 as u32)));
																									v417 = v416;
																									v418 = and_r(v398, v417);
																									v419 = any(&v418);
																									if v419 {
																										v421 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v418, a0, v377);
																										v423 = lda_u64(add64(a0, splat64(216u64 as u64)), v418);
																										v425 = bsl_r(v418, eq64(v421, v423), v416);
																										v428 = v425;
																										break 'b96;
																									} else {
																										v428 = v416;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v429 = v428;
																									v430 = and_r(v398, v429);
																									v431 = any(&v430);
																									if v431 {
																										'b102: {
																											v433 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v430, a0, v248, 34u32);
																											v435 = ceq_r(v433, splat(4294967295u32 as u32));
																											v436 = and_r(v430, v435);
																											v437 = any(&v436);
																											if v437 {
																												sta_u32(a3, v436, v248);
																												v449 = bsl_r(v436, splat(12u32 as u32), v396);
																												v450 = orr_r(v395, v436);
																												(v453, v454) = (v450, v449);
																												break 'b102;
																											} else {
																												(v453, v454) = (v395, v396);
																												break 'b102;
																											}
																										}
																										v455 = bic_r(v430, v268);
																										v456 = bic_r(v455, v453);
																										v457 = any(&v456);
																										if v457 {
																											'b114: {
																												v459 = v414;
																												v460 = and_r(v456, v459);
																												v461 = bic_r(v456, v459);
																												v462 = any(&v460);
																												if v462 {
																													'b117: {
																														v465 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v460, a0, v401, 39u32);
																														v467 = ceq_r(v465, splat(4294967295u32 as u32));
																														v468 = and_r(v460, v467);
																														v469 = any(&v468);
																														if v469 {
																															sta_u32(a3, v468, v401);
																															v477 = bsl_r(v468, splat(16u32 as u32), v454);
																															v478 = orr_r(v453, v468);
																															(v481, v482) = (v478, v477);
																															break 'b117;
																														} else {
																															(v481, v482) = (v453, v454);
																															break 'b117;
																														}
																													}
																													v483 = bic_r(v460, v268);
																													v484 = bic_r(v483, v481);
																													v485 = any(&v484);
																													if v485 {
																														v487 = lda_u64(v189, v484);
																														v488 = sx64(v250);
																														v489 = ((-1i64 as i32) as i64);
																														v491 = lda_u64(add64(a0, splat64(208u64 as u64)), v484);
																														v492 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v465);
																														i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a1, 1u32, v487, v191, v488, splat64(v489 as u64), v491, v492);
																														v494 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v401, 30u32);
																														v496 = cne_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v484, v496);
																														v498 = any(&v497);
																														if v498 {
																															v501 = ie4c426b4a29b2d2b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v497, a0, a1, a2, v250, v494, a3);
																															v503 = cne_r(v501, splat(4294967295u32 as u32));
																															v504 = and_r(v497, v503);
																															v505 = bsl_r(v504, v501, v482);
																															v506 = orr_r(v481, v504);
																															(v472, v473) = (v505, v506);
																															break 'b114;
																														} else {
																															(v472, v473) = (v482, v481);
																															break 'b114;
																														}
																													} else {
																														(v472, v473) = (v482, v481);
																														break 'b114;
																													}
																												} else {
																													(v472, v473) = (v454, v453);
																													break 'b114;
																												}
																											}
																											'b126: {
																												v474 = any(&v461);
																												if v474 {
																													'b130: {
																														v509 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v461, a0, v401, 35u32);
																														v511 = ceq_r(v509, splat(4294967295u32 as u32));
																														v512 = and_r(v461, v511);
																														v513 = any(&v512);
																														if v513 {
																															sta_u32(a3, v512, v401);
																															v523 = bsl_r(v512, splat(17u32 as u32), v472);
																															v524 = orr_r(v473, v512);
																															(v527, v528) = (v524, v523);
																															break 'b130;
																														} else {
																															(v527, v528) = (v473, v472);
																															break 'b130;
																														}
																													}
																													v529 = bic_r(v461, v268);
																													v530 = bic_r(v529, v527);
																													v531 = any(&v530);
																													if v531 {
																														v533 = lda_u64(v189, v530);
																														v534 = sx64(v250);
																														v535 = ((-1i64 as i32) as i64);
																														v537 = lda_u64(add64(a0, splat64(208u64 as u64)), v530);
																														v538 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v530, a0, v509);
																														i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v530, a1, 1u32, v533, v191, v534, splat64(v535 as u64), v537, v538);
																														(v542, v543, v544, v545) = (v530, splat(0u32 as u32), v528, v527);
																														'l138: loop {
																															v546 = any(&v542);
																															if v546 {
																																v549 = clt_r(v543, splat(2u32 as u32));
																																v550 = and_r(v542, v549);
																																v551 = any(&v550);
																																if v551 {
																																	'b147: {
																																		v555 = ceq_r(v543, splat(0u32 as u32));
																																		v556 = bic_r(v550, v555);
																																		v558 = (words1(bsl_r(v556, splat(36u32 as u32), splat(34u32 as u32)))[first(&v550) & 15] as u32);
																																		v559 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v550, a0, v401, v558);
																																		v561 = ceq_r(v559, splat(4294967295u32 as u32));
																																		v562 = and_r(v550, v561);
																																		v563 = any(&v562);
																																		if v563 {
																																			sta_u32(a3, v562, v401);
																																			v567 = bsl_r(v562, splat(18u32 as u32), v544);
																																			v568 = orr_r(v545, v562);
																																			(v571, v572) = (v568, v567);
																																			break 'b147;
																																		} else {
																																			(v571, v572) = (v545, v544);
																																			break 'b147;
																																		}
																																	}
																																	'b150: {
																																		v573 = bic_r(v550, v571);
																																		v574 = any(&v573);
																																		if v574 {
																																			v576 = lda_u64(v189, v573);
																																			v577 = cat_w(v543, R([vdupq_n_u32(0); 1]));
																																			i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v573, a1, 2u32, v576, v191, v534, splat64(v535 as u64), v577, cat_w(v559, R([vdupq_n_u32(0); 1])));
																																			v580 = ie4d6e1428bdd9a85(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v573, a0, a1, v559, a3);
																																			v582 = cne_r(v580, splat(4294967295u32 as u32));
																																			v583 = and_r(v573, v582);
																																			v584 = bsl_r(v583, v580, v572);
																																			v585 = orr_r(v571, v583);
																																			(v588, v589) = (v585, v584);
																																			break 'b150;
																																		} else {
																																			(v588, v589) = (v571, v572);
																																			break 'b150;
																																		}
																																	}
																																	v590 = bic_r(v550, v588);
																																	v591 = any(&v590);
																																	if v591 {
																																		v594 = bsl_r(v590, add_r(v543, splat(1u32 as u32)), v543);
																																		(v542, v543, v544, v545) = (v590, v594, v589, v588);
																																		continue 'l138;
																																	} else {
																																		(v516, v517) = (v588, v589);
																																		break 'b126;
																																	}
																																} else {
																																	(v516, v517) = (v545, v544);
																																	break 'b126;
																																}
																															} else {
																																(v516, v517) = (v545, v544);
																																break 'b126;
																															}
																														}
																													} else {
																														(v516, v517) = (v527, v528);
																														break 'b126;
																													}
																												} else {
																													(v516, v517) = (v473, v472);
																													break 'b126;
																												}
																											}
																											v518 = bic_r(v456, v268);
																											v519 = bic_r(v518, v516);
																											v520 = any(&v519);
																											if v520 {
																												v597 = lda_u64(v189, v519);
																												v598 = sx64(v250);
																												v599 = ((-1i64 as i32) as i64);
																												i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v519, a1, 2u32, v597, v191, v598, splat64(v599 as u64), splat64(v599 as u64), cat_w(v433, R([vdupq_n_u32(0); 1])));
																												v602 = ie4d6e1428bdd9a85(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v519, a0, a1, v433, a3);
																												v604 = cne_r(v602, splat(4294967295u32 as u32));
																												v605 = and_r(v519, v604);
																												v606 = bsl_r(v605, v602, v517);
																												v607 = orr_r(v516, v605);
																												v608 = bic_r(v519, v607);
																												v610 = bsl_r(v608, add_r(v250, splat((1i64 as i32) as u32)), v250);
																												v611 = orr_r(v268, v608);
																												(v440, v441, v442, v443) = (v611, v607, v610, v606);
																												break 'b101;
																											} else {
																												(v440, v441, v442, v443) = (v268, v516, v250, v517);
																												break 'b101;
																											}
																										} else {
																											(v440, v441, v442, v443) = (v268, v453, v250, v454);
																											break 'b101;
																										}
																									} else {
																										(v440, v441, v442, v443) = (v268, v395, v250, v396);
																										break 'b101;
																									}
																								}
																								v444 = bic_r(v398, v440);
																								v445 = bic_r(v444, v441);
																								v446 = any(&v445);
																								if v446 {
																									v614 = lda_u64(v189, v445);
																									v615 = sx64(v442);
																									v616 = ((-1i64 as i32) as i64);
																									v618 = lda_u64(add64(a0, splat64(200u64 as u64)), v445);
																									v619 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v445, a0, v377);
																									i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v445, a1, 1u32, v614, v191, v615, splat64(v616 as u64), v618, v619);
																									(v623, v624, v625, v626) = (v445, splat(0u32 as u32), v443, v441);
																									'l107: loop {
																										v627 = any(&v623);
																										if v627 {
																											v630 = clt_r(v624, splat(2u32 as u32));
																											v631 = and_r(v623, v630);
																											v632 = any(&v631);
																											if v632 {
																												'b127: {
																													v636 = ceq_r(v624, splat(0u32 as u32));
																													v637 = bic_r(v631, v636);
																													v639 = (words1(bsl_r(v637, splat(36u32 as u32), splat(34u32 as u32)))[first(&v631) & 15] as u32);
																													v640 = i34c1122c9055d1fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v631, a0, v248, v639);
																													v642 = ceq_r(v640, splat(4294967295u32 as u32));
																													v643 = and_r(v631, v642);
																													v644 = any(&v643);
																													if v644 {
																														sta_u32(a3, v643, v248);
																														v648 = bsl_r(v643, splat(12u32 as u32), v625);
																														v649 = orr_r(v626, v643);
																														(v652, v653) = (v649, v648);
																														break 'b127;
																													} else {
																														(v652, v653) = (v626, v625);
																														break 'b127;
																													}
																												}
																												'b137: {
																													v654 = bic_r(v631, v652);
																													v655 = any(&v654);
																													if v655 {
																														v657 = lda_u64(v189, v654);
																														v658 = cat_w(v624, R([vdupq_n_u32(0); 1]));
																														i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v654, a1, 2u32, v657, v191, v615, splat64(v616 as u64), v658, cat_w(v640, R([vdupq_n_u32(0); 1])));
																														v661 = ie4d6e1428bdd9a85(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v654, a0, a1, v640, a3);
																														v663 = cne_r(v661, splat(4294967295u32 as u32));
																														v664 = and_r(v654, v663);
																														v665 = bsl_r(v664, v661, v653);
																														v666 = orr_r(v652, v664);
																														(v669, v670) = (v666, v665);
																														break 'b137;
																													} else {
																														(v669, v670) = (v652, v653);
																														break 'b137;
																													}
																												}
																												v671 = bic_r(v631, v669);
																												v672 = any(&v671);
																												if v672 {
																													v675 = bsl_r(v671, add_r(v624, splat(1u32 as u32)), v624);
																													(v623, v624, v625, v626) = (v671, v675, v670, v669);
																													continue 'l107;
																												} else {
																													(v384, v385, v386, v387) = (v440, v670, v669, v442);
																													break 'b82;
																												}
																											} else {
																												(v384, v385, v386, v387) = (v440, v625, v626, v442);
																												break 'b82;
																											}
																										} else {
																											(v384, v385, v386, v387) = (v440, v625, v626, v442);
																											break 'b82;
																										}
																									}
																								} else {
																									(v384, v385, v386, v387) = (v440, v443, v441, v442);
																									break 'b82;
																								}
																							} else {
																								(v384, v385, v386, v387) = (v268, v396, v395, v250);
																								break 'b82;
																							}
																						} else {
																							(v384, v385, v386, v387) = (v268, v326, v327, v250);
																							break 'b82;
																						}
																					}
																					v388 = any(&v373);
																					if v388 {
																						sta_u32(a3, v373, v248);
																						v679 = bsl_r(v373, splat(13u32 as u32), v385);
																						v680 = orr_r(v386, v373);
																						(v310, v311, v312, v313) = (v384, v680, v387, v679);
																						break 'b67;
																					} else {
																						(v310, v311, v312, v313) = (v384, v386, v387, v385);
																						break 'b67;
																					}
																				} else {
																					(v310, v311, v312, v313) = (v268, v327, v250, v326);
																					break 'b67;
																				}
																			} else {
																				(v310, v311, v312, v313) = (v268, v300, v250, v299);
																				break 'b67;
																			}
																		}
																		v314 = bic_r(v270, v310);
																		v315 = bic_r(v314, v311);
																		v317 = bsl_r(v315, add_r(v312, splat((1i64 as i32) as u32)), v312);
																		(v283, v284, v285) = (v311, v317, v313);
																		break 'b59;
																	} else {
																		(v283, v284, v285) = (v249, v250, v251);
																		break 'b59;
																	}
																}
																v286 = bic_r(v261, v283);
																v287 = any(&v286);
																if v287 {
																	v683 = ic0e50d008ccc6053(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v286, a0, v214, v248);
																	v684 = bsl_r(v286, v683, v248);
																	(v247, v248, v249, v250, v251) = (v286, v684, v283, v284, v285);
																	continue 'l49;
																} else {
																	(v254, v255) = (v283, v285);
																	break 'b54;
																}
															} else {
																(v254, v255) = (v249, v251);
																break 'b54;
															}
														} else {
															(v254, v255) = (v249, v251);
															break 'b54;
														}
													}
													v256 = bic_r(v239, v254);
													v257 = bsl_r(v256, splat(4294967295u32 as u32), v255);
													v74 = v257;
													break 'b8;
												}
											} else {
												v74 = v238;
												break 'b8;
											}
										} else {
											v74 = v218;
											break 'b8;
										}
									} else {
										v74 = v210;
										break 'b8;
									}
								} else {
									v74 = v183;
									break 'b8;
								}
							} else {
								v74 = v174;
								break 'b8;
							}
						} else {
							v74 = v157;
							break 'b8;
						}
					} else {
						v74 = v140;
						break 'b8;
					}
				}
			} else {
				v74 = v82;
				break 'b8;
			}
		} else {
			v74 = v62;
			break 'b8;
		}
	}
	return v74;
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ca180fb64d4a928(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v3: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(244u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i0130cf6b9bd99b69(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = id56936874f140b8d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cd881ceeb8d18d8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v16: i32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v66: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v95: bool;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v97: R<1>;
	let mut v133: R<1>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v17 = (l64(a0)[first(&v4) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v36 = any(&v33);
					if v36 {
						v52 = lda_u32(add64(a1, splat64(56u64 as u64)), v33);
						v54 = clt_r(v34, v52);
						v55 = and_r(v33, v54);
						v56 = any(&v55);
						if v56 {
							v59 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, a1, a2, v34);
							v61 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, 0u64, 0u32, v35, v59);
							v62 = bsl_w(v55, v61, v35);
							if v56 {
								v66 = bsl_r(v55, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35) = (v55, v66, v62);
								continue 'l3;
							} else {
								v38 = v62;
								break 'b9;
							}
						} else {
							v38 = v35;
							break 'b9;
						}
					} else {
						v38 = v35;
						break 'b9;
					}
				}
				v39 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v38, 24301u64);
				v40 = lda_u64(a0, v4);
				v42 = lda_u64(add64(v40, splat64(616u64 as u64)), v4);
				v44 = add64(v40, v42);
				v45 = lda_u64(a0, v4);
				v47 = lda_u32(add64(v45, splat64(632u64 as u64)), v4);
				v49 = and_r((lo::<1, 2>(v39)), v47);
				(v69, v70, v71, v72) = (v4, v49, splat(v16 as u32), v8);
				'l12: loop {
					'b16: {
						v76 = { let a = l64(add64(v44, mul64(cat_w(v70, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v69); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v78 = ceq_r(v76, splat(0u32 as u32));
						v79 = and_r(v69, v78);
						v80 = bsl_r(v79, splat((0i64 as i32) as u32), v71);
						v81 = orr_r(v72, v79);
						v82 = bic_r(v69, v81);
						v83 = any(&v82);
						if v83 {
							(v92, v93, v94) = (v82, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v95 = any(&v92);
									if v95 {
										v103 = lda_u32(add64(a1, splat64(56u64 as u64)), v92);
										v106 = and_r(clt_r(v93, v103), v94);
										v107 = and_r(v92, v106);
										v108 = any(&v107);
										if v108 {
											v111 = lda_u64(a0, v107);
											v113 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, v111, sub_r(v76, splat(1u32 as u32)), v93);
											v114 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, a1, a2, v93);
											v116 = bsl_r(v107, eq64(v113, v114), v94);
											v117 = bic_r(v107, v81);
											v118 = any(&v117);
											if v118 {
												v122 = bsl_r(v117, add_r(v93, splat(1u32 as u32)), v93);
												(v92, v93, v94) = (v117, v122, v116);
												continue 'l15;
											} else {
												v97 = v116;
												break 'b23;
											}
										} else {
											v97 = v94;
											break 'b23;
										}
									} else {
										v97 = v94;
										break 'b23;
									}
								}
								v98 = v97;
								v99 = and_r(v82, v98);
								v100 = any(&v99);
								if v100 {
									v125 = lda_u64(a0, v99);
									v126 = i5f6867cd9f7c1b2e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v99, v125, v70);
									v127 = bsl_r(v99, v126, v80);
									v128 = orr_r(v81, v99);
									(v87, v88) = (v128, v127);
									break 'b16;
								} else {
									(v87, v88) = (v81, v80);
									break 'b16;
								}
							}
						} else {
							(v87, v88) = (v81, v80);
							break 'b16;
						}
					}
					v89 = bic_r(v69, v87);
					v90 = any(&v89);
					if v90 {
						v133 = bsl_r(v89, and_r(add_r(v70, splat(1u32 as u32)), v47), v70);
						if v90 {
							(v69, v70, v71, v72) = (v89, v133, v88, v87);
							continue 'l12;
						} else {
							v31 = v88;
							break 'b4;
						}
					} else {
						v31 = v88;
						break 'b4;
					}
				}
			}
		} else {
			v29 = i987253c4c88e6f05(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0da46383f6903b17(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v138: R<1>;
	'b5: {
		v5 = k;
		v17 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v20 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(44u32 as u32));
		v21 = and_r(v5, v20);
		v22 = bic_r(v5, v21);
		v23 = any(&v22);
		if v23 {
			v25 = fla((cx.fp as u64).wrapping_add(768), 24);
			v26 = fla((cx.fp as u64).wrapping_add(1536), 24);
			i92d18bcf79116696(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v22, a0, a1);
			v28 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v22, 24);
			cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v22, 24);
			v31 = fla((cx.fp as u64).wrapping_add(776), 24);
			v32 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			v33 = fla((cx.fp as u64).wrapping_add(780), 24);
			v34 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v35 = clt_r(v32, v34);
			v36 = v35;
			v37 = and_r(v22, v36);
			v38 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v39 = cat_w(v32, R([vdupq_n_u32(0); 1]));
			v41 = lda_u8(add64(v38, v39), v37);
			v44 = and_r(v35, ceq_r(v41, splat((45i64 as i32) as u32)));
			v45 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v46 = clt_r(v32, v45);
			v47 = v46;
			v48 = and_r(v22, v47);
			v49 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v51 = lda_u8(add64(v49, v39), v48);
			v53 = ceq_r(v51, splat((45i64 as i32) as u32));
			v54 = v53;
			v55 = bic_r(v48, v54);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v58 = lda_u8(add64(v56, v39), v55);
			v63 = and_r(v46, orr_r(v53, ceq_r(v58, splat((43i64 as i32) as u32))));
			v64 = and_r(v22, v63);
			v66 = bsl_r(v64, add_r(v32, splat(1u32 as u32)), v32);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v69 = ceq_r(v66, v67);
			v70 = and_r(v22, v69);
			v71 = orr_r(v21, v70);
			v72 = bic_r(v22, v71);
			v73 = any(&v72);
			if v73 {
				v78 = v44;
				v79 = bic_r(v72, v78);
				v80 = bsl_w(v79, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v83, v84, v85, v86, v87) = (v72, v66, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v71);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v96 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
							v98 = clt_r(v84, v96);
							v99 = and_r(v83, v98);
							v100 = any(&v99);
							if v100 {
								v103 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
								v106 = lda_u8(add64(v103, cat_w(v84, R([vdupq_n_u32(0); 1]))), v99);
								v108 = sub_r(v106, splat(48u32 as u32));
								v109 = cgt_r(v108, splat(9u32 as u32));
								v110 = v109;
								v111 = bic_r(v99, v110);
								v112 = cat_w(v108, R([vdupq_n_u32(0); 1]));
								v113 = sub64(v80, v112);
								v117 = orr_r(v109, lt64(({ let w0 = l64(v113); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v85));
								v118 = and_r(v99, v117);
								v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v86);
								v120 = orr_r(v87, v118);
								v121 = bic_r(v99, v120);
								v124 = bsl_w(v121, add64(mul64(v85, splat64(10u64 as u64)), v112), v85);
								v125 = any(&v121);
								if v125 {
									v129 = bsl_r(v121, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84, v85, v86, v87) = (v121, v129, v124, v119, v120);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v120, v124, v119);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v87, v85, v86);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v87, v85, v86);
							break 'b11;
						}
					}
					v93 = bic_r(v72, v90);
					v94 = any(&v93);
					if v94 {
						v132 = bic_r(v93, v78);
						v134 = sub64(splat64(0u64 as u64), v91);
						(((a2 as u64)) as *mut i64).write_unaligned((l64(bsl_w(v132, v91, v134))[last(&v93)] as i64));
						v138 = bsl_r(v93, splat(if true { u32::MAX } else { 0 }), v92);
						v76 = v138;
						break 'b5;
					} else {
						v76 = v92;
						break 'b5;
					}
				}
			} else {
				v76 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v76 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v76;
}

/// `rel_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dc1886fadbd79e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v95: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v114: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v122: R<1>;
	let mut v142: R<1>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words1(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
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
				'b27: {
					ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words1(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

