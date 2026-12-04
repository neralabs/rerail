//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc039973972a4083(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<1>;
	'b3: {
		v1 = k;
		v7 = fla(cx.fp as u64 + 7424, 208);
		v8 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v10 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v13 = fla(cx.fp as u64 + 20736, 64);
		v14 = a1.wrapping_add(4u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v16 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v15 as u32));
		v17 = fla(cx.fp as u64 + 7628, 208);
		v18 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v19 = fla(cx.fp as u64 + 22784, 64);
		v20 = (l64(v16)[first(&v1)] as u64);
		v22 = eq64(v16, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v18);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v20, v18);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v35 = (((v14 as u64)) as *const u32).read_unaligned();
	v36 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v35 as u32));
	v37 = i04899f29c4251e59(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, v13, a5);
	return v37;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc31d5a185750824(cx: Cx) {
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
	iec341529f74387f2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc39a1fa2d350c27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc4e9a34f7fe40e0(cx: Cx) {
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
	ica4a2157465c30f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc5e465b57c84824(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 352);
	v7 = fla(cx.fp as u64 + 17664, 352);
	icfc16f0299d08995(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = fla(cx.fp as u64 + 57856, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v12 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc68dd6690a88ec0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, splat(0u32 as u32), 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i9b7286ca680a3402(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc8ad91af9158c88(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v19 as u32));
			v22 = lda_u32(add64(v20, splat64(320u64 as u64)), v4);
			v23 = add_r(splat(320u32 as u32), v22);
			v25 = lda_u32(add64(v20, splat64(616u64 as u64)), v4);
			v27 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v23, v25).0[r], vdupq_n_s32(-2))));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v32 = cgt_r(v30, splat(0u32 as u32));
	v33 = and_r(v4, v32);
	return bsl_r(v33, v30, splat(0u32 as u32));
}

