//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe fn i46b9dcb5bba29b9d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ic275794a3239adf2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `extra_col`, called.
pub(super) unsafe fn i46cdd481f457e64d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v23: R<2>;
	let mut v60: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	(v13, v14, v15, v16, v17) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v5);
	'l1: loop {
		'b6: {
			v18 = any(&v13);
			if v18 {
				v27 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v29 = clt_r(v14, splat(v27 as u32));
				v30 = and_r(v13, v29);
				v31 = any(&v30);
				if v31 {
					v35 = add_r(splat(64u32 as u32), mul_r(v14, splat(16u32 as u32)));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v35), 1);
					v39 = ceq_r(v38, splat(32u32 as u32));
					v40 = v39;
					v41 = and_r(v30, v40);
					v43 = bsl_r(v41, sub_r(v15, splat(1u32 as u32)), v15);
					v46 = bsl_r(v41, ceq_r(v15, splat(0u32 as u32)), v39);
					v47 = and_r(v30, v46);
					v48 = add_r(v35, splat(8u32 as u32));
					v51 = ld_u8(base_on(&v47, 0u64.wrapping_add((a0 as u64))), ix_on(v47, v48), 1);
					v53 = bsl_r(v47, v51, v16);
					v54 = orr_r(v17, v47);
					v55 = bic_r(v30, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16, v17) = (v55, v60, v43, v53, v54);
						continue 'l1;
					} else {
						(v20, v21, v22) = (v54, v43, v53);
						break 'b6;
					}
				} else {
					(v20, v21, v22) = (v17, v15, v16);
					break 'b6;
				}
			} else {
				(v20, v21, v22) = (v17, v15, v16);
				break 'b6;
			}
		}
		v23 = bic_r(v1, v20);
		return bsl_r(v23, v21, v22);
	}
}

/// `change_rows_change_items`'s chunk of every lane.
pub(super) unsafe fn i46e3e758d3fb97ad(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i1c49dbbf89298e4c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ord_rank`, called.
pub(super) unsafe fn i46fdd699e5237acc(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = ia29927882293fe89(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v52 = bsl_r(v28, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21) = (v28, v52, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `house_hash_items_n`, called.
pub(super) unsafe fn i4708ef3adaf0928f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `room_of_room_of_items`'s chunk of every lane.
pub(super) unsafe fn i4788f95e1b6ba6b6(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ic402ac0132a07a46(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_stmts_items_n`, called.
pub(super) unsafe fn i479feec092b333db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `po_subset`, called.
pub(super) unsafe fn i47c8f41032c3c4e3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v16: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	v2 = k;
	(v11, v12, v13) = (v2, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a2);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v25 = add_r(add_r(a1, splat(114688u32 as u32)), v12);
					v28 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v25), 1);
					v33 = ne64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v28, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
					v34 = and_r(v20, v33);
					v37 = bsl_r(v34, orr_r(v13, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v12.0[r], vdupq_n_u32(31))))))), v13);
					if v21 {
						v41 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v41, v37);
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

