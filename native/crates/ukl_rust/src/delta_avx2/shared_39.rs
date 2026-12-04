//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_key_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56b135f7d90b358b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v32: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	v1 = k;
	v11 = (l64(a0)[first(&v1)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v1, v13);
	v15 = any(&v14);
	if v15 {
		v20 = 0u32;
		'l3: loop {
			v24 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u8(v24, v1, splat(((v20 as u8)) as u32));
			sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 1]))), v1, splat(0u8 as u32));
			v32 = add_r(a1, splat(152u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(v32, splat(4u32.wrapping_mul(v20) as u32)), R([vdupq_n_u32(0); 1]))), v1, splat(0u32 as u32));
			v38 = any(&v1);
			if v38 {
				v40 = v20.wrapping_add(1u32);
				if v38 {
					if ((v40 < 64u32)) {
						v20 = v40;
						continue 'l3;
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
		i563c9b82344092db(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
		return ;
	}
}

/// `wv_seeds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56b29e63f2600dab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<1>;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	'b10: {
		'b5: {
			v10 = k;
			v22 = (((a2.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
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
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v63 = i85cff4f838442132(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
								v64 = v62.wrapping_sub(v63);
								v37 = v64;
								break 'b10;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				if v51 {
					v69 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v70 = i85cff4f838442132(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
					v71 = v69.wrapping_sub(v70);
					v37 = v71;
					break 'b10;
				} else {
					'b26: {
						if ((a4 == 4u32)) {
							v76 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v76 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					if ((v22 != 0u32)) {
						v85 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v87 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v88 = v85.wrapping_mul(v87);
						v37 = v88;
						break 'b10;
					} else {
						v91 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v93 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v94 = v91.wrapping_mul(v93);
						v37 = v94;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56e52d501d8b9ef5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: R<1>;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v24 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, splat(v28 as u32));
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `sk_log2_q30`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56f8606720d90d06(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<1, 2>(v10)), R([vdupq_n_u32(0); 1])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<1, 2>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56f9835b1119abf4(cx: Cx) {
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
	idecdbdfd2b1ec126(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `named_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i573496443e725e83(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	'b4: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a3)[first(&v0)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla(cx.fp as u64 + 7424, 12);
			zro(at((cx.fp as u64 + 7424), iota(0), 12), &v0, 12);
			v33 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 7428, 12);
			v37 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v37, |j| (((cx.fp as u64 + 7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 7432, 12);
			v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			(v48, v49) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b8: {
					v50 = any(&v0);
					if v50 {
						v52 = 0u32;
						'l7: loop {
							v53 = fla(cx.fp as u64 + 8448, 32);
							v55 = ((v52 as u64)).wrapping_mul(8u64);
							v56 = add64(v53, splat64(v55 as u64));
							v57 = lda_u64(a1, v0);
							v58 = lo::<1, 2>(v57);
							v60 = ((v48 as u64)).wrapping_mul(4u64);
							v62 = ld_u32(((cx.fp as u64 + 7424).wrapping_add((v60 as u64))) as *const u8, iota(0), 12);
							v64 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v58, a2, add_r(v62, splat(v52 as u32)));
							{ let i = words1(iota(0)); stj_u64(v0, v64, |j| (((cx.fp as u64 + 8448).wrapping_add((v55 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v50 {
								v79 = v52.wrapping_add(1u32);
								if v50 {
									if ((v79 < 4u32)) {
										v52 = v79;
										continue 'l7;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				}
				'b15: {
					v68 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
					v69 = lo::<1, 2>(v68);
					v70 = fla(cx.fp as u64 + 8448, 32);
					v71 = fla(cx.fp as u64 + 9472, 12);
					v72 = i715379d6aaa63d9b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v69, v70, v71);
					v73 = v72;
					v74 = and_r(v0, v73);
					v75 = any(&v74);
					if v75 {
						v89 = bsl_r(v74, orr_r(v49, splat(1u32.wrapping_shl(v48 as u32) as u32)), v49);
						v92 = add64(a3, splat64((((v48 as u64)).wrapping_mul(4u64)) as u64));
						v93 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
						sta_u32(v92, v74, v93);
						v97 = v89;
						break 'b15;
					} else {
						v97 = v49;
						break 'b15;
					}
				}
				if v50 {
					v99 = v48.wrapping_add(1u32);
					if v50 {
						if ((v99 < 3u32)) {
							(v48, v49) = (v99, v97);
							continue 'l3;
						} else {
							v46 = v97;
							break 'b4;
						}
					} else {
						v46 = v97;
						break 'b4;
					}
				} else {
					v46 = v97;
					break 'b4;
				}
			}
		} else {
			v44 = i5cd91541e04730e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2, v23);
			v46 = v44;
			break 'b4;
		}
	}
	return v46;
}

/// `ix_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i577fb4e426ec72c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = a4.wrapping_mul(16u32);
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v12 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v12 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), splat(v12 as u32));
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, splat(v12 as u32)), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), splat(a4 as u32));
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, splat(a4 as u32)), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i4a157fc8bbb15d0e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, splat(a4 as u32)), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `enc_join`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i578ac9678c300f37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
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
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v312: R<2>;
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
		v34 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v41 = fla(cx.fp as u64 + 13056, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 13064, 88);
		v44 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v44 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 13072, 88);
		v47 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v47, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v49 = add64(v41, splat64(40u64 as u64));
		v50 = (cx.fp as u64 + 21504);
		(((v50 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v53 = (cx.fp as u64 + 21512);
		(((v53 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v55 = (cx.fp as u64 + 22016);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v55 as u64) as *mut u8, 16); }
		v57 = (cx.fp as u64 + 15872);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v57 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), [(v57 as u64); 8], &v4, 16);
		v60 = add64(v41, splat64(56u64 as u64));
		(((v50 as u64)) as *mut u64).write_unaligned(0u64);
		(((v53 as u64)) as *mut i64).write_unaligned(v44);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v55 as u64) as *mut u8, 16); }
		v64 = (cx.fp as u64 + 16384);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v64 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), [(v64 as u64); 8], &v4, 16);
		v67 = fla(cx.fp as u64 + 13128, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v69 = fla(cx.fp as u64 + 13136, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v71 = fla(cx.fp as u64 + 13140, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(v36 as u32), |j| (((cx.fp as u64 + 13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
					v102 = (cx.fp as u64 + 18432);
					v106 = (((v34.wrapping_add(((v81.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v102 as u64)) as *mut u64).write_unaligned(v106);
					v108 = (cx.fp as u64 + 18440);
					v112 = (((v34.wrapping_add(((v81.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v108 as u64)) as *mut i64).write_unaligned(v112);
					v114 = (cx.fp as u64 + 18944);
					v118 = (((v34.wrapping_add(((v81.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v118);
					v120 = (cx.fp as u64 + 18952);
					v124 = (((v34.wrapping_add(((v81.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v120 as u64)) as *mut i64).write_unaligned(v124);
					v129 = (((v34.wrapping_add(((v81.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v132 = v34.wrapping_add(((v81.wrapping_add(48u32) as u64)));
					v133 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
					(((v132 as u64)) as *mut u64).write_unaligned((l64(v133)[last(&v4)] as u64));
					v137 = v34.wrapping_add(((v81.wrapping_add(60u32) as u64)));
					v138 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
					(((v137 as u64)) as *mut u32).write_unaligned((words1(v138)[last(&v4)] as u32));
					v140 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
					v142 = lt64s(splat64(v97 as u64), v140);
					v143 = and_r(v4, v142);
					v144 = bic_r(v4, v142);
					v145 = bsl_w(v143, splat64(v97 as u64), v76);
					v146 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
					v147 = bsl_w(v144, v146, v145);
					{ let i = words1(iota(0)); stj_u64(v4, v147, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v149 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
					v151 = lt64s(v149, splat64(v101 as u64));
					v152 = and_r(v4, v151);
					v153 = bic_r(v4, v151);
					v154 = bsl_w(v152, splat64(v101 as u64), v77);
					v155 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
					v156 = bsl_w(v153, v155, v154);
					{ let i = words1(iota(0)); stj_u64(v4, v156, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v158 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
					v160 = lt64s(v158, splat64(v97 as u64));
					v161 = and_r(v4, v160);
					v162 = bic_r(v4, v160);
					v163 = bsl_w(v161, splat64(v97 as u64), v78);
					v164 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
					v165 = bsl_w(v162, v164, v163);
					{ let i = words1(iota(0)); stj_u64(v4, v165, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v167 = fla(cx.fp as u64 + 19712, 16);
					v168 = (l64(v49)[first(&v4)] as u64);
					v170 = eq64(v49, splat64(v168 as u64));
					v171 = bic_r(v4, v170);
					v172 = any(&v171);
					if v172 {
						ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v49, splat64(v102 as u64));
						v175 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b15;
					} else {
						i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v168, v102);
						v179 = (cx.fp as u64 + 23040);
						cpy(at((cx.fp as u64 + 19712), iota(0), 16), [(v179 as u64); 8], &v4, 16);
						break 'b15;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19712), iota(0), 16), &v4, 16);
					v183 = fla(cx.fp as u64 + 20224, 16);
					v184 = (l64(v60)[first(&v4)] as u64);
					v186 = eq64(v60, splat64(v184 as u64));
					v187 = bic_r(v4, v186);
					v188 = any(&v187);
					if v188 {
						i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v60, splat64(v114 as u64));
						v191 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b21;
					} else {
						i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v184, v114);
						v195 = (cx.fp as u64 + 23040);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v195 as u64); 8], &v4, 16);
						break 'b21;
					}
				}
				'b25: {
					cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 20224), iota(0), 16), &v4, 16);
					v199 = (v129 & 65535u32);
					v200 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u32(v4, add_r(v200, splat(v199 as u32)), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v203 = (v94 as u64);
					v204 = (v101 as u64);
					v207 = (v204.wrapping_sub(((v97 as u64))).leading_zeros() as u64);
					v211 = v203.wrapping_mul(((64u32.wrapping_sub(((v207 as u32))) as u64)));
					v212 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v4, add64(v212, splat64(v211 as u64)), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
		v87 = fla(cx.fp as u64 + 13080, 88);
		v88 = (v36 == 0u32);
		if v88 {
			v235 = splat64((0i64 as i64) as u64);
			break 'b10;
		} else {
			v233 = ib026a6c4a4302455(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, 0u32);
			v235 = v233;
			break 'b10;
		}
	}
	'b16: {
		{ let i = words1(iota(0)); stj_u64(v4, v235, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v237 = fla(cx.fp as u64 + 13088, 88);
		if v88 {
			v245 = splat64((0i64 as i64) as u64);
			break 'b16;
		} else {
			v240 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
			v242 = ib026a6c4a4302455(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, v36.wrapping_sub(1u32));
			v243 = ie7434f36324a09ad(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v240, v242, v36);
			v245 = v243;
			break 'b16;
		}
	}
	'b22: {
		{ let i = words1(iota(0)); stj_u64(v4, v245, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v248 = add64(splat64(v34 as u64), cat_w(a2, R([vdupq_n_u32(0); 1])));
		v249 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
		{ let i = words1(a2); stj_u64(v4, v249, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v251 = add_r(a2, splat(8u32 as u32));
		v253 = add64(splat64(v34 as u64), cat_w(v251, R([vdupq_n_u32(0); 1])));
		v254 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words1(v251); stj_u64(v4, v254, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v256 = add_r(a2, splat(16u32 as u32));
		v258 = add64(splat64(v34 as u64), cat_w(v256, R([vdupq_n_u32(0); 1])));
		v259 = fla(cx.fp as u64 + 13096, 88);
		v260 = ld_u64(((cx.fp as u64 + 13096)) as *const u8, iota(0), 88);
		{ let i = words1(v256); stj_u64(v4, v260, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v262 = add_r(a2, splat(24u32 as u32));
		v264 = add64(splat64(v34 as u64), cat_w(v262, R([vdupq_n_u32(0); 1])));
		v265 = fla(cx.fp as u64 + 13104, 88);
		v266 = ld_u64(((cx.fp as u64 + 13104)) as *const u8, iota(0), 88);
		{ let i = words1(v262); stj_u64(v4, v266, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v268 = add_r(a2, splat(32u32 as u32));
		v270 = add64(splat64(v34 as u64), cat_w(v268, R([vdupq_n_u32(0); 1])));
		v271 = fla(cx.fp as u64 + 13112, 88);
		v272 = ld_u64(((cx.fp as u64 + 13112)) as *const u8, iota(0), 88);
		{ let i = words1(v268); stj_u64(v4, v272, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v274 = add_r(a2, splat(40u32 as u32));
		v276 = add64(splat64(v34 as u64), cat_w(v274, R([vdupq_n_u32(0); 1])));
		v277 = fla(cx.fp as u64 + 13120, 88);
		v278 = ld_u64(((cx.fp as u64 + 13120)) as *const u8, iota(0), 88);
		{ let i = words1(v274); stj_u64(v4, v278, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v280 = add_r(a2, splat(48u32 as u32));
		v282 = add64(splat64(v34 as u64), cat_w(v280, R([vdupq_n_u32(0); 1])));
		v283 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
		{ let i = words1(v280); stj_u64(v4, v283, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v285 = add_r(a2, splat(56u32 as u32));
		v287 = add64(splat64(v34 as u64), cat_w(v285, R([vdupq_n_u32(0); 1])));
		v288 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
		{ let i = words1(v285); stj_u32(v4, v288, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v290 = add_r(a2, splat(60u32 as u32));
		v292 = add64(splat64(v34 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
		v293 = ld_u32(((cx.fp as u64 + 13140)) as *const u8, iota(0), 88);
		{ let i = words1(v290); stj_u32(v4, v293, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v295 = add_r(a2, splat(64u32 as u32));
		v297 = add64(splat64(v34 as u64), cat_w(v295, R([vdupq_n_u32(0); 1])));
		v298 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
		{ let i = words1(v295); stj_u64(v4, v298, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v300 = add_r(a2, splat(72u32 as u32));
		v302 = add64(splat64(v34 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
		v303 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
		{ let i = words1(v300); stj_u64(v4, v303, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v305 = add_r(a2, splat(80u32 as u32));
		v307 = add64(splat64(v34 as u64), cat_w(v305, R([vdupq_n_u32(0); 1])));
		v308 = ld_u64(((cx.fp as u64 + 13088)) as *const u8, iota(0), 88);
		{ let i = words1(v305); stj_u64(v4, v308, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v310 = add_r(a2, splat(88u32 as u32));
		v312 = add64(splat64(v34 as u64), cat_w(v310, R([vdupq_n_u32(0); 1])));
		if v86 {
			v316 = 1u32;
			break 'b22;
		} else {
			v316 = 0u32;
			break 'b22;
		}
	}
	{ let i = words1(v310); stj_u32(v4, splat(v316 as u32), |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i579e1cd015dd036f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i13087c7945899afc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i579f34afdc9e7edf(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i7e7b7de815b010fd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
							} else {
								break 'b6;
							}
						} else {
							break 'b6;
						}
					} else {
						break 'b6;
					}
				}
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57bf90799154c591(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v59: u64;
	let mut v63: u8;
	let mut v67: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u8;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: u32;
	let mut v108: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v110: u32;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: u32;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: bool;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v222: u64;
	let mut v225: u64;
	let mut v228: u64;
	let mut v233: u32;
	let mut v241: u32;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v258: R<1>;
	let mut v261: u64;
	let mut v259: bool;
	let mut v267: bool;
	'b4: {
		v14 = k;
		v40 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a1 as u64)) as *const u64).read_unaligned();
		v43 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v41.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v52 = v49.wrapping_sub(v51);
		if ((0u32 < v47)) {
			v55 = 0u32;
			'l3: loop {
				'b9: {
					v56 = (cx.fp as u64 + 14080);
					v59 = v56.wrapping_add((((v55 as u64)).wrapping_mul(4u64)));
					v63 = (((v40.wrapping_add(((32u32.wrapping_add(v55) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v63 as u32)) == 1u32)) {
						v106 = 8u32;
						break 'b9;
					} else {
						v106 = 65540u32;
						break 'b9;
					}
				}
				(((v59 as u64)) as *mut u32).write_unaligned(v106);
				v108 = any(&v14);
				if v108 {
					v110 = v55.wrapping_add(1u32);
					if v108 {
						if ((v110 < v47)) {
							v55 = v110;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v67 = (cx.fp as u64 + 16128);
	core::ptr::write_bytes((v67 as u64) as *mut u8, 0, 24);
	(((v67 as u64)) as *mut u32).write_unaligned(65540u32);
	v70 = (cx.fp as u64 + 16132);
	(((v70 as u64)) as *mut u32).write_unaligned(8u32);
	v72 = (cx.fp as u64 + 16136);
	(((v72 as u64)) as *mut u32).write_unaligned(4u32);
	v74 = (cx.fp as u64 + 16140);
	(((v74 as u64)) as *mut u32).write_unaligned(4u32);
	v76 = (cx.fp as u64 + 16144);
	(((v76 as u64)) as *mut u32).write_unaligned(4u32);
	v78 = (cx.fp as u64 + 16148);
	(((v78 as u64)) as *mut u32).write_unaligned(4u32);
	v80 = (cx.fp as u64 + 16896);
	core::ptr::write_bytes((v80 as u64) as *mut u8, 0, 8);
	(((v80 as u64)) as *mut u32).write_unaligned(65540u32);
	v83 = (cx.fp as u64 + 16900);
	(((v83 as u64)) as *mut u32).write_unaligned(4u32);
	v85 = (cx.fp as u64 + 14080);
	v87 = (((v40.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v89 = i4fbc325655829c6e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v85, v47, ((v87 as u32)), v51);
	v90 = i4fbc325655829c6e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v67, 6u32, 0u32, v49);
	v91 = i4fbc325655829c6e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v80, 2u32, 0u32, v52);
	v92 = ceq_r(v89, splat(4294967295u32 as u32));
	v94 = orr_r(v92, ceq_r(v90, splat(4294967295u32 as u32)));
	v97 = orr_r(v94, ceq_r(v91, splat(4294967295u32 as u32)));
	v98 = and_r(v14, v97);
	v99 = bic_r(v14, v98);
	v100 = any(&v99);
	if v100 {
		'b14: {
			if ((v43 != 4294967295u32)) {
				v121 = fla(cx.fp as u64 + 17920, 80);
				v122 = fla(cx.fp as u64 + 20480, 80);
				i9713f6f9a9598139(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0, v43);
				v124 = fla(cx.fp as u64 + 34816, 80);
				cpy(at((cx.fp as u64 + 20480), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v99, 80);
				cpy(at((cx.fp as u64 + 17920), iota(0), 80), at((cx.fp as u64 + 20480), iota(0), 80), &v99, 80);
				v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0, v43);
				v129 = (((v127.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v130 = (v129 as u32);
				v131 = fla(cx.fp as u64 + 17968, 80);
				v132 = ld_u32(((cx.fp as u64 + 17968)) as *const u8, iota(0), 80);
				v133 = add_r(v89, splat(8u32 as u32));
				{ let i = words1(v133); stj_u32(v99, v132, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v137 = add_r(v89, splat(208u32 as u32));
				{ let i = words1(v137); stj_u32(v99, splat(v43 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v141 = add_r(v89, splat(144u32 as u32));
				v143 = add64(splat64(a2 as u64), cat_w(v141, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v141); stj_u64(v99, splat64(((v130 as i64)) as u64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v146 = add_r(v89, splat(4u32 as u32));
				v148 = add64(splat64(a2 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
				v149 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v99, v146), 1);
				{ let i = words1(v146); stj_u32(v99, orr_r(v149, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b21: {
			v154 = fla(cx.fp as u64 + 17920, 216);
			icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0);
			v156 = fla(cx.fp as u64 + 41984, 216);
			cpy(at((cx.fp as u64 + 17920), iota(0), 216), at((cx.fp as u64 + 41984), iota(0), 216), &v99, 216);
			v158 = ld_u32(((cx.fp as u64 + 17920)) as *const u8, iota(0), 216);
			v159 = (((cx.fp as u64 + 17920).wrapping_add(first(&v99) as u64 * 216)) as *const u32).read_unaligned();
			v160 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a2, a5, 1u32, v89, v159, true);
			v161 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
			v162 = v161;
			v163 = bic_r(v99, v162);
			v164 = any(&v163);
			if v164 {
				v166 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v163, a2, a5, 1u32, v90, 0u32, false);
				v168 = bsl_r(v163, ceq_r(v166, R([vdupq_n_u32(0); 1])), v161);
				v171 = v168;
				break 'b21;
			} else {
				v171 = v161;
				break 'b21;
			}
		}
		'b24: {
			v172 = v171;
			v173 = bic_r(v99, v172);
			v174 = any(&v173);
			if v174 {
				v176 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v173, a2, a5, 1u32, v91, 0u32, false);
				v178 = bsl_r(v173, ceq_r(v176, R([vdupq_n_u32(0); 1])), v171);
				v181 = v178;
				break 'b24;
			} else {
				v181 = v171;
				break 'b24;
			}
		}
		v182 = v181;
		v183 = and_r(v99, v182);
		v184 = orr_r(v98, v183);
		v185 = bic_r(v99, v184);
		v186 = any(&v185);
		if v186 {
			'b29: {
				v189 = (((v40.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v190 = (v189 != 0u32);
				v191 = (!v190);
				if v191 {
					v194 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v185, a2, a5, 1u32, v89, v51);
					v196 = bsl_r(v185, ceq_r(v194, R([vdupq_n_u32(0); 1])), splat(if v191 { u32::MAX } else { 0 }));
					v199 = v196;
					break 'b29;
				} else {
					v199 = splat(if v191 { u32::MAX } else { 0 });
					break 'b29;
				}
			}
			'b32: {
				v200 = v199;
				v201 = bic_r(v185, v200);
				v202 = any(&v201);
				if v202 {
					v204 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v201, a2, a5, 1u32, v91, v52);
					v206 = bsl_r(v201, ceq_r(v204, R([vdupq_n_u32(0); 1])), v199);
					v209 = v206;
					break 'b32;
				} else {
					v209 = v199;
					break 'b32;
				}
			}
			v210 = v209;
			v211 = and_r(v185, v210);
			v212 = orr_r(v184, v211);
			v213 = bic_r(v185, v212);
			v214 = any(&v213);
			if v214 {
				'b38: {
					(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
					(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
					(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
					v222 = a2.wrapping_add(336u64);
					(((v222 as u64)) as *mut u64).write_unaligned((l64(cat_w(v89, R([vdupq_n_u32(0); 1])))[last(&v213)] as u64));
					v225 = a2.wrapping_add(344u64);
					(((v225 as u64)) as *mut u64).write_unaligned((l64(cat_w(v90, R([vdupq_n_u32(0); 1])))[last(&v213)] as u64));
					v228 = a2.wrapping_add(352u64);
					(((v228 as u64)) as *mut u64).write_unaligned((l64(cat_w(v91, R([vdupq_n_u32(0); 1])))[last(&v213)] as u64));
					if v214 {
						v233 = 360u32;
						'l37: loop {
							(((a2.wrapping_add(((v233 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v214 {
								v241 = v233.wrapping_add(4u32);
								if v214 {
									if ((v241 < 432u32)) {
										v233 = v241;
										continue 'l37;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							} else {
								break 'b38;
							}
						}
					} else {
						break 'b38;
					}
				}
				'b47: {
					if v190 {
						v249 = i7c8bc837906a39da(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v213, a0, a2, v51, a5);
						v251 = ceq_r(v249, splat(4294967295u32 as u32));
						v252 = and_r(v213, v251);
						v253 = orr_r(v212, v252);
						v254 = bic_r(v213, v253);
						v255 = any(&v254);
						if v255 {
							v261 = a2.wrapping_add(392u64);
							(((v261 as u64)) as *mut u64).write_unaligned((l64(cat_w(v249, R([vdupq_n_u32(0); 1])))[last(&v254)] as u64));
							v258 = v254;
							break 'b47;
						} else {
							v258 = v254;
							break 'b47;
						}
					} else {
						v258 = v213;
						break 'b47;
					}
				}
				v259 = any(&v258);
				if v259 {
					v267 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v258, a5, a4, ((v45 as u64)));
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
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57d3b5f9af46a0a7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = if805c62db663345c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = if805c62db663345c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