/// `wave_semi_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccdcb3a8a1ead42d(cx: Cx) {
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
	i09ffde44c50cd8ef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd57392b283eeafe(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd9edc761cf1ac94(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v4 = k;
		v15 = (l64(a0)[first(&v4)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v4, v17);
		v19 = (l64(a3)[first(&v4)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v38 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v4);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v4);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v4, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = ib66ce543853914af(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v15, a1, a2, v19, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icda325d2f9fc85c1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = ceq_r(a1, splat(2u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					v28 = i14e8fe522dfa0211(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v21, a0, a2, a3);
					(v31, v32) = (v21, v28);
					break 'b6;
				} else {
					(v31, v32) = (v5, splat(v7 as u32));
					break 'b6;
				}
			}
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b11: {
					v37 = ceq_r(a1, splat(3u32 as u32));
					v38 = and_r(v33, v37);
					v39 = any(&v38);
					if v39 {
						v42 = add_r(a3, splat(1u32 as u32));
						v45 = lda_u32(add64(add64(a0, splat64(32u64 as u64)), splat64(4u64 as u64)), v38);
						v47 = clt_r(v42, v45);
						v48 = bic_r(v38, v47);
						v50 = bsl_r(v38, bsl_r(v48, splat(4294967295u32 as u32), v42), v32);
						v51 = orr_r(v31, v38);
						(v54, v55) = (v51, v50);
						break 'b11;
					} else {
						(v54, v55) = (v31, v32);
						break 'b11;
					}
				}
				v56 = bic_r(v33, v54);
				v57 = bsl_r(v56, splat(4294967295u32 as u32), v55);
				v26 = v57;
				break 'b5;
			} else {
				v26 = v32;
				break 'b5;
			}
		} else {
			v24 = i87cff32880400269(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, a1, a2, a3);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice026fa97b9644f1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v42: bool;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v148: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(v65, v68, splat(0u32 as u32));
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
				if ((0u32 < v45)) {
					(v76, v77, v78) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, v118, v77);
								v121 = bsl_r(v57, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v121, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v77);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v126 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v57, v108);
							if v110 {
								v136 = a2.wrapping_add(((v76.wrapping_mul(v47) as u64)));
								v137 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v139 = i3e0a18aa9e5bc979(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v137, splat64(v136 as u64));
								v140 = bsl_r(v109, v139, v78);
								v143 = v140;
								break 'b25;
							} else {
								v143 = v78;
								break 'b25;
							}
						}
						v144 = bsl_r(v132, splat(0u32 as u32), v143);
						v145 = (words1(v144)[first(&v57)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v85, a3, v145);
						if v58 {
							v148 = v76.wrapping_add(1u32);
							if v58 {
								if ((v148 < v45)) {
									(v76, v77, v78) = (v148, v107, v144);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice51226e4dea0f13(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = ic136a4ec5388da40(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice7e62389eb2b8cb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceaf1b796994c022(cx: Cx) {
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
	iea37a89aba1669da(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_crows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icecd4b974ad6b926(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `probe_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf9f6dd618489ede(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v67: u64;
	let mut v73: u32;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v99: R<1>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v146: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v152: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v183: u32;
	let mut v281: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v188: R<1>;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v205: u32;
	let mut v206: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v209: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v265: u32;
	let mut v266: u32;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v25 = 0u32;
	(v27, v28, v29, v30, v31, v32) = (v0, v2, splat(v25 as u32), splat(v25 as u32), splat(v25 as u32), splat(v25 as u32));
	'l1: loop {
		(v34, v35, v36) = (v27, v28, v29);
		'l2: loop {
			'b7: {
				v37 = any(&v34);
				if v37 {
					'b8: {
						v43 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
						v44 = (v43 == 3u32);
						if v44 {
							v48 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v50 = bsl_r(v34, splat(if ((v48 != 0u32)) { u32::MAX } else { 0 }), splat(if v44 { u32::MAX } else { 0 }));
							v53 = v50;
							break 'b8;
						} else {
							v53 = splat(if v44 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v54 = v53;
					v55 = and_r(v34, v54);
					v56 = any(&v55);
					if v56 {
						'b23: {
							v58 = a0.wrapping_add(324u64);
							v59 = (((v58 as u64)) as *const u32).read_unaligned();
							v60 = v59.wrapping_sub(1u32);
							v61 = a0.wrapping_add(184u64);
							v63 = (((v61.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v64 = v63.wrapping_add(v60);
							v65 = (((v61 as u64)) as *const u64).read_unaligned();
							v67 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v73 = (((v65.wrapping_add(((v67.wrapping_add(((4u32.wrapping_mul(v60) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v58 as u64)) as *mut u32).write_unaligned(v73);
							v76 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
							v77 = if7a69b0e2aa2d0b2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v55, splat64(a0 as u64), splat64(v61 as u64), splat(v64 as u32), splat(v76 as u32));
							v79 = cne_r(v77, splat((0i64 as i32) as u32));
							v80 = and_r(v55, v79);
							v81 = bic_r(v55, v80);
							v82 = bic_r(v81, v35);
							v83 = any(&v82);
							if v83 {
								v87 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v89 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v90 = i95d4dc9f2c6c696a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v82, splat64(a0 as u64), splat(v87 as u32), splat(v89 as u32), splat64(v61 as u64), splat(v64 as u32));
								v91 = v90;
								v92 = and_r(v82, v91);
								v93 = bsl_r(v92, splat(v64 as u32), v36);
								v94 = orr_r(v35, v92);
								(v97, v98) = (v94, v93);
								break 'b23;
							} else {
								(v97, v98) = (v35, v36);
								break 'b23;
							}
						}
						v99 = bic_r(v55, v97);
						(v34, v35, v36) = (v99, v97, v98);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v39 = bic_r(v27, v35);
				v40 = any(&v39);
				if v40 {
					'b20: {
						if v40 {
							v129 = a0.wrapping_add(324u64);
							v130 = (((v129 as u64)) as *const u32).read_unaligned();
							v131 = a0.wrapping_add(328u64);
							v132 = (((v131 as u64)) as *const u32).read_unaligned();
							if ((v130 < v132)) {
								(v111, v112, v113, v114, v115, v116) = (v39, v30, v31, v32, v35, v36);
								'l24: loop {
									'b31: {
										v117 = a0.wrapping_add(316u64);
										v118 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v118 == 1u32)) {
											v139 = (((base_on(&v111, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v141 = (((base_on(&v111, (a0.wrapping_add(320u64) as u64)) as u64)) as *const u32).read_unaligned();
											v142 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
											v143 = i131407c22659f3bd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v111, splat64(v139 as u64), 0u32, splat(v141 as u32), splat(v142 as u32));
											v144 = bsl_r(v111, v143, v112);
											(v149, v150, v151) = (v144, v113, v114);
											break 'b31;
										} else {
											'b38: {
												v146 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v146 == 4u32)) {
													v171 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
													v173 = (((base_on(&v111, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
													v175 = (((base_on(&v111, (a0.wrapping_add(336u64) as u64)) as u64)) as *const u32).read_unaligned();
													v180 = (((base_on(&v111, (v173.wrapping_add(((v175.wrapping_add(4u32.wrapping_mul(v171)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v181 = bsl_r(v111, splat(v180 as u32), v113);
													(v186, v187) = (v181, v114);
													break 'b38;
												} else {
													'b44: {
														v183 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v183 == 5u32)) {
															v190 = a0.wrapping_add(184u64);
															v192 = (((base_on(&v111, (v190.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
															v194 = (((base_on(&v111, (v190.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
															v196 = (((base_on(&v111, (a0.wrapping_add(336u64) as u64)) as u64)) as *const u32).read_unaligned();
															v198 = v194.wrapping_add(((v196 as u64)));
															v199 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
															v200 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v111, splat64(v198 as u64), splat(v199 as u32));
															v203 = bsl_r(v111, add_r(splat(v192 as u32), (lo::<1, 2>(v200))), v114);
															v208 = v203;
															break 'b44;
														} else {
															v205 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
															v206 = bsl_r(v111, splat(v205 as u32), v114);
															v208 = v206;
															break 'b44;
														}
													}
													v209 = bsl_r(v111, v208, v113);
													(v186, v187) = (v209, v208);
													break 'b38;
												}
											}
											v188 = bsl_r(v111, v186, v112);
											(v149, v150, v151) = (v188, v186, v187);
											break 'b31;
										}
									}
									'b43: {
										v152 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v111) { (((v129 as u64)) as *mut u32).write_unaligned(v152.wrapping_add(1u32)); }
										v155 = a0.wrapping_add(184u64);
										v157 = (((base_on(&v111, (v155.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v158 = clt_r(v149, splat(v157 as u32));
										v159 = v158;
										v160 = bic_r(v111, v159);
										v162 = (((base_on(&v160, (v155.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v165 = orr_r(v158, cge_r(v149, splat(v162 as u32)));
										v166 = and_r(v111, v165);
										v167 = bic_r(v111, v166);
										v168 = bic_r(v167, v115);
										v169 = any(&v168);
										if v169 {
											'b45: {
												v211 = (((v117 as u64)) as *const u32).read_unaligned();
												v212 = (v211 == 0u32);
												if v212 {
													v221 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
													v222 = if7a69b0e2aa2d0b2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v168, splat64(a0 as u64), splat64(v155 as u64), v149, splat(v221 as u32));
													v224 = bsl_r(v168, cne_r(v222, splat((0i64 as i32) as u32)), splat(if v212 { u32::MAX } else { 0 }));
													v227 = v224;
													break 'b45;
												} else {
													v227 = splat(if v212 { u32::MAX } else { 0 });
													break 'b45;
												}
											}
											'b52: {
												v228 = v227;
												v229 = and_r(v168, v228);
												v230 = any(&v229);
												if v230 {
													v232 = (((v131 as u64)) as *const u32).read_unaligned();
													(((v129 as u64)) as *mut u32).write_unaligned(v232);
													v234 = orr_r(v166, v229);
													v237 = v234;
													break 'b52;
												} else {
													v237 = v166;
													break 'b52;
												}
											}
											v238 = bic_r(v168, v237);
											v239 = bic_r(v238, v115);
											v240 = any(&v239);
											if v240 {
												v243 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
												v244 = if7a69b0e2aa2d0b2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v239, splat64(a0 as u64), splat64(v155 as u64), v149, splat(v243 as u32));
												v246 = cne_r(v244, splat((0i64 as i32) as u32));
												v247 = and_r(v239, v246);
												v248 = orr_r(v237, v247);
												v249 = bic_r(v239, v248);
												v250 = bic_r(v249, v115);
												v251 = any(&v250);
												if v251 {
													v255 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v257 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
													v258 = i95d4dc9f2c6c696a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v250, splat64(a0 as u64), splat(v255 as u32), splat(v257 as u32), splat64(v155 as u64), v149);
													v259 = v258;
													v260 = and_r(v250, v259);
													v261 = bsl_r(v260, v149, v116);
													v262 = orr_r(v115, v260);
													(v215, v216) = (v262, v261);
													break 'b43;
												} else {
													(v215, v216) = (v115, v116);
													break 'b43;
												}
											} else {
												(v215, v216) = (v115, v116);
												break 'b43;
											}
										} else {
											(v215, v216) = (v115, v116);
											break 'b43;
										}
									}
									v217 = bic_r(v111, v215);
									v218 = any(&v217);
									if v218 {
										v265 = (((v129 as u64)) as *const u32).read_unaligned();
										v266 = (((v131 as u64)) as *const u32).read_unaligned();
										if ((v265 < v266)) {
											(v111, v112, v113, v114, v115, v116) = (v217, v149, v150, v151, v215, v216);
											continue 'l24;
										} else {
											(v121, v122, v123, v124, v125) = (v215, v216, v149, v150, v151);
											break 'b20;
										}
									} else {
										(v121, v122, v123, v124, v125) = (v215, v216, v149, v150, v151);
										break 'b20;
									}
								}
							} else {
								(v121, v122, v123, v124, v125) = (v35, v36, v30, v31, v32);
								break 'b20;
							}
						} else {
							(v121, v122, v123, v124, v125) = (v35, v36, v30, v31, v32);
							break 'b20;
						}
					}
					v126 = bic_r(v39, v121);
					v127 = any(&v126);
					if v127 {
						v272 = a0.wrapping_add(312u64);
						v273 = (((v272 as u64)) as *const u32).read_unaligned();
						if ((v273 == 4294967295u32)) {
							v277 = bsl_r(v126, splat(4294967295u32 as u32), v122);
							v278 = orr_r(v121, v126);
							(v103, v104, v105, v106, v107) = (v278, v277, v123, v124, v125);
							break 'b15;
						} else {
							if v127 {
								v281 = (((v272 as u64)) as *const u32).read_unaligned();
								i30f3de94545c8198(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v126, splat64(a0 as u64), splat(v281 as u32));
								(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
								break 'b15;
							} else {
								(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
								break 'b15;
							}
						}
					} else {
						(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
						break 'b15;
					}
				} else {
					(v103, v104, v105, v106, v107) = (v35, v36, v30, v31, v32);
					break 'b15;
				}
			}
			v108 = bic_r(v27, v103);
			v109 = any(&v108);
			if v109 {
				(v27, v28, v29, v30, v31, v32) = (v108, v103, v104, v105, v106, v107);
				continue 'l1;
			} else {
				return v104;
			}
		}
	}
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfa57197f3d54ce1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	'b5: {
		v3 = k;
		v26 = (l64(a0)[first(&v3)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = (l64(a1)[first(&v3)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v3, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a2)[first(&v3)] as u64);
		v37 = eq64(a2, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v48 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
				v49 = sub_r(v48, splat(1u32 as u32));
				v51 = lda_u32(add64(a2, splat64(44u64 as u64)), v3);
				v52 = ceq_r(v51, splat(4u32 as u32));
				v53 = v52;
				v54 = and_r(v3, v53);
				v56 = lda_u32(add64(a2, splat64(36u64 as u64)), v54);
				v58 = and_r(v52, ceq_r(v56, splat(1u32 as u32)));
				v59 = v58;
				v60 = and_r(v3, v59);
				v61 = any(&v60);
				if v61 {
					v67 = i96194cb24ab28785(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v60, a0, a1, a3, a5, a6, v49);
					v69 = lda_u32(add64(a2, splat64(40u64 as u64)), v60);
					v72 = bsl_r(v60, ge64s(v67, cat_w(v69, R([vdupq_n_u32(0); 1]))), v58);
					v75 = v72;
					break 'b6;
				} else {
					v75 = v58;
					break 'b6;
				}
			}
			v76 = v75;
			v77 = and_r(v3, v76);
			v78 = bic_r(v3, v77);
			v79 = any(&v78);
			if v79 {
				(v83, v84) = (v78, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v85 = any(&v83);
						if v85 {
							v101 = clt_r(v84, v49);
							v102 = and_r(v83, v101);
							v103 = any(&v102);
							if v103 {
								v106 = fla(cx.fp as u64 + 8960, 128);
								v109 = add64(v106, mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
								v110 = i96194cb24ab28785(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, a0, a1, a3, a5, a6, v84);
								sta_u64(v109, v102, v110);
								v112 = bic_r(v102, v77);
								v113 = any(&v112);
								if v113 {
									v117 = bsl_r(v112, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84) = (v112, v117);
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
					v87 = fla(cx.fp as u64 + 8960, 128);
					v88 = i9814c1ecdf2c456b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a0, a1, a2, a4, v87, v49);
					v89 = ceq_r(v88, splat(0u32 as u32));
					v93 = orr_r(v89, cne_r(and_r(v88, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v94 = and_r(v78, v93);
					v95 = bsl_r(v94, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v96 = orr_r(v77, v94);
					v97 = bic_r(v78, v96);
					v98 = any(&v97);
					if v98 {
						'b21: {
							v121 = sub_r(and_r(v88, splat(268435455u32 as u32)), splat(1u32 as u32));
							v122 = a7;
							v123 = and_r(v97, v122);
							v124 = any(&v123);
							if v124 {
								v128 = lda_u64(add64(a2, splat64(8u64 as u64)), v123);
								v133 = lda_u32(add64(v128, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v123);
								v135 = bsl_r(v123, cge_r(v121, v133), a7);
								v138 = v135;
								break 'b21;
							} else {
								v138 = a7;
								break 'b21;
							}
						}
						'b24: {
							v139 = v138;
							v140 = and_r(v97, v139);
							v141 = any(&v140);
							if v141 {
								v144 = lda_u64(add64(a2, splat64(8u64 as u64)), v140);
								v150 = lda_u32(add64(v144, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v140);
								v152 = bsl_r(v140, clt_r(v121, v150), v138);
								v155 = v152;
								break 'b24;
							} else {
								v155 = v138;
								break 'b24;
							}
						}
						'b27: {
							v156 = v155;
							v157 = and_r(v97, v156);
							v158 = any(&v157);
							if v158 {
								v160 = lda_u64(a2, v157);
								v162 = lda_u32(add64(a2, splat64(24u64 as u64)), v157);
								v167 = lda_u32(add64(v160, mul64(cat_w(add_r(v162, a4), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v157);
								v168 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v157, a0, v167);
								v170 = lda_u64(add64(v168, splat64(600u64 as u64)), v157);
								v176 = lda_u32(add64(v168, add64(v170, cat_w(mul_r(splat(4u32 as u32), v121), R([vdupq_n_u32(0); 1])))), v157);
								v178 = bsl_r(v157, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v176.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v155);
								v181 = v178;
								break 'b27;
							} else {
								v181 = v155;
								break 'b27;
							}
						}
						v182 = bsl_r(v97, v181, v95);
						v65 = v182;
						break 'b5;
					} else {
						v65 = v95;
						break 'b5;
					}
				}
			} else {
				v65 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v63 = i6b5fe688a8a54578(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v26, v30, v35, a3, a4, a5, a6, a7);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfabf6d4c746a8d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<1>;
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
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v211: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v253: R<2>;
	let mut v254: u64;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v351: bool;
	let mut v370: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v366: R<1>;
	v12 = k;
	v42 = 0u32;
	v57 = (l64(a3)[first(&v12)] as u64);
	v59 = eq64(a3, splat64(v57 as u64));
	v60 = bic_r(v12, v59);
	v61 = any(&v60);
	if v61 {
		v63 = (cx.fp as u64 + 7936);
		v64 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v66 = (cx.fp as u64 + 41984);
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v64 as u64) as *mut u8, 176); }
		{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
		v69 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
		v71 = ceq_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b7: {
				v78 = (words1(v69)[first(&v73)] as u32);
				v79 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v73, a5, a3, v78);
				v81 = lda_u32(add64(a3, splat64(12u64 as u64)), v73);
				v86 = bsl_w(v73, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v69, v81), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v88 = lda_u32(add64(a3, splat64(16u64 as u64)), v73);
				v92 = bsl_w(v73, add64(splat64(a2 as u64), cat_w(mul_r(v69, v88), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v98 = mul64(cat_w(mul_r(v69, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v100 = bsl_w(v73, add64(splat64(a4 as u64), v98), splat64(a4 as u64));
				v102 = bsl_w(v73, add64(splat64(a5 as u64), v98), splat64(a5 as u64));
				v105 = add_r(mul_r(sub_r(splat(a27 as u32), v79), splat(8u32 as u32)), a28);
				v106 = lda_u32(a3, v73);
				v111 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(0u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v73);
				v112 = cge_r(v105, v111);
				v113 = v112;
				v114 = bic_r(v73, v113);
				v115 = any(&v114);
				if v115 {
					v119 = lda_u32(add64(v102, splat64(360u64 as u64)), v114);
					v120 = cne_r(v119, splat(0u32 as u32));
					v121 = v120;
					v122 = bic_r(v114, v121);
					v124 = lda_u32(add64(v102, splat64(364u64 as u64)), v122);
					v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v112);
					v130 = v127;
					break 'b7;
				} else {
					v130 = v112;
					break 'b7;
				}
			}
			v131 = v130;
			v132 = and_r(v73, v131);
			v133 = orr_r(v72, v132);
			v134 = bic_r(v73, v133);
			v135 = any(&v134);
			if v135 {
				v138 = lda_u32(add64(v86, splat64(0u64 as u64)), v134);
				v139 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v138);
				v141 = lda_u32(add64(v86, splat64(4u64 as u64)), v134);
				v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v141);
				v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v134);
				v146 = lda_u32(add64(v139, splat64(496u64 as u64)), v134);
				v147 = add_r(splat(4u32 as u32), v146);
				v148 = lda_u32(v92, v134);
				(v151, v152, v153, v154, v155, v156, v157) = (v134, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v158 = any(&v151);
						if v158 {
							v165 = clt_r(v152, v144);
							v166 = and_r(v151, v165);
							v167 = any(&v166);
							if v167 {
								'b20: {
									v171 = lda_u32(add64(v142, splat64(324u64 as u64)), v166);
									v172 = bsl_r(v166, v171, v153);
									v177 = bsl_r(v166, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v172, v152), splat(3u32 as u32)))), v154);
									v180 = lda_u32(add64(v142, cat_w(v177, R([vdupq_n_u32(0); 1]))), v166);
									v183 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v180.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v184 = and_r(v166, v183);
									v185 = bic_r(v166, v184);
									v186 = bic_r(v185, v133);
									v187 = any(&v186);
									if v187 {
										v190 = (words1(v148)[first(&v186)] as u32);
										v191 = i880cefe4a3c6d340(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v186, v139, v142, v152, v190);
										v192 = v191;
										v193 = and_r(v186, v192);
										v194 = bic_r(v186, v192);
										v195 = and_r(v180, splat(268435455u32 as u32));
										v197 = bsl_r(v193, add_r(v155, v195), v155);
										v199 = bsl_r(v194, add_r(v156, v195), v156);
										v201 = bsl_r(v194, add_r(v157, splat(1u32 as u32)), v157);
										(v204, v205, v206) = (v197, v199, v201);
										break 'b20;
									} else {
										(v204, v205, v206) = (v155, v156, v157);
										break 'b20;
									}
								}
								v207 = bic_r(v166, v133);
								v208 = any(&v207);
								if v208 {
									v211 = bsl_r(v207, add_r(v152, splat(1u32 as u32)), v152);
									(v151, v152, v153, v154, v155, v156, v157) = (v207, v211, v172, v177, v204, v205, v206);
									continue 'l10;
								} else {
									(v160, v161, v162) = (v205, v204, v206);
									break 'b15;
								}
							} else {
								(v160, v161, v162) = (v156, v155, v157);
								break 'b15;
							}
						} else {
							(v160, v161, v162) = (v156, v155, v157);
							break 'b15;
						}
					}
					if v135 {
						'b25: {
							v215 = lda_u32(add64(v92, splat64(4u64 as u64)), v134);
							v217 = cne_r(v215, splat(0u32 as u32));
							v218 = bic_r(v134, v217);
							v219 = any(&v218);
							if v219 {
								v223 = lda_u32(add64(v86, splat64(16u64 as u64)), v218);
								v224 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v218, v63, v223);
								v226 = lda_u32(add64(v224, splat64(320u64 as u64)), v218);
								v227 = bsl_r(v218, v226, splat(0u32 as u32));
								v230 = v227;
								break 'b25;
							} else {
								v230 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v231 = add64(v86, splat64(28u64 as u64));
						v232 = lda_u32(v231, v134);
						v233 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v232);
						v235 = lda_u32(add64(v233, splat64(320u64 as u64)), v134);
						v236 = mul_r(splat(4u32 as u32), v147);
						v240 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v230, v160))), R([vdupq_n_u32(0); 1]));
						v241 = (l64(v102)[first(&v134)] as u64);
						v242 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v241, 4u32, v240);
						v244 = ceq_r(v242, R([vdupq_n_u32(0); 1]));
						v245 = and_r(v134, v244);
						v246 = orr_r(v133, v245);
						v247 = bic_r(v134, v246);
						v248 = any(&v247);
						if v248 {
							v253 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v235, v161))), R([vdupq_n_u32(0); 1]));
							v254 = (l64(v102)[first(&v247)] as u64);
							v255 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v254, 7u32, v253);
							v257 = ceq_r(v255, R([vdupq_n_u32(0); 1]));
							v258 = and_r(v247, v257);
							v259 = orr_r(v246, v258);
							v260 = bic_r(v247, v259);
							v261 = any(&v260);
							if v261 {
								v265 = lda_u32(add64(v86, splat64(16u64 as u64)), v260);
								v266 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v265);
								v267 = lda_u32(v231, v260);
								v268 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v267);
								v270 = lda_u32(add64(v86, splat64(24u64 as u64)), v260);
								v271 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v270);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v260, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), v235, splat(v42 as u32), splat(v42 as u32), v230);
								'l30: loop {
									'b35: {
										v284 = any(&v274);
										if v284 {
											v290 = clt_r(v275, v144);
											v291 = and_r(v274, v290);
											v292 = any(&v291);
											if v292 {
												'b42: {
													v295 = add64(v142, splat64(324u64 as u64));
													v296 = lda_u32(v295, v291);
													v297 = bsl_r(v291, v296, v276);
													v302 = bsl_r(v291, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v297, v275), splat(3u32 as u32)))), v277);
													v305 = lda_u32(add64(v142, cat_w(v302, R([vdupq_n_u32(0); 1]))), v291);
													v308 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v305.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
													v309 = and_r(v291, v308);
													v310 = bic_r(v291, v309);
													v311 = bic_r(v310, v259);
													v312 = any(&v311);
													if v312 {
														'b43: {
															v315 = (words1(v148)[first(&v311)] as u32);
															v316 = i880cefe4a3c6d340(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v311, v139, v142, v275, v315);
															v317 = v316;
															v318 = and_r(v311, v317);
															v319 = bic_r(v311, v317);
															v320 = any(&v318);
															if v320 {
																v332 = lda_u32(v295, v318);
																v333 = bsl_r(v318, v332, v278);
																v338 = bsl_r(v318, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v333, v275), splat(3u32 as u32)))), v279);
																v340 = add64(v142, cat_w(v338, R([vdupq_n_u32(0); 1])));
																sta_u32(v340, v318, orr_r(splat(805306368u32 as u32), v280));
																v345 = bsl_r(v318, add_r(v280, and_r(v305, splat(268435455u32 as u32))), v280);
																(v348, v349, v350) = (v333, v338, v345);
																break 'b43;
															} else {
																(v348, v349, v350) = (v278, v279, v280);
																break 'b43;
															}
														}
														v351 = any(&v319);
														if v351 {
															v353 = lda_u32(v295, v319);
															v354 = bsl_r(v319, v353, v281);
															v359 = bsl_r(v319, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v354, v275), splat(3u32 as u32)))), v282);
															v361 = add64(v142, cat_w(v359, R([vdupq_n_u32(0); 1])));
															sta_u32(v361, v319, orr_r(splat(805306368u32 as u32), v283));
															v366 = bsl_r(v319, add_r(v283, and_r(v305, splat(268435455u32 as u32))), v283);
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v354, v359, v366);
															break 'b42;
														} else {
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v281, v282, v283);
															break 'b42;
														}
													} else {
														(v323, v324, v325, v326, v327, v328) = (v278, v279, v280, v281, v282, v283);
														break 'b42;
													}
												}
												v329 = bic_r(v291, v259);
												v330 = any(&v329);
												if v330 {
													v370 = bsl_r(v329, add_r(v275, splat(1u32 as u32)), v275);
													(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v329, v370, v297, v302, v323, v324, v325, v326, v327, v328);
													continue 'l30;
												} else {
													(v286, v287) = (v328, v325);
													break 'b35;
												}
											} else {
												(v286, v287) = (v283, v280);
												break 'b35;
											}
										} else {
											(v286, v287) = (v283, v280);
											break 'b35;
										}
									}
									if v261 {
										sta_u32(add64(v266, splat64(320u64 as u64)), v260, v286);
										sta_u32(add64(v266, splat64(324u64 as u64)), v260, v147);
										sta_u32(add64(v268, splat64(320u64 as u64)), v260, v287);
										sta_u32(add64(v268, splat64(324u64 as u64)), v260, v147);
										v381 = add64(v271, splat64(336u64 as u64));
										v382 = cat_w(v162, R([vdupq_n_u32(0); 1]));
										v383 = lda_u64(v381, v260);
										sta_u64(v381, v260, add64(v383, v382));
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
	} else {
		ia4ae76bb83d73154(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, a0, a1, a2, v57, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfc0bfb1b2e6760b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v115 as u32));
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v120 = (l64(v116)[first(&v95)] as u64);
				v122 = eq64(v116, splat64(v120 as u64));
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v128 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v120, v118);
					v132 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
				v136 = (((v114 as u64)) as *const u32).read_unaligned();
				v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v136 as u32));
				v138 = fla(cx.fp as u64 + 37632, 104);
				v140 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v140 as u32));
				v142 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v95, 64);
				v144 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v95);
				v147 = fla(cx.fp as u64 + 40960, 104);
				v148 = (l64(v141)[first(&v95)] as u64);
				v150 = eq64(v141, splat64(v148 as u64));
				v151 = bic_r(v95, v150);
				v152 = (l64(v107)[first(&v95)] as u64);
				v154 = eq64(v107, splat64(v152 as u64));
				v155 = bic_r(v95, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v141, v107, v146);
					v160 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v148, v152, v146);
					v164 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v95, 104);
				v168 = fla(cx.fp as u64 + 44288, 352);
				v169 = (l64(v113)[first(&v95)] as u64);
				v171 = eq64(v113, splat64(v169 as u64));
				v172 = bic_r(v95, v171);
				v173 = orr_r(v155, v172);
				v174 = (l64(v137)[first(&v95)] as u64);
				v176 = eq64(v137, splat64(v174 as u64));
				v177 = bic_r(v95, v176);
				v178 = orr_r(v173, v177);
				v179 = (l64(v138)[first(&v95)] as u64);
				v181 = eq64(v138, splat64(v179 as u64));
				v182 = bic_r(v95, v181);
				v183 = orr_r(v178, v182);
				v184 = any(&v183);
				if v184 {
					i169ceccb3de1df44(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v137, v138);
					v187 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				} else {
					i904e0b2934816f58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v152, v169, v174, v179);
					v191 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				}
			}
			ieccfe0a80dd9efce(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v168, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfc16f0299d08995(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 352);
	cpy(at((cx.fp as u64 + 5888), iota(0), 352), [(a0 as u64); 8], &v3, 176);
	v11 = fla(cx.fp as u64 + 6192, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6196, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6200, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6188, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6204, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6208, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6212, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6216, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6220, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6224, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6064, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6184, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6152, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6160, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6168, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6176, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 17408, 352);
	cpy(at((cx.fp as u64 + 17408), iota(0), 352), at((cx.fp as u64 + 5888), iota(0), 352), &v3, 352);
	return ;
}

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfded2ad531f9909(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i4ec39dd302db800a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfe28bfbd4f1bb2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v123: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = fla(cx.fp as u64 + 9984, 240);
				i36253e6cdd03ee68(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, a2);
				v38 = fla(cx.fp as u64 + 35328, 240);
				cpy(at((cx.fp as u64 + 9984), iota(0), 240), at((cx.fp as u64 + 35328), iota(0), 240), &v15, 240);
				v40 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v40)[last(&v15)] as u32));
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, splat(v29 as u32));
					v78 = lda_u64(add64(v76, splat64(384u64 as u64)), v15);
					v81 = v78;
					break 'b6;
				} else {
					v81 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v68 as u64), v81))[last(&v15)] as u64));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (splat(0u32 as u32), 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned((l64(cat_w(v72, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = (words1(add_r(v72, splat(v73 as u32)))[first(&v15)] as u32);
				v108 = i9e2f1c83e1485f89(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, v29, v107);
				v111 = v108;
				break 'b11;
			} else {
				v111 = splat(0u32 as u32);
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned((l64(cat_w(v111, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			v114 = a3.wrapping_add(368u64);
			v116 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v118 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v116 < v118)) {
				v123 = v116;
				break 'b14;
			} else {
				v123 = v118;
				break 'b14;
			}
		}
		(((v114 as u64)) as *mut u64).write_unaligned(((v123 as u64)));
		return ;
	}
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id003b536ab6149f8(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v23: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = i482841f689e32da5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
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
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i1e1d6904d7f2777f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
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
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id012129b556a3d4e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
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

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0cdd541ef3aaf99(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v11: R<1>;
	v0 = k;
	v5 = fla(cx.fp as u64 + 6400, 352);
	v6 = fla(cx.fp as u64 + 17664, 352);
	icc5e465b57c84824(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
	v8 = fla(cx.fp as u64 + 58880, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 58880), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v11 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v5);
	return v11;
}