/// `replace_rows_replace`'s chunk of every lane.
pub(super) unsafe fn i47ed521c54f78794(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v49: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<2>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<2>;
	let mut v193: u32;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: bool;
	let mut v202: bool;
	let mut v199: u32;
	let mut v200: bool;
	let mut v204: bool;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: R<4>;
	let mut v249: bool;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v236: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v251: R<2>;
	let mut v240: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: bool;
	let mut v243: R<2>;
	let mut v273: R<2>;
	let mut v276: u32;
	let mut v283: u32;
	let mut v278: u32;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v322: u64;
	let mut v323: R<2>;
	let mut v292: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v329: u32;
	let mut v330: u32;
	let mut v297: bool;
	let mut v333: u32;
	let mut v334: u32;
	let mut v548: R<2>;
	let mut v549: u32;
	let mut v550: u32;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v551: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v343: u64;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: R<4>;
	let mut v351: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v319: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v360: R<4>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v363: R<4>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v567: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v570: u32;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: u32;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: u32;
	let mut v381: R<2>;
	let mut v383: R<4>;
	let mut v386: R<4>;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v390: R<4>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v582: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v586: R<2>;
	let mut v587: u32;
	let mut v600: R<2>;
	let mut v634: R<4>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v601: R<2>;
	let mut v603: R<4>;
	let mut v606: R<4>;
	let mut v607: R<2>;
	let mut v608: u32;
	let mut v610: R<4>;
	let mut v637: R<2>;
	let mut v638: u32;
	let mut v651: R<2>;
	let mut v623: R<4>;
	let mut v624: R<4>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v534: R<4>;
	let mut v535: R<2>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v449: R<2>;
	let mut v450: u32;
	let mut v615: u32;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v780: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v783: u32;
	let mut v784: u32;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v460: u32;
	let mut v660: u32;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v790: R<4>;
	let mut v791: R<2>;
	let mut v792: u32;
	let mut v794: u32;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v504: u32;
	let mut v479: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v488: R<4>;
	let mut v492: u32;
	let mut v797: u32;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v495: u32;
	let mut v496: u32;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v499: u64;
	let mut v500: u32;
	let mut v502: u32;
	let mut v696: R<2>;
	let mut v697: u32;
	let mut v710: R<2>;
	let mut v515: u32;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v711: R<4>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v719: R<4>;
	let mut v720: R<2>;
	let mut v761: u32;
	let mut v736: R<4>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v745: R<4>;
	let mut v749: u32;
	let mut v725: u32;
	let mut v692: R<4>;
	let mut v693: R<4>;
	let mut v752: u32;
	let mut v753: u32;
	let mut v756: u64;
	let mut v757: u32;
	let mut v759: u32;
	let mut v772: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v49 = 0u32;
		v52 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v92 = (cx.fp as u64 + 47616);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v15, v13, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v15, v13, v95);
			v103 = v11.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v12.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v14.wrapping_add(v112);
			v114 = v15.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v42.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words2(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words2(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = (cx.fp as u64 + 29184);
				{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v161 as u64) as *mut u8, 32); }
				v164 = (((v103.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v89, v164);
				v166 = (cx.fp as u64 + 29192);
				v167 = (((v166 as u64)) as *const u64).read_unaligned();
				v169 = v165.wrapping_add(((v167 as u64)));
				v171 = (((v103.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v172 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v89, v171);
				v173 = (cx.fp as u64 + 30720);
				{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v173 as u64) as *mut u8, 176); }
				v175 = (cx.fp as u64 + 36352);
				{ let f = [(v161 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v175 as u64) as *mut u8, 32); }
				v177 = (((v175 as u64)) as *const u64).read_unaligned();
				v178 = (v177 as u32);
				v179 = (cx.fp as u64 + 36380);
				v180 = (((v179 as u64)) as *const u32).read_unaligned();
				if ((v180 != 0u32)) {
					v193 = 0u32;
					break 'b28;
				} else {
					v185 = (((v169.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v187 = (((v169.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					v189 = splat(if ((v185 < v187)) { u32::MAX } else { 0 });
					v190 = bic_r(v9, v189);
					v191 = if any(&v190) { v187 } else { v185 };
					v193 = v191;
					break 'b28;
				}
			}
			'b31: {
				v194 = (cx.fp as u64 + 36376);
				v195 = (((v194 as u64)) as *const u32).read_unaligned();
				v196 = (v195 != 0u32);
				if v196 {
					v202 = v196;
					break 'b31;
				} else {
					v199 = (((v179 as u64)) as *const u32).read_unaligned();
					v200 = (v199 != 0u32);
					v202 = v200;
					break 'b31;
				}
			}
			'b34: {
				if v202 {
					v204 = (v178 != 4294967295u32);
					v207 = v204;
					break 'b34;
				} else {
					v207 = v202;
					break 'b34;
				}
			}
			'b37: {
				if v207 {
					v209 = i14bbab4b666cc2d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v9, v173, v178);
					v212 = v209;
					break 'b37;
				} else {
					v212 = splat(0u32 as u32);
					break 'b37;
				}
			}
			(v214, v215, v216) = (v9, v87, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v217 = any(&v214);
					if v217 {
						v220 = clt_r(v215, v212);
						v221 = and_r(v214, v220);
						v222 = any(&v221);
						if v222 {
							'b48: {
								v225 = (cx.fp as u64 + 36368);
								v226 = (((v225 as u64)) as *const u32).read_unaligned();
								v227 = (((v179 as u64)) as *const u32).read_unaligned();
								v228 = fla(cx.fp as u64 + 42496, 176);
								cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v173 as u64); 8], &v221, 176);
								if ((v227 != 0u32)) {
									v234 = i4e517b9e7dc23def(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v221, v228, v178, v215, splat64(v169 as u64), v226, v227.wrapping_sub(1u32), splat64(0u64 as u64), splat(0u32 as u32));
									v238 = v234;
									break 'b48;
								} else {
									v236 = iefef9b83c8602184(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v221, v228, v178, v215, splat64(v169 as u64), v226, splat64(0u64 as u64), splat(0u32 as u32));
									v238 = v236;
									break 'b48;
								}
							}
							v240 = bsl_r(v221, add_r(v216, v238), v216);
							if v222 {
								v243 = bsl_r(v221, add_r(v215, splat(v88 as u32)), v215);
								(v214, v215, v216) = (v221, v243, v240);
								continue 'l38;
							} else {
								(v246, v247, v248) = (v9, v87, v240);
								break 'b43;
							}
						} else {
							(v246, v247, v248) = (v9, v87, v216);
							break 'b43;
						}
					} else {
						(v246, v247, v248) = (v9, v87, v216);
						break 'b43;
					}
				}
				'l43: loop {
					'b51: {
						v249 = any(&v246);
						if v249 {
							v258 = clt_r(v247, splat(v193 as u32));
							v259 = and_r(v246, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (cx.fp as u64 + 36368);
								v264 = (((v263 as u64)) as *const u32).read_unaligned();
								v265 = (cx.fp as u64 + 36372);
								v266 = (((v265 as u64)) as *const u32).read_unaligned();
								v267 = i25a38fe42e60ec98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, splat64(v173 as u64), v178, splat64(v169 as u64), v247, v264, v266, splat64(0u64 as u64), splat(0u32 as u32));
								v269 = bsl_r(v259, add_r(v248, v267), v248);
								if v260 {
									v273 = bsl_r(v259, add_r(v247, splat(v88 as u32)), v247);
									(v246, v247, v248) = (v259, v273, v269);
									continue 'l43;
								} else {
									v251 = v269;
									break 'b51;
								}
							} else {
								v251 = v248;
								break 'b51;
							}
						} else {
							v251 = v248;
							break 'b51;
						}
					}
					'b58: {
						v252 = and_r(v87, splat(7));
						v253 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
						v254 = v88.checked_div(8u32).unwrap_or(0);
						v255 = (v254 <= 1u32);
						if v255 {
							v276 = { let v = words2(v251); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v283 = v276;
							break 'b58;
						} else {
							'b63: {
								v278 = { let v = words2(v251); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v280 = ceq_r(v252, splat(0u32 as u32));
								v281 = any(&v280);
								if v281 {
									{ let i = words2(v253); stj_u32(v280, splat(v278 as u32), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b63;
								} else {
									break 'b63;
								}
							}
							v292 = fla(cx.fp as u64 + 44544, 4);
							{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
							(v295, v296) = (v9, v252);
							'l65: loop {
								'b74: {
									v297 = any(&v295);
									if v297 {
										v304 = clt_r(v296, splat(v254 as u32));
										v305 = and_r(v295, v304);
										v306 = any(&v305);
										if v306 {
											v312 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v305, v296), 4);
											v313 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v305, add_r(v313, v312), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v306 {
												v319 = bsl_r(v305, add_r(v296, splat(8u32 as u32)), v296);
												(v295, v296) = (v305, v319);
												continue 'l65;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									} else {
										break 'b74;
									}
								}
								v299 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
								v300 = { let v = words2(v299); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v283 = v300;
								break 'b58;
							}
						}
					}
					'b64: {
						if v118 {
							v322 = v43.wrapping_add(0u64);
							v323 = i7d74189e460cf18f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v117, splat64(v172 as u64), v283);
							(((v322 as u64)) as *mut u32).write_unaligned((words2(v323)[last(&v117)] as u32));
							break 'b64;
						} else {
							break 'b64;
						}
					}
					'b71: {
						v329 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v330 = (words2(v212)[first(&v9)] as u32);
						if ((0u32 < v330)) {
							(v333, v334) = (0u32, 0u32);
							'l70: loop {
								'b83: {
									v335 = add_r(splat(v333 as u32), v87);
									v337 = clt_r(v335, v212);
									v338 = bic_r(v9, v337);
									v339 = any(&v337);
									if v339 {
										v343 = (cx.fp as u64 + 36368);
										v344 = (((v343 as u64)) as *const u32).read_unaligned();
										v345 = (((v179 as u64)) as *const u32).read_unaligned();
										v346 = fla(cx.fp as u64 + 42496, 176);
										cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v173 as u64); 8], &v337, 176);
										if ((v345 != 0u32)) {
											v356 = i4e517b9e7dc23def(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v337, v346, v178, v335, splat64(v169 as u64), v344, v345.wrapping_sub(1u32), splat64(0u64 as u64), splat(0u32 as u32));
											v351 = v356;
											break 'b83;
										} else {
											v358 = iefef9b83c8602184(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v337, v346, v178, v335, splat64(v169 as u64), v344, splat64(0u64 as u64), splat(0u32 as u32));
											v351 = v358;
											break 'b83;
										}
									} else {
										v351 = splat(v49 as u32);
										break 'b83;
									}
								}
								'b99: {
									v352 = bsl_r(v338, splat(0u32 as u32), v351);
									v353 = fla(cx.fp as u64 + 41216, 8);
									if v255 {
										v360 = fla(cx.fp as u64 + 44544, 4);
										{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
										(v365, v366) = (v352, 1u32);
										'l90: loop {
											v367 = { let v = words2(v365); let l = words2(splat(v366 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v368 = iota(cx.lid0 % 32);
											v370 = cge_r(v368, splat(v366 as u32));
											v371 = bic_r(v9, v370);
											v372 = bsl_r(v371, v365, v367);
											v374 = cge_r(v252, splat(v366 as u32));
											v376 = bsl_r(v374, add_r(v365, v372), v365);
											v377 = v366.wrapping_shl(1u32 as u32);
											if ((v377 < 8u32)) {
												(v365, v366) = (v376, v377);
												continue 'l90;
											} else {
												v381 = { let v = words2(v376); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let v: R<2> = v381; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
												v383 = fla(cx.fp as u64 + 44288, 8);
												{ let i = words2(iota(0)); stjf_u32(sub_r(v376, v352), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v386 = fla(cx.fp as u64 + 44292, 8);
												v387 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
												v388 = (((cx.fp as u64 + 44544).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v388 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v390 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v9, 8);
												break 'b99;
											}
										}
									} else {
										v363 = fla(cx.fp as u64 + 44544, 4);
										(v403, v404) = (v352, 1u32);
										'l91: loop {
											v405 = { let v = words2(v403); let l = words2(splat(v404 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v406 = iota(cx.lid0 % 32);
											v408 = cge_r(v406, splat(v404 as u32));
											v409 = bic_r(v9, v408);
											v410 = bsl_r(v409, v403, v405);
											v412 = cge_r(v252, splat(v404 as u32));
											v414 = bsl_r(v412, add_r(v403, v410), v403);
											v415 = v404.wrapping_shl(1u32 as u32);
											if ((v415 < 8u32)) {
												(v403, v404) = (v414, v415);
												continue 'l91;
											} else {
												'b108: {
													{ let v: R<2> = v414; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
													v421 = ceq_r(v252, splat(7u32 as u32));
													v422 = any(&v421);
													if v422 {
														v426 = add64(splat64(v42 as u64), mul64(cat_w(v253, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v427 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
														{ let i = words2(v253); stj_u32(v421, v427, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b149: {
													if ((v254 <= 8u32)) {
														v435 = clt_r(v252, splat(v254 as u32));
														v436 = bic_r(v9, v435);
														v440 = ld_u32(base_on(&v435, 0u64.wrapping_add((v42 as u64))), ix_on(v435, v252), 4);
														v441 = bsl_r(v436, splat(0u32 as u32), v440);
														(v449, v450) = (v441, 1u32);
														'l127: loop {
															v451 = { let v = words2(v449); let l = words2(splat(v450 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
															v453 = cge_r(v406, splat(v450 as u32));
															v454 = bic_r(v9, v453);
															v455 = bsl_r(v454, v449, v451);
															v457 = cge_r(v252, splat(v450 as u32));
															v459 = bsl_r(v457, add_r(v449, v455), v449);
															v460 = v450.wrapping_shl(1u32 as u32);
															if ((v460 < 8u32)) {
																(v449, v450) = (v459, v460);
																continue 'l127;
															} else {
																v464 = fla(cx.fp as u64 + 44288, 8);
																v465 = sub_r(v459, v441);
																v467 = { let v = words2(v465); let l = words2(and_r(v253, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																v468 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v467, v468), v352), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v472 = fla(cx.fp as u64 + 44292, 8);
																v473 = { let v = words2(v459); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																{ let i = words2(iota(0)); stjf_u32(v473, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b149;
															}
														}
													} else {
														'b141: {
															if v118 {
																'b152: {
																	if v118 {
																		if ((0u32 < v254)) {
																			(v495, v496) = (0u32, 0u32);
																			'l157: loop {
																				v499 = v42.wrapping_add((((v495 as u64)).wrapping_mul(4u64)));
																				v500 = (((v499 as u64)) as *const u32).read_unaligned();
																				(((v499 as u64)) as *mut u32).write_unaligned(v496);
																				v502 = v496.wrapping_add(v500);
																				if v118 {
																					v515 = v495.wrapping_add(1u32);
																					if v118 {
																						if ((v515 < v254)) {
																							(v495, v496) = (v515, v502);
																							continue 'l157;
																						} else {
																							v504 = v502;
																							break 'b152;
																						}
																					} else {
																						v504 = v502;
																						break 'b152;
																					}
																				} else {
																					v504 = v502;
																					break 'b152;
																				}
																			}
																		} else {
																			v504 = 0u32;
																			break 'b152;
																		}
																	} else {
																		v504 = 0u32;
																		break 'b152;
																	}
																}
																(((v42.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v504);
																break 'b141;
															} else {
																break 'b141;
															}
														}
														v479 = fla(cx.fp as u64 + 44288, 8);
														v483 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v253, 4);
														v484 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v483, v484), v352), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v488 = fla(cx.fp as u64 + 44292, 8);
														v492 = (((v42.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(iota(0)); stjf_u32(splat(v492 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b149;
													}
												}
												v445 = fla(cx.fp as u64 + 44288, 8);
												v446 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v9, 8);
												break 'b99;
											}
										}
									}
								}
								'b116: {
									v393 = fla(cx.fp as u64 + 45568, 8);
									v394 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v9, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v9, 8);
									v397 = cne_r(v352, splat(0u32 as u32));
									v400 = and_r(v397, splat(if ((v329 != 4294967295u32)) { u32::MAX } else { 0 }));
									v401 = any(&v400);
									if v401 {
										v523 = (cx.fp as u64 + 36368);
										v524 = (((v523 as u64)) as *const u32).read_unaligned();
										v525 = (((v179 as u64)) as *const u32).read_unaligned();
										v526 = v329.wrapping_add(v334);
										v527 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v528 = add_r(splat(v526 as u32), v527);
										v529 = fla(cx.fp as u64 + 42496, 176);
										cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v173 as u64); 8], &v400, 176);
										if ((v525 != 0u32)) {
											v542 = i4e517b9e7dc23def(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v400, v529, v178, v335, splat64(v169 as u64), v524, v525.wrapping_sub(1u32), splat64(v172 as u64), v528);
											break 'b116;
										} else {
											v544 = iefef9b83c8602184(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v400, v529, v178, v335, splat64(v169 as u64), v524, splat64(v172 as u64), v528);
											break 'b116;
										}
									} else {
										break 'b116;
									}
								}
								v534 = fla(cx.fp as u64 + 41220, 8);
								v535 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v536 = (((cx.fp as u64 + 41220).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v537 = v334.wrapping_add(v536);
								v538 = v333.wrapping_add(v88);
								if ((v538 < v330)) {
									(v333, v334) = (v538, v537);
									continue 'l70;
								} else {
									(v548, v549, v550) = (v9, 0u32, v537);
									break 'b71;
								}
							}
						} else {
							(v548, v549, v550) = (v9, 0u32, 0u32);
							break 'b71;
						}
					}
					'l71: loop {
						v551 = any(&v548);
						if v551 {
							v554 = splat(if ((v549 < v193)) { u32::MAX } else { 0 });
							v555 = and_r(v548, v554);
							v556 = any(&v555);
							if v556 {
								'b92: {
									v559 = add_r(splat(v549 as u32), v87);
									v561 = clt_r(v559, splat(v193 as u32));
									v562 = and_r(v555, v561);
									v563 = bic_r(v555, v561);
									v564 = any(&v562);
									if v564 {
										v567 = (cx.fp as u64 + 36368);
										v568 = (((v567 as u64)) as *const u32).read_unaligned();
										v569 = (cx.fp as u64 + 36372);
										v570 = (((v569 as u64)) as *const u32).read_unaligned();
										v571 = i25a38fe42e60ec98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v562, splat64(v173 as u64), v178, splat64(v169 as u64), v559, v568, v570, splat64(0u64 as u64), splat(0u32 as u32));
										v574 = v571;
										break 'b92;
									} else {
										v574 = splat(v49 as u32);
										break 'b92;
									}
								}
								'b113: {
									v575 = bsl_r(v563, splat(0u32 as u32), v574);
									v576 = fla(cx.fp as u64 + 41216, 8);
									v577 = and_r(v87, splat(7));
									v578 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
									v579 = v88.checked_div(8u32).unwrap_or(0);
									if ((v579 <= 1u32)) {
										'b110: {
											v582 = fla(cx.fp as u64 + 44544, 4);
											{ let i = words2(iota(0)); stj_u32(v555, splat(0u32 as u32), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v556 {
												(v586, v587) = (v575, 1u32);
												'l109: loop {
													v588 = { let v = words2(v586); let l = words2(splat(v587 as u32)); let b = bits(&v555); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v589 = iota(cx.lid0 % 32);
													v591 = cge_r(v589, splat(v587 as u32));
													v592 = bic_r(v555, v591);
													v593 = bsl_r(v592, v586, v588);
													v595 = cge_r(v577, splat(v587 as u32));
													v596 = and_r(v555, v595);
													v598 = bsl_r(v596, add_r(v586, v593), v586);
													if v556 {
														v615 = v587.wrapping_shl(1u32 as u32);
														if v556 {
															if ((v615 < 8u32)) {
																(v586, v587) = (v598, v615);
																continue 'l109;
															} else {
																v600 = v598;
																break 'b110;
															}
														} else {
															v600 = v598;
															break 'b110;
														}
													} else {
														v600 = v598;
														break 'b110;
													}
												}
											} else {
												v600 = v575;
												break 'b110;
											}
										}
										v601 = { let v = words2(v600); let l = words2(splat(7u32 as u32)); let b = bits(&v555); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let i = words2(iota(0)); stj_u32(v555, v601, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v603 = fla(cx.fp as u64 + 44288, 8);
										{ let i = words2(iota(0)); stj_u32(v555, sub_r(v600, v575), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v606 = fla(cx.fp as u64 + 44292, 8);
										v607 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
										v608 = (((cx.fp as u64 + 44544).wrapping_add(first(&v555) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stj_u32(v555, splat(v608 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v610 = fla(cx.fp as u64 + 45568, 8);
										cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v555, 8);
										break 'b113;
									} else {
										if v556 {
											'b122: {
												v634 = fla(cx.fp as u64 + 44544, 4);
												if v556 {
													(v637, v638) = (v575, 1u32);
													'l121: loop {
														v639 = { let v = words2(v637); let l = words2(splat(v638 as u32)); let b = bits(&v555); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
														v640 = iota(cx.lid0 % 32);
														v642 = cge_r(v640, splat(v638 as u32));
														v643 = bic_r(v555, v642);
														v644 = bsl_r(v643, v637, v639);
														v646 = cge_r(v577, splat(v638 as u32));
														v647 = and_r(v555, v646);
														v649 = bsl_r(v647, add_r(v637, v644), v637);
														if v556 {
															v660 = v638.wrapping_shl(1u32 as u32);
															if v556 {
																if ((v660 < 8u32)) {
																	(v637, v638) = (v649, v660);
																	continue 'l121;
																} else {
																	v651 = v649;
																	break 'b122;
																}
															} else {
																v651 = v649;
																break 'b122;
															}
														} else {
															v651 = v649;
															break 'b122;
														}
													}
												} else {
													v651 = v575;
													break 'b122;
												}
											}
											'b146: {
												{ let i = words2(iota(0)); stj_u32(v555, v651, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v654 = ceq_r(v577, splat(7u32 as u32));
												v655 = and_r(v555, v654);
												v656 = any(&v655);
												if v656 {
													v670 = add64(splat64(v42 as u64), mul64(cat_w(v578, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v671 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
													{ let i = words2(v578); stj_u32(v655, v671, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b146;
												} else {
													break 'b146;
												}
											}
											'b173: {
												if ((v579 <= 8u32)) {
													'b165: {
														v679 = clt_r(v577, splat(v579 as u32));
														v680 = and_r(v555, v679);
														v681 = bic_r(v555, v679);
														v685 = ld_u32(base_on(&v680, 0u64.wrapping_add((v42 as u64))), ix_on(v680, v577), 4);
														v686 = bsl_r(v681, splat(0u32 as u32), v685);
														if v556 {
															(v696, v697) = (v686, 1u32);
															'l164: loop {
																v698 = { let v = words2(v696); let l = words2(splat(v697 as u32)); let b = bits(&v555); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																v699 = iota(cx.lid0 % 32);
																v701 = cge_r(v699, splat(v697 as u32));
																v702 = bic_r(v555, v701);
																v703 = bsl_r(v702, v696, v698);
																v705 = cge_r(v577, splat(v697 as u32));
																v706 = and_r(v555, v705);
																v708 = bsl_r(v706, add_r(v696, v703), v696);
																if v556 {
																	v725 = v697.wrapping_shl(1u32 as u32);
																	if v556 {
																		if ((v725 < 8u32)) {
																			(v696, v697) = (v708, v725);
																			continue 'l164;
																		} else {
																			v710 = v708;
																			break 'b165;
																		}
																	} else {
																		v710 = v708;
																		break 'b165;
																	}
																} else {
																	v710 = v708;
																	break 'b165;
																}
															}
														} else {
															v710 = v686;
															break 'b165;
														}
													}
													v711 = fla(cx.fp as u64 + 44288, 8);
													v712 = sub_r(v710, v686);
													v714 = { let v = words2(v712); let l = words2(and_r(v578, splat(7u32 as u32))); let b = bits(&v555); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													v715 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stj_u32(v555, sub_r(add_r(v714, v715), v575), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v719 = fla(cx.fp as u64 + 44292, 8);
													v720 = { let v = words2(v710); let l = words2(splat(7u32 as u32)); let b = bits(&v555); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													{ let i = words2(iota(0)); stj_u32(v555, v720, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b173;
												} else {
													'b168: {
														v688 = and_r(v555, v117);
														v689 = any(&v688);
														if v689 {
															'b176: {
																if v689 {
																	if ((0u32 < v579)) {
																		(v752, v753) = (0u32, 0u32);
																		'l181: loop {
																			v756 = v42.wrapping_add((((v752 as u64)).wrapping_mul(4u64)));
																			v757 = (((v756 as u64)) as *const u32).read_unaligned();
																			(((v756 as u64)) as *mut u32).write_unaligned(v753);
																			v759 = v753.wrapping_add(v757);
																			if v689 {
																				v772 = v752.wrapping_add(1u32);
																				if v689 {
																					if ((v772 < v579)) {
																						(v752, v753) = (v772, v759);
																						continue 'l181;
																					} else {
																						v761 = v759;
																						break 'b176;
																					}
																				} else {
																					v761 = v759;
																					break 'b176;
																				}
																			} else {
																				v761 = v759;
																				break 'b176;
																			}
																		}
																	} else {
																		v761 = 0u32;
																		break 'b176;
																	}
																} else {
																	v761 = 0u32;
																	break 'b176;
																}
															}
															(((v42.wrapping_add((((v579 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v761);
															break 'b168;
														} else {
															break 'b168;
														}
													}
													v736 = fla(cx.fp as u64 + 44288, 8);
													v740 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v555, v578), 4);
													v741 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stj_u32(v555, sub_r(add_r(v740, v741), v575), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v745 = fla(cx.fp as u64 + 44292, 8);
													v749 = (((v42.wrapping_add((((v579 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words2(iota(0)); stj_u32(v555, splat(v749 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b173;
												}
											}
											v692 = fla(cx.fp as u64 + 44288, 8);
											v693 = fla(cx.fp as u64 + 45568, 8);
											cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v555, 8);
											break 'b113;
										} else {
											break 'b113;
										}
									}
								}
								'b136: {
									v623 = fla(cx.fp as u64 + 45568, 8);
									v624 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v555, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v555, 8);
									v627 = cne_r(v575, splat(0u32 as u32));
									v630 = and_r(v627, splat(if ((v329 != 4294967295u32)) { u32::MAX } else { 0 }));
									v631 = and_r(v555, v630);
									v632 = any(&v631);
									if v632 {
										v780 = (cx.fp as u64 + 36368);
										v781 = (((v780 as u64)) as *const u32).read_unaligned();
										v782 = (cx.fp as u64 + 36372);
										v783 = (((v782 as u64)) as *const u32).read_unaligned();
										v784 = v329.wrapping_add(v550);
										v785 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v787 = i25a38fe42e60ec98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v631, splat64(v173 as u64), v178, splat64(v169 as u64), v559, v781, v783, splat64(v172 as u64), add_r(splat(v784 as u32), v785));
										break 'b136;
									} else {
										break 'b136;
									}
								}
								v790 = fla(cx.fp as u64 + 41220, 8);
								v791 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v792 = (((cx.fp as u64 + 41220).wrapping_add(first(&v555) as u64 * 8)) as *const u32).read_unaligned();
								v794 = if any(&v555) { v550.wrapping_add(v792) } else { v550 };
								if v556 {
									v797 = if any(&v555) { v549.wrapping_add(v88) } else { v549 };
									(v548, v549, v550) = (v555, v797, v794);
									continue 'l71;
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
}

/// `ch_reads_from`, called.
pub(super) unsafe fn i4809e0cb19bd3ce1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `enc_pick`, called.
pub(super) unsafe fn i4810e337ed52c53f(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v7: R<2>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v100: u32;
	let mut v105: R<4>;
	let mut v106: u64;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<4>;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: bool;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: i64;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: i64;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: i64;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v199: R<4>;
	v4 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v14 as u64) as *mut u8, 248); }
	v16 = (cx.fp as u64 + 88);
	v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
	if v17 {
		v19 = v14.wrapping_add(96u64);
		v20 = fla(cx.fp as u64 + 12800, 64);
		cpy(at((cx.fp as u64 + 12800), iota(0), 64), [(v19 as u64); 8], &v4, 64);
		return ;
	} else {
		'b5: {
			v23 = fla(cx.fp as u64 + 7936, 64);
			v24 = (cx.fp as u64 + 84);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (((v14 as u64)) as *const i64).read_unaligned();
			v27 = (cx.fp as u64 + 15360);
			(((v27 as u64)) as *mut u32).write_unaligned(0u32);
			v29 = (cx.fp as u64 + 15364);
			(((v29 as u64)) as *mut u32).write_unaligned(0u32);
			v31 = (cx.fp as u64 + 15368);
			(((v31 as u64)) as *mut u32).write_unaligned(0u32);
			v33 = (cx.fp as u64 + 15372);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			v35 = (cx.fp as u64 + 15376);
			(((v35 as u64)) as *mut u32).write_unaligned(v25);
			v37 = (cx.fp as u64 + 15384);
			(((v37 as u64)) as *mut i64).write_unaligned(v26);
			v39 = (cx.fp as u64 + 15392);
			(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v41 = (cx.fp as u64 + 15400);
			(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v43 = (cx.fp as u64 + 15408);
			(((v43 as u64)) as *mut u64).write_unaligned(1u64);
			v45 = (cx.fp as u64 + 15416);
			(((v45 as u64)) as *mut u64).write_unaligned(0u64);
			v47 = (cx.fp as u64 + 17408);
			{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 64); }
			v49 = (cx.fp as u64 + 9984);
			{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 64); }
			cpy(at((cx.fp as u64 + 7936), iota(0), 64), [(v49 as u64); 8], &v4, 64);
			v52 = (cx.fp as u64 + 200);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 208);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v56 = v53.wrapping_add(v55);
			v57 = (cx.fp as u64 + 216);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			v59 = (cx.fp as u64 + 224);
			v60 = (((v59 as u64)) as *const u64).read_unaligned();
			v61 = v58.wrapping_add(v60);
			v62 = (cx.fp as u64 + 192);
			v63 = (((v62 as u64)) as *const u64).read_unaligned();
			if ((v56 < v63)) {
				v68 = v56;
				break 'b5;
			} else {
				v68 = v63;
				break 'b5;
			}
		}
		'b8: {
			v69 = (cx.fp as u64 + 232);
			v70 = (((v69 as u64)) as *const u64).read_unaligned();
			v72 = splat(if ((v70 < v68)) { u32::MAX } else { 0 });
			v73 = and_r(v4, v72);
			v74 = bic_r(v4, v72);
			v75 = (((base_on(&v73, (v69 as u64)) as u64)) as *const u64).read_unaligned();
			v76 = if any(&v74) { v68 } else { v75 };
			v77 = (cx.fp as u64 + 240);
			v78 = (((v77 as u64)) as *const u64).read_unaligned();
			v79 = (v78 == v61);
			if v79 {
				v81 = (((v77 as u64)) as *const u64).read_unaligned();
				v82 = (v81 < v76);
				v85 = v82;
				break 'b8;
			} else {
				v85 = v79;
				break 'b8;
			}
		}
		'b11: {
			v86 = splat(if v85 { u32::MAX } else { 0 });
			v87 = and_r(v4, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words2(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v91 = fla(cx.fp as u64 + 7940, 64);
				v92 = (cx.fp as u64 + 168);
				v93 = (((v92 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v87, splat(v93 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v95 = fla(cx.fp as u64 + 7944, 64);
				v96 = (cx.fp as u64 + 172);
				v97 = (((v96 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v87, splat(v97 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v99 = fla(cx.fp as u64 + 7948, 64);
				v100 = (((v24 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v87, splat(v100.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32) as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v105 = fla(cx.fp as u64 + 7984, 64);
				v106 = (((v57 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v87, splat64(v106 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v108 = fla(cx.fp as u64 + 7992, 64);
				v109 = (((v59 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v87, splat64(v109 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v111 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v87, 64);
				v115 = v87;
				break 'b11;
			} else {
				v115 = v7;
				break 'b11;
			}
		}
		v116 = bic_r(v4, v115);
		v117 = any(&v116);
		if v117 {
			v119 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v119 == v56)) {
				{ let i = words2(iota(0)); stj_u32(v116, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 7940, 64);
				v125 = (cx.fp as u64 + 160);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v116, splat(v126 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 7944, 64);
				v129 = (cx.fp as u64 + 164);
				v130 = (((v129 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v116, splat(v130 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 7948, 64);
				v133 = (cx.fp as u64 + 80);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v116, splat(v134 as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v136 = fla(cx.fp as u64 + 7984, 64);
				v137 = (((v52 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v116, splat64(v137 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v139 = fla(cx.fp as u64 + 7992, 64);
				v140 = (((v54 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v116, splat64(v140 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v116, 64);
				return ;
			} else {
				if v117 {
					'b20: {
						v146 = (((v77 as u64)) as *const u64).read_unaligned();
						v147 = (((v69 as u64)) as *const u64).read_unaligned();
						v148 = (v146 == v147);
						if v148 {
							v151 = (((v69 as u64)) as *const u64).read_unaligned();
							v152 = (((v62 as u64)) as *const u64).read_unaligned();
							v154 = if any(&v116) { ((v151 < v152)) } else { v148 };
							v157 = v154;
							break 'b20;
						} else {
							v157 = v148;
							break 'b20;
						}
					}
					'b23: {
						v158 = splat(if v157 { u32::MAX } else { 0 });
						v159 = and_r(v116, v158);
						v160 = any(&v159);
						if v160 {
							{ let i = words2(iota(0)); stj_u32(v159, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v163 = fla(cx.fp as u64 + 7940, 64);
							v164 = (cx.fp as u64 + 176);
							v165 = (((v164 as u64)) as *const u32).read_unaligned();
							{ let i = words2(iota(0)); stj_u32(v159, splat(v165 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v167 = fla(cx.fp as u64 + 7960, 64);
							v168 = (cx.fp as u64 + 24);
							v169 = (((v168 as u64)) as *const i64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v169 as u64), |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v171 = fla(cx.fp as u64 + 7968, 64);
							v172 = (cx.fp as u64 + 32);
							v173 = (((v172 as u64)) as *const i64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v173 as u64), |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v175 = fla(cx.fp as u64 + 7976, 64);
							v176 = (cx.fp as u64 + 184);
							v177 = (((v176 as u64)) as *const i64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v177 as u64), |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v179 = fla(cx.fp as u64 + 7984, 64);
							v180 = (((v69 as u64)) as *const u64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v180 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v182 = fla(cx.fp as u64 + 12800, 64);
							cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v159, 64);
							v184 = orr_r(v115, v159);
							v187 = v184;
							break 'b23;
						} else {
							v187 = v115;
							break 'b23;
						}
					}
					v188 = bic_r(v116, v187);
					v189 = any(&v188);
					if v189 {
						{ let i = words2(iota(0)); stj_u32(v188, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v192 = fla(cx.fp as u64 + 7940, 64);
						v193 = (cx.fp as u64 + 160);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v188, splat(v194 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v196 = fla(cx.fp as u64 + 7984, 64);
						v197 = (((v62 as u64)) as *const u64).read_unaligned();
						{ let i = words2(iota(0)); stj_u64(v188, splat64(v197 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v199 = fla(cx.fp as u64 + 12800, 64);
						cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v188, 64);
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
}

/// `wv_outputs`, called.
pub(super) unsafe fn i4850a0c273ef2f93(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: u32, a11: R<4>, a12: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v26: u32;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: u64;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v236: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v237: R<2>;
	let mut v292: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v294: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v320: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v342: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v26 = 0u32;
		v35 = (l64(a0)[first(&v5)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = (l64(a1)[first(&v5)] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v5, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a2)[first(&v5)] as u64);
		v46 = eq64(a2, splat64(v44 as u64));
		v47 = bic_r(v5, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a3)[first(&v5)] as u64);
		v51 = eq64(a3, splat64(v49 as u64));
		v52 = bic_r(v5, v51);
		v53 = orr_r(v48, v52);
		v54 = (l64(a4)[first(&v5)] as u64);
		v56 = eq64(a4, splat64(v54 as u64));
		v57 = bic_r(v5, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a5)[first(&v5)] as u64);
		v61 = eq64(a5, splat64(v59 as u64));
		v62 = bic_r(v5, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a6)[first(&v5)] as u64);
		v66 = eq64(a6, splat64(v64 as u64));
		v67 = bic_r(v5, v66);
		v68 = orr_r(v63, v67);
		v69 = (l64(a7)[first(&v5)] as u64);
		v71 = eq64(a7, splat64(v69 as u64));
		v72 = bic_r(v5, v71);
		v73 = orr_r(v68, v72);
		v74 = (l64(a11)[first(&v5)] as u64);
		v76 = eq64(a11, splat64(v74 as u64));
		v77 = bic_r(v5, v76);
		v78 = orr_r(v73, v77);
		v79 = any(&v78);
		if v79 {
			'b8: {
				v83 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 2]))), v5);
				v84 = ceq_r(v83, splat(6u32 as u32));
				v87 = orr_r(v84, ceq_r(v83, splat(8u32 as u32)));
				v88 = and_r(v5, v87);
				v89 = any(&v88);
				if v89 {
					v96 = ne64(a11, splat64(0u64 as u64));
					v97 = and_r(v88, v96);
					v98 = any(&v97);
					if v98 {
						i34682f78788a9777(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v97, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						(v101, v102) = (v88, 1u32);
						break 'b8;
					} else {
						(v101, v102) = (v88, 1u32);
						break 'b8;
					}
				} else {
					(v101, v102) = (v19, v26);
					break 'b8;
				}
			}
			v103 = bic_r(v5, v101);
			v104 = any(&v103);
			if v104 {
				'b15: {
					v109 = add64(a7, splat64(324u64 as u64));
					v110 = lda_u32(v109, v103);
					v117 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v103);
					v118 = i99fc047ee9f0c104(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v103, a1, v117);
					v120 = cne_r(v118, splat(0u32 as u32));
					v121 = and_r(v103, v120);
					v122 = any(&v121);
					if v122 {
						'b16: {
							v125 = fla(cx.fp as u64 + 9984, 280);
							v126 = (l64(a0)[first(&v121)] as u64);
							v128 = eq64(a0, splat64(v126 as u64));
							v129 = bic_r(v121, v128);
							v130 = (l64(a1)[first(&v121)] as u64);
							v132 = eq64(a1, splat64(v130 as u64));
							v133 = bic_r(v121, v132);
							v134 = orr_r(v129, v133);
							v135 = (l64(a4)[first(&v121)] as u64);
							v137 = eq64(a4, splat64(v135 as u64));
							v138 = bic_r(v121, v137);
							v139 = orr_r(v134, v138);
							v140 = (l64(a7)[first(&v121)] as u64);
							v142 = eq64(a7, splat64(v140 as u64));
							v143 = bic_r(v121, v142);
							v144 = orr_r(v139, v143);
							v145 = (l64(a6)[first(&v121)] as u64);
							v147 = eq64(a6, splat64(v145 as u64));
							v148 = bic_r(v121, v147);
							v149 = orr_r(v144, v148);
							v150 = any(&v149);
							if v150 {
								i0d005b3f023a81e0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v121, a0, a1, a4, a7, a8, a6);
								v159 = fla(cx.fp as u64 + 49664, 280);
								cpy(at((cx.fp as u64 + 9984), iota(0), 280), at((cx.fp as u64 + 49664), iota(0), 280), &v121, 280);
								break 'b16;
							} else {
								iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v121, v126, v130, v135, v140, a8, v145);
								v163 = fla(cx.fp as u64 + 49664, 280);
								cpy(at((cx.fp as u64 + 9984), iota(0), 280), at((cx.fp as u64 + 49664), iota(0), 280), &v121, 280);
								break 'b16;
							}
						}
						v166 = i48ab38c6bbf27b97(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v121, v125, a5, a9, a11, a12);
						v167 = bsl_r(v121, v166, splat(v102 as u32));
						v168 = orr_r(v101, v121);
						(v153, v154) = (v168, v167);
						break 'b15;
					} else {
						(v153, v154) = (v101, splat(v102 as u32));
						break 'b15;
					}
				}
				v155 = bic_r(v103, v153);
				v156 = any(&v155);
				if v156 {
					'b21: {
						v170 = lda_u32(v109, v155);
						v177 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v170, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v155);
						v178 = fla(cx.fp as u64 + 19200, 168);
						v179 = fla(cx.fp as u64 + 24576, 168);
						v180 = (l64(a0)[first(&v155)] as u64);
						v182 = eq64(a0, splat64(v180 as u64));
						v183 = bic_r(v155, v182);
						v184 = (l64(a2)[first(&v155)] as u64);
						v186 = eq64(a2, splat64(v184 as u64));
						v187 = bic_r(v155, v186);
						v188 = orr_r(v183, v187);
						v189 = (l64(a3)[first(&v155)] as u64);
						v191 = eq64(a3, splat64(v189 as u64));
						v192 = bic_r(v155, v191);
						v193 = orr_r(v188, v192);
						v194 = any(&v193);
						if v194 {
							i07e9e648ea7cee7e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v155, a0, a2, v177, a3);
							v198 = fla(cx.fp as u64 + 44032, 168);
							cpy(at((cx.fp as u64 + 24576), iota(0), 168), at((cx.fp as u64 + 44032), iota(0), 168), &v155, 168);
							break 'b21;
						} else {
							i43629f6db08a68ca(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v155, v180, v184, v177, v189);
							v202 = fla(cx.fp as u64 + 44032, 168);
							cpy(at((cx.fp as u64 + 24576), iota(0), 168), at((cx.fp as u64 + 44032), iota(0), 168), &v155, 168);
							break 'b21;
						}
					}
					'b24: {
						cpy(at((cx.fp as u64 + 19200), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v155, 168);
						v212 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v177), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v155);
						v213 = v212;
						if ((a10 == 1u32)) {
							break 'b24;
						} else {
							if ((a10 == 2u32)) {
								break 'b24;
							} else {
								if v156 {
									'b38: {
										if ((a10 == 3u32)) {
											v275 = i14e2748b62d87f47(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v155, a1, v178, v213, a7, a8, a9);
											v276 = lo::<2, 4>(v275);
											v278 = lo::<2, 4>(shr64(v275, (32u64 as u32) % 64));
											v279 = ia80aecc5714e2419(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v155, v178, v278, v276);
											(v288, v289, v290, v291) = (v155, v279, splat(if false { u32::MAX } else { 0 }), v19);
											'l37: loop {
												'b50: {
													v292 = any(&v288);
													if v292 {
														v297 = cne_r(v289, splat(4294967295u32 as u32));
														v298 = and_r(v288, v297);
														v299 = any(&v298);
														if v299 {
															v302 = id1c58a514297565e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v298, a1, v178, v213, a7, a8, a9, v289);
															v303 = v302;
															v304 = and_r(v298, v303);
															v305 = bsl_r(v304, splat(if true { u32::MAX } else { 0 }), v290);
															v306 = orr_r(v291, v304);
															v307 = bic_r(v298, v306);
															v308 = bic_r(v307, v153);
															v309 = any(&v308);
															if v309 {
																v312 = iad76ce9da9820b5d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v308, v178, v278, v276, v289);
																v313 = bsl_r(v308, v312, v289);
																(v288, v289, v290, v291) = (v308, v313, v305, v306);
																continue 'l37;
															} else {
																v294 = v305;
																break 'b50;
															}
														} else {
															v294 = v290;
															break 'b50;
														}
													} else {
														v294 = v290;
														break 'b50;
													}
												}
												if v156 {
													v316 = and_r(v294, splat(1));
													v320 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v155);
													v326 = cne_r(v316, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v327 = bic_r(v155, v326);
													v328 = bsl_r(v327, splat(0u32 as u32), splat(1u32 as u32));
													v286 = v328;
													break 'b38;
												} else {
													v286 = splat(0u32 as u32);
													break 'b38;
												}
											}
										} else {
											v281 = i36779011a1a52a75(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v155, a1, v178, v213, a7, a8, a9);
											v282 = v281;
											v283 = bic_r(v155, v282);
											v284 = bsl_r(v283, splat(0u32 as u32), splat(1u32 as u32));
											v286 = v284;
											break 'b38;
										}
									}
									if v156 {
										'b60: {
											v331 = ceq_r(v286, splat(1u32 as u32));
											v334 = and_r(v331, ne64(a11, splat64(0u64 as u64)));
											v335 = and_r(v155, v334);
											v336 = any(&v335);
											if v336 {
												i34682f78788a9777(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v335, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b60;
											} else {
												break 'b60;
											}
										}
										v342 = bsl_r(v155, v286, v154);
										v93 = v342;
										break 'b5;
									} else {
										v93 = v154;
										break 'b5;
									}
								} else {
									v93 = v154;
									break 'b5;
								}
							}
						}
					}
					v219 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v155);
					v220 = i14e2748b62d87f47(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v155, a1, v178, v213, a7, a8, a9);
					v221 = lo::<2, 4>(v220);
					v223 = lo::<2, 4>(shr64(v220, (32u64 as u32) % 64));
					v224 = ia80aecc5714e2419(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v155, v178, v223, v221);
					(v231, v232, v233) = (v155, v224, splat(0u32 as u32));
					'l27: loop {
						'b36: {
							v234 = any(&v231);
							if v234 {
								v240 = cne_r(v232, splat(4294967295u32 as u32));
								v241 = and_r(v231, v240);
								v242 = any(&v241);
								if v242 {
									'b47: {
										v245 = id1c58a514297565e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v241, a1, v178, v213, a7, a8, a9, v232);
										v246 = v245;
										v247 = and_r(v241, v246);
										v248 = any(&v247);
										if v248 {
											'b53: {
												v252 = ne64(a11, splat64(0u64 as u64));
												v253 = and_r(v247, v252);
												v254 = any(&v253);
												if v254 {
													i34682f78788a9777(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v253, a7, a8, a11, add_r(a12, v233), splat((1i64 as i32) as u32), v219, v232);
													break 'b53;
												} else {
													break 'b53;
												}
											}
											v266 = bsl_r(v247, add_r(v233, splat(1u32 as u32)), v233);
											v257 = v266;
											break 'b47;
										} else {
											v257 = v233;
											break 'b47;
										}
									}
									v258 = bic_r(v241, v153);
									v259 = any(&v258);
									if v259 {
										v268 = iad76ce9da9820b5d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v258, v178, v223, v221, v232);
										v269 = bsl_r(v258, v268, v232);
										(v231, v232, v233) = (v258, v269, v257);
										continue 'l27;
									} else {
										v236 = v257;
										break 'b36;
									}
								} else {
									v236 = v233;
									break 'b36;
								}
							} else {
								v236 = v233;
								break 'b36;
							}
						}
						v237 = bsl_r(v155, v236, v154);
						v93 = v237;
						break 'b5;
					}
				} else {
					v93 = v154;
					break 'b5;
				}
			} else {
				v93 = splat(v102 as u32);
				break 'b5;
			}
		} else {
			v91 = idc99dfcc078e19b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v35, v39, v44, v49, v54, v59, v64, v69, a8, a9, a10, v74, a12);
			v93 = v91;
			break 'b5;
		}
	}
	return v93;
}

/// `ch_counted`, called.
pub(super) unsafe fn i485da5934c6bed52(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v13: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: bool;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v55: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v75: bool;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v63: bool;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v93: u32;
	let mut v98: u32;
	let mut v102: u32;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v106: bool;
	let mut v129: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v116: bool;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v125: bool;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v18 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43, v44) = (v2, 0u32, v13, v7, false);
					'l9: loop {
						'b13: {
							v46 = 1200u32.wrapping_add(16u32.wrapping_mul(v41));
							v50 = (((base_on(&v40, (a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v51 = (v50 == 0u32);
							if v51 {
								v70 = (((base_on(&v40, (a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v72 = if any(&v40) { ((v70 > 0u32)) } else { v51 };
								v75 = v72;
								break 'b13;
							} else {
								v75 = v51;
								break 'b13;
							}
						}
						'b16: {
							if ((!v75)) {
								(v61, v62, v63) = (v43, v42, v44);
								break 'b16;
							} else {
								v81 = (((base_on(&v40, (a0.wrapping_add(((v46 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v86 = (((base_on(&v40, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v81)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v90 = (((base_on(&v40, (a0.wrapping_add(((v86.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v93 = (((base_on(&v40, (a0.wrapping_add(((v18 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v98 = (((base_on(&v40, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v93)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v102 = (((base_on(&v40, (a0.wrapping_add(((v98.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v90 != v102)) {
									(v61, v62, v63) = (v43, v42, v44);
									break 'b16;
								} else {
									v106 = any(&v40);
									if v106 {
										v110 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
										v111 = (((v110 as u64)) as *const u32).read_unaligned();
										if ((((v111 & 2u32)) != 0u32)) {
											v116 = if any(&v40) { false } else { v42 };
											v117 = orr_r(v43, v40);
											(v61, v62, v63) = (v117, v116, v44);
											break 'b16;
										} else {
											if v106 {
												v120 = (((v110 as u64)) as *const u32).read_unaligned();
												if ((((v120 & 1u32)) != 0u32)) {
													v125 = if any(&v40) { true } else { v44 };
													(v61, v62, v63) = (v43, v42, v125);
													break 'b16;
												} else {
													(v61, v62, v63) = (v43, v42, v44);
													break 'b16;
												}
											} else {
												(v61, v62, v63) = (v43, v42, v44);
												break 'b16;
											}
										}
									} else {
										(v61, v62, v63) = (v43, v42, v44);
										break 'b16;
									}
								}
							}
						}
						v64 = bic_r(v40, v61);
						v65 = any(&v64);
						if v65 {
							v129 = if any(&v64) { v41.wrapping_add(1u32) } else { v41 };
							if v65 {
								if ((v129 < a1)) {
									(v40, v41, v42, v43, v44) = (v64, v129, v62, v61, v63);
									continue 'l9;
								} else {
									(v53, v54, v55) = (v61, v63, v62);
									break 'b10;
								}
							} else {
								(v53, v54, v55) = (v61, v63, v62);
								break 'b10;
							}
						} else {
							(v53, v54, v55) = (v61, v63, v62);
							break 'b10;
						}
					}
				} else {
					(v53, v54, v55) = (v7, false, v13);
					break 'b10;
				}
			}
			v56 = bic_r(v2, v53);
			v57 = if any(&v56) { v54 } else { v55 };
			v38 = v57;
			break 'b6;
		}
	}
	return v38;
}

