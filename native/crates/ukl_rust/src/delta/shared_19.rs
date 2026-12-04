//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_label_put`, called.
pub(super) unsafe fn i309b47aa37c9c40e(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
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
			i8ec0376e3cec7632(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1df203ae2c2f6d8a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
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

/// `wave_source_count_items_inner`, called.
pub(super) unsafe fn i30acd18cc25e8e3d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_lang_name`, called.
pub(super) unsafe fn i30b7d711c1d566ff(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla(cx.fp as u64 + 1536, 24);
	zro(at((cx.fp as u64 + 1536), iota(0), 24), &v3, 24);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64 + 1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 1544, 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64 + 1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 1548, 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64 + 1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 1552, 24);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 2560, 24);
	cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v3, 24);
	return ;
}

/// `fx_checked_here`, called.
pub(super) unsafe fn i30ccb6c249bf8b43(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v34: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v51: bool;
	'b10: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = 8u32.wrapping_mul(a1);
			v28 = (((v15.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = (v28 == 1u32);
					if v34 {
						v43 = (((v15.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v44 = (v43 == v21);
						v47 = v44;
						break 'b10;
					} else {
						v47 = v34;
						break 'b10;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v49 = (v28 == 3u32);
			v47 = v49;
			break 'b10;
		} else {
			v51 = (v28 == 0u32);
			v47 = v51;
			break 'b10;
		}
	}
	return v47;
}

/// `consolidate_places_items_n`, called.
pub(super) unsafe fn i312e028163543039(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<4>;
	let mut v118: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 82432, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
			v34 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v38);
		v40 = fla(cx.fp as u64 + 62464, 64);
		cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v51 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
				v54 = fla(cx.fp as u64 + 25600, 216);
				v55 = (l64(v11)[first(&v47)] as u64);
				v57 = eq64(v11, splat64(v55 as u64));
				v58 = bic_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v65 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v69 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v72 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v73 = fla(cx.fp as u64 + 32512, 216);
				if v59 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v76 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v80 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			'b15: {
				v84 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v85 = add_r(v72, v84);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v87 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v89 = lda_u32(add64(v87, splat64(4u64 as u64)), v47);
				v90 = mul_r(v85, v89);
				v92 = cgt_r(v53, v90);
				v93 = bic_r(v47, v92);
				v94 = bsl_r(v93, v90, v53);
				v95 = fla(cx.fp as u64 + 39424, 216);
				if v59 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v98 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v102 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				}
			}
			'b18: {
				v105 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
				v106 = fla(cx.fp as u64 + 46336, 480);
				v108 = splat(if ((v39 == v39)) { u32::MAX } else { 0 });
				v109 = bic_r(v47, v108);
				v110 = orr_r(v58, v109);
				v111 = any(&v110);
				if v111 {
					id224198eafefe7b2(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11, splat64(v39 as u64));
					v114 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				} else {
					ic1a03c0c5938e735(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55, v39);
					v118 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				}
			}
			v122 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v124 = mul_r(v105, add_r(v122, splat(1u32 as u32)));
			v126 = cgt_r(v94, v124);
			v127 = bic_r(v47, v126);
			v128 = bsl_r(v127, v124, v94);
			v129 = fla(cx.fp as u64 + 7608, 216);
			v130 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
			v131 = ia26e856bc409ef3f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v130);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v133 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v47);
			v136 = mul_r(v131, v135);
			v138 = cgt_r(v128, v136);
			v139 = bic_r(v47, v138);
			v141 = bsl_r(v47, bsl_r(v139, v136, v128), splat(0u32 as u32));
			v62 = v141;
			break 'b8;
		} else {
			v62 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v62;
}

/// `wave_head_size_items_inner`, called.
pub(super) unsafe fn i3154f8ed332791e1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn i317fafadf25c1335(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v49: R<4>;
	let mut v56: bool;
	let mut v51: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v58: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v81: R<2>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a1)[first(&v2)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b7: {
				v26 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v30 = lda_u32(add64(a1, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v31 = add_r(v26, splat(8u32 as u32));
				v35 = lda_u8(add64(a1, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v37 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v35);
				v39 = cgt_r(v30, splat(1u32 as u32));
				v40 = and_r(v2, v39);
				v41 = any(&v40);
				if v41 {
					(v53, v54, v55) = (v40, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l6: loop {
						'b12: {
							v56 = any(&v53);
							if v56 {
								v64 = clt_r(v54, v30);
								v65 = and_r(v53, v64);
								v66 = any(&v65);
								if v66 {
									v72 = lda_u8(add64(a1, cat_w(add_r(v31, v54), R([vdupq_n_u32(0); 2]))), v65);
									v74 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, a0, a3, v72);
									v76 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, 0u64, 0u32, v55, v74);
									v77 = bsl_w(v65, v76, v55);
									if v66 {
										v81 = bsl_r(v65, add_r(v54, splat(1u32 as u32)), v54);
										(v53, v54, v55) = (v65, v81, v77);
										continue 'l6;
									} else {
										v58 = v77;
										break 'b12;
									}
								} else {
									v58 = v55;
									break 'b12;
								}
							} else {
								v58 = v55;
								break 'b12;
							}
						}
						v59 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, 0u64, 0u32, v58, 24301u64);
						v61 = bsl_w(v40, v59, v37);
						v49 = v61;
						break 'b7;
					}
				} else {
					v49 = v37;
					break 'b7;
				}
			}
			v51 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v49);
			v45 = v51;
			break 'b5;
		} else {
			v43 = i85a682a6635f25d9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, v18, a2, a3);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `po_bound`, called.
pub(super) unsafe fn i31828457fd17b6ad(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: i64;
	let mut v46: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v58: bool;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v107: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v98: R<2>;
	let mut v133: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v145: bool;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v175: R<2>;
	let mut v153: R<4>;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v171: R<2>;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (l64(a0)[first(&v4)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v31 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v33 = cne_r(v31, splat(0u32 as u32));
				v34 = and_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v41 = add64(a1, splat64(24u64 as u64));
					v42 = lda_u64(v41, v34);
					v43 = add64(a1, splat64(32u64 as u64));
					v44 = lda_u64(v43, v34);
					v45 = ((-1i64 as i32) as i64);
					v46 = i1bf3085c58c07c45(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, v42, v44, splat64(v45 as u64), splat64(v45 as u64));
					(v54, v55, v56, v57) = (v34, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v58 = any(&v54);
						if v58 {
							v61 = clt_r(v55, v46);
							v62 = and_r(v54, v61);
							v63 = any(&v62);
							if v63 {
								'b19: {
									v66 = lda_u64(v41, v62);
									v67 = lda_u64(v43, v62);
									v68 = i3d35a8253c7c4e50(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, v66, v67, splat64(v45 as u64), splat64(v45 as u64), v55);
									v69 = cne_r(v68, splat(4294967295u32 as u32));
									v70 = v69;
									v71 = and_r(v62, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u64(v41, v71);
										v76 = cat_w(v68, R([vdupq_n_u32(0); 2]));
										v77 = fla(cx.fp as u64 + 10240, 8);
										v78 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v71, a0, v75, v76, v77);
										v80 = bsl_r(v71, ceq_r(v78, splat(1u32 as u32)), v69);
										v83 = v80;
										break 'b19;
									} else {
										v83 = v69;
										break 'b19;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = fla(cx.fp as u64 + 10240, 8);
								v87 = ld64n((cx.fp as u64 + 10240) as u64);
								v90 = and_r(v83, eq64(v87, a2));
								v91 = and_r(v62, v90);
								v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v56);
								v93 = orr_r(v57, v91);
								v94 = bic_r(v62, v93);
								v95 = any(&v94);
								if v95 {
									v98 = bsl_r(v94, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v94, v98, v92, v93);
									continue 'l6;
								} else {
									(v49, v50) = (v93, v92);
									break 'b7;
								}
							} else {
								(v49, v50) = (v57, v56);
								break 'b7;
							}
						} else {
							(v49, v50) = (v57, v56);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v51 = bic_r(v4, v49);
			v52 = any(&v51);
			if v52 {
				(v103, v104, v105, v106) = (v51, splat(0u32 as u32), v49, v50);
				'l14: loop {
					'b22: {
						v107 = any(&v103);
						if v107 {
							v115 = lda_u32(add64(a1, splat64(52u64 as u64)), v103);
							v117 = clt_r(v104, v115);
							v118 = and_r(v103, v117);
							v119 = any(&v118);
							if v119 {
								'b28: {
									v126 = eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v104, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
									v127 = and_r(v118, v126);
									v128 = bic_r(v118, v127);
									v129 = bic_r(v128, v105);
									v130 = any(&v129);
									if v130 {
										v133 = i08220912895d0ddb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v129, a0, a1, v104);
										(v141, v142, v143, v144) = (v129, splat(0u32 as u32), v106, v105);
										'l27: loop {
											v145 = any(&v141);
											if v145 {
												v148 = clt_r(v142, v133);
												v149 = and_r(v141, v148);
												v150 = any(&v149);
												if v150 {
													v153 = fla(cx.fp as u64 + 10240, 8);
													v154 = (words2(v142)[first(&v149)] as u32);
													v155 = i1ed3d6c7ead5a5ac(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v149, a0, a1, v104, v154, v153);
													v156 = ceq_r(v155, splat(1u32 as u32));
													v157 = v156;
													v158 = and_r(v149, v157);
													v159 = ld64n((cx.fp as u64 + 10240) as u64);
													v162 = and_r(v156, eq64(v159, a2));
													v163 = and_r(v149, v162);
													v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v143);
													v165 = orr_r(v144, v163);
													v166 = bic_r(v149, v165);
													v167 = any(&v166);
													if v167 {
														v171 = bsl_r(v166, add_r(v142, splat(1u32 as u32)), v142);
														(v141, v142, v143, v144) = (v166, v171, v164, v165);
														continue 'l27;
													} else {
														(v136, v137) = (v165, v164);
														break 'b28;
													}
												} else {
													(v136, v137) = (v144, v143);
													break 'b28;
												}
											} else {
												(v136, v137) = (v144, v143);
												break 'b28;
											}
										}
									} else {
										(v136, v137) = (v105, v106);
										break 'b28;
									}
								}
								v138 = bic_r(v118, v136);
								v139 = any(&v138);
								if v139 {
									v175 = bsl_r(v138, add_r(v104, splat(1u32 as u32)), v104);
									(v103, v104, v105, v106) = (v138, v175, v136, v137);
									continue 'l14;
								} else {
									(v109, v110) = (v136, v137);
									break 'b22;
								}
							} else {
								(v109, v110) = (v105, v106);
								break 'b22;
							}
						} else {
							(v109, v110) = (v105, v106);
							break 'b22;
						}
					}
					v111 = bic_r(v51, v109);
					v112 = bsl_r(v111, splat(if false { u32::MAX } else { 0 }), v110);
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v50;
				break 'b5;
			}
		} else {
			v37 = ib3fc8fdedd80f32b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `probe_of2`, called.
pub(super) unsafe fn i319c141416f04b43(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v1 = k;
	v9 = fla(cx.fp as u64 + 6912, 368);
	v10 = fla(cx.fp as u64 + 18688, 368);
	i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, splat(a1 as u32));
	v12 = fla(cx.fp as u64 + 60416, 368);
	cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v1, 368);
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v1, 368);
	v15 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7192, 368);
	v18 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7176, 368);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 7184, 368);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
	return ;
}

/// `enc_of`, called.
pub(super) unsafe fn i31a07c89d030b6c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	'b3: {
		v1 = k;
		v10 = fla(cx.fp as u64 + 12544, 360);
		v11 = fla(cx.fp as u64 + 24064, 248);
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			ia868294bbf9e0502(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
			v24 = fla(cx.fp as u64 + 61440, 248);
			cpy(at((cx.fp as u64 + 24064), iota(0), 248), at((cx.fp as u64 + 61440), iota(0), 248), &v1, 248);
			break 'b3;
		} else {
			i81b40c7811845cb2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, v12, v16);
			v28 = fla(cx.fp as u64 + 61440, 248);
			cpy(at((cx.fp as u64 + 24064), iota(0), 248), at((cx.fp as u64 + 61440), iota(0), 248), &v1, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 12544), iota(0), 360), at((cx.fp as u64 + 24064), iota(0), 248), &v1, 248);
	cpy(at((cx.fp as u64 + 12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v34 = fla(cx.fp as u64 + 12896, 360);
	v35 = lda_u64(a1, v1);
	v37 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v39 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v41 = lda_u32(add64(v35, splat64(36u64 as u64)), v1);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v1, v43);
	{ let i = words2(iota(0)); stj_u32(v1, bsl_r(v44, v37, v39), |j| (((cx.fp as u64 + 12896)).wrapping_add(i[j] as u64 * 360)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 32256, 360);
	cpy(at((cx.fp as u64 + 32256), iota(0), 360), at((cx.fp as u64 + 12544), iota(0), 360), &v1, 360);
	return ;
}

/// `own_get`, called.
pub(super) unsafe fn i31c2c0ba3a7f0754(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i07bdc0df80342e1c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, splat(v26 as u32), splat(a2 as u32));
			v33 = v27;
			break 'b3;
		} else {
			v30 = i08408ede27728d16(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, splat(v19.wrapping_add(40u32) as u32), splat(a1 as u32), splat(a2 as u32));
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `phase_ixmarks`, called.
pub(super) unsafe fn i3208fb8c78b0c2f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v22 = (((a1 as u64)) as *const u64).read_unaligned();
	v24 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v25 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v25 as u64) as *mut u8, 480); }
	v27 = (cx.fp as u64 + 3804);
	v28 = (((v27 as u64)) as *const u32).read_unaligned();
	v29 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(splat(v28 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v30 = (((v27 as u64)) as *const u32).read_unaligned();
	v31 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(splat(v30 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v32 = (((v25 as u64)) as *const u32).read_unaligned();
	v34 = cge_r(v29, splat(v32 as u32));
	v35 = and_r(v3, v34);
	v36 = bic_r(v3, v35);
	v37 = any(&v36);
	if v37 {
		v39 = iefa9d542df137fc0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v36, a0, v25, v29);
		v40 = fla(cx.fp as u64 + 22784, 480);
		cpy(at((cx.fp as u64 + 22784), iota(0), 480), [(v25 as u64); 8], &v36, 480);
		v42 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v36, splat64(a0 as u64), v40, v29);
		v43 = add_r(v42, splat(4u32 as u32));
		v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v36, v43), 1);
		v48 = cne_r(v46, splat(0u32 as u32));
		v49 = and_r(v36, v48);
		v50 = orr_r(v35, v49);
		v51 = bic_r(v36, v50);
		v52 = any(&v51);
		if v52 {
			v56 = add_r(a3, mul_r(splat(4u32 as u32), a4));
			v59 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v51, v56), 1);
			v61 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), v59));
			v64 = ld_u64((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v51, v61), 1);
			v65 = add_r(v39, splat(32u32 as u32));
			v66 = (!3u32);
			v68 = cat_w(and_r(v65, splat(v66 as u32)), R([vdupq_n_u32(0); 2]));
			v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v51, v65), 1);
			v75 = lo::<2, 4>(add64(v68, mul64(sx64(v71), splat64((4i64 as i64) as u64))));
			v76 = lo::<2, 4>(v64);
			v77 = (cx.fp as u64 + 3812);
			v78 = (((v77 as u64)) as *const u32).read_unaligned();
			v82 = add_r(v75, mul_r(splat(4u32 as u32), and_r(v76, splat(v78.wrapping_sub(1u32) as u32))));
			v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v51, v82), 1);
			v87 = lo::<2, 4>(shr64(v64, (32u64 as u32) % 64));
			v88 = (!1u32);
			v89 = and_r(v87, splat(v88 as u32));
			(v92, v93, v94) = (v51, v31, v9);
			'l5: loop {
				v95 = any(&v92);
				if v95 {
					v97 = cgt_r(v93, v85);
					v101 = and_r(v97, cgt_r(add_r(v93, splat(8u32 as u32)), v31));
					v102 = and_r(v92, v101);
					v103 = any(&v102);
					if v103 {
						'b14: {
							v106 = (((v27 as u64)) as *const u32).read_unaligned();
							v111 = add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v29, splat(v106 as u32)), v93), splat(1u32 as u32))));
							v114 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v102, v111), 1);
							v116 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), v114));
							v119 = ld_u64((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v102, v116), 1);
							v124 = cne_r(and_r((lo::<2, 4>(shr64(v119, (32u64 as u32) % 64))), splat(v88 as u32)), v89);
							v125 = and_r(v102, v124);
							v126 = bic_r(v102, v94);
							v127 = bic_r(v126, v125);
							v128 = bic_r(v127, v50);
							v129 = any(&v128);
							if v129 {
								'b15: {
									v132 = v25.wrapping_add(232u64);
									v133 = (((v27 as u64)) as *const u32).read_unaligned();
									v134 = bsl_r(v128, { let w0 = words2(v114); let w1 = words2(splat(v133 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v135 = (((v27 as u64)) as *const u32).read_unaligned();
									v136 = bsl_r(v128, { let w0 = words2(v59); let w1 = words2(splat(v135 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v137 = v25.wrapping_add(56u64);
									v138 = cat_w(v29, R([vdupq_n_u32(0); 2]));
									v140 = add64(splat64(v137 as u64), mul64(v138, splat64(32u64 as u64)));
									v141 = v25.wrapping_add(16u64);
									v144 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v128, v29), 4);
									v145 = i7610f2bad6448f15(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v128, splat64(v132 as u64), v134, v136, v140, v144);
									v146 = v145;
									v147 = and_r(v128, v146);
									v148 = any(&v147);
									if v148 {
										v156 = add_r(v39, splat(48u32 as u32));
										v158 = cat_w(and_r(v156, splat(v66 as u32)), R([vdupq_n_u32(0); 2]));
										v161 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v147, v156), 1);
										v165 = lo::<2, 4>(add64(v158, mul64(sx64(v161), splat64((4i64 as i64) as u64))));
										v167 = add_r(v165, mul_r(splat(4u32 as u32), v31));
										v169 = add64(splat64(a0 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
										v170 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v147, v167), 1);
										{ let i = words2(v167); stj_u32(v147, orr_r(v170, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v175 = orr_r(v94, v128);
								v151 = v175;
								break 'b14;
							} else {
								v151 = v94;
								break 'b14;
							}
						}
						v152 = bic_r(v102, v151);
						v153 = bic_r(v152, v50);
						v154 = any(&v153);
						if v154 {
							v178 = bsl_r(v153, sub_r(v93, splat(1u32 as u32)), v93);
							(v92, v93, v94) = (v153, v178, v151);
							continue 'l5;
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

/// `k0_shape`, called.
pub(super) unsafe fn i323166e1acee484e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v44: R<2>;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: u64;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v131: R<2>;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v202: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v272: u64;
	let mut v273: i64;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: i64;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: u64;
	let mut v283: i64;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: i64;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v309: u64;
	let mut v310: u64;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v317: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v319: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v334: R<2>;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v266: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<2>;
	let mut v360: i64;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v36 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
	(v38, v39, v40, v41) = (v3, splat(v36 as u32), v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = a0.wrapping_add(224u64);
						v57 = (((v56 as u64)) as *const u64).read_unaligned();
						v58 = a0.wrapping_add(232u64);
						v59 = (((v58 as u64)) as *const u32).read_unaligned();
						v62 = 420u32.wrapping_add(4u32.wrapping_mul(v59.wrapping_add(1u32)));
						v63 = (((v56 as u64)) as *const u64).read_unaligned();
						v64 = (((v58 as u64)) as *const u32).read_unaligned();
						v69 = (((v63.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = v62.wrapping_add(36u32.wrapping_mul(v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v76 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32))));
						v79 = ld_u32((0u64.wrapping_add((v57 as u64))) as *const u8, ix_on(v52, v76), 1);
						v81 = (((a0.wrapping_add(240u64) as u64)) as *const u32).read_unaligned();
						v83 = cne_r(v79, splat(v81 as u32));
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = (((v56 as u64)) as *const u64).read_unaligned();
							v91 = (((v58 as u64)) as *const u32).read_unaligned();
							v94 = 420u32.wrapping_add(4u32.wrapping_mul(v91.wrapping_add(1u32)));
							v95 = (((v56 as u64)) as *const u64).read_unaligned();
							v96 = (((v58 as u64)) as *const u32).read_unaligned();
							v101 = (((v95.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v96)) as u64))) as u64)) as *const u32).read_unaligned();
							v103 = v94.wrapping_add(36u32.wrapping_mul(v101));
							v106 = add_r(splat(v103 as u32), mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32))));
							v109 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v86, v106), 1);
							v110 = i5f3bf2994444df08(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, splat64(a0 as u64), v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v113, splat64(a0 as u64), v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						v131 = bsl_r(v119, v72, v39);
						(v38, v39, v40, v41) = (v119, v131, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v134 = i0de1ce6fe88c6b6f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v47, a0, v44, 26u32);
				v135 = bsl_r(v47, v134, splat(4294967295u32 as u32));
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v140 = ceq_r(v138, splat(4294967295u32 as u32));
			v141 = and_r(v3, v140);
			v142 = any(&v141);
			if v142 {
				(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v141)] as u32));
				(v147, v148) = (v141, 14u32);
				break 'b19;
			} else {
				(v147, v148) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v149 = bic_r(v3, v147);
			v150 = any(&v149);
			if v150 {
				v152 = fla(cx.fp as u64 + 1536, 8);
				v153 = i9da2a3fe2516af49(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v149, splat64(a0 as u64), v138, v152, splat64(a3 as u64));
				v155 = cne_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v149, v155);
				v157 = bsl_r(v156, v153, splat(v148 as u32));
				v158 = orr_r(v147, v156);
				v159 = bic_r(v149, v158);
				v160 = any(&v159);
				if v160 {
					v165 = a0.wrapping_add(8u64);
					v166 = (((v165 as u64)) as *const u64).read_unaligned();
					v167 = a0.wrapping_add(32u64);
					v168 = (((v165 as u64)) as *const u64).read_unaligned();
					v169 = i9fc1f3d18ce05876(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v159, v166, v167, v168, a2);
					(v172, v173, v174, v175, v176, v177, v178) = (v159, v169, v158, v157, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v179 = any(&v172);
							if v179 {
								v190 = cne_r(v173, splat(4294967295u32 as u32));
								v191 = and_r(v172, v190);
								v192 = any(&v191);
								if v192 {
									'b35: {
										v195 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v191, splat64(a0 as u64), v173);
										v196 = ceq_r(v195, R([vdupq_n_u32(0); 2]));
										v197 = v196;
										v198 = bic_r(v191, v197);
										v199 = any(&v198);
										if v199 {
											v202 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v198, splat64(a0 as u64), v173);
											v207 = bsl_r(v198, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v202, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v196);
											v210 = v207;
											break 'b35;
										} else {
											v210 = v196;
											break 'b35;
										}
									}
									'b43: {
										v211 = v210;
										v212 = and_r(v191, v211);
										v213 = bic_r(v191, v212);
										v214 = bic_r(v213, v174);
										v215 = any(&v214);
										if v215 {
											'b46: {
												v217 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v214, splat64(a0 as u64), v173);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(41u32 as u32));
												v221 = and_r(v214, v220);
												v222 = any(&v221);
												if v222 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v221)] as u32));
													v234 = bsl_r(v221, splat(15u32 as u32), v175);
													v235 = orr_r(v174, v221);
													(v238, v239) = (v235, v234);
													break 'b46;
												} else {
													(v238, v239) = (v174, v175);
													break 'b46;
												}
											}
											v240 = bic_r(v214, v212);
											v241 = bic_r(v240, v238);
											v242 = any(&v241);
											if v242 {
												'b59: {
													v245 = ceq_r(v176, splat(0u32 as u32));
													v246 = and_r(v241, v245);
													v247 = any(&v246);
													if v247 {
														v250 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v246, splat64(a0 as u64), v173);
														v251 = bsl_w(v246, v250, v177);
														v254 = v251;
														break 'b59;
													} else {
														v254 = v177;
														break 'b59;
													}
												}
												'b65: {
													v256 = ceq_r(v176, splat(1u32 as u32));
													v257 = and_r(v241, v256);
													v258 = any(&v257);
													if v258 {
														v260 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v257, splat64(a0 as u64), v173);
														v261 = bsl_w(v257, v260, v178);
														v264 = v261;
														break 'b65;
													} else {
														v264 = v178;
														break 'b65;
													}
												}
												v266 = bsl_r(v241, add_r(v176, splat(1u32 as u32)), v176);
												(v225, v226, v227, v228, v229) = (v238, v239, v266, v254, v264);
												break 'b43;
											} else {
												(v225, v226, v227, v228, v229) = (v238, v239, v176, v177, v178);
												break 'b43;
											}
										} else {
											(v225, v226, v227, v228, v229) = (v174, v175, v176, v177, v178);
											break 'b43;
										}
									}
									v230 = bic_r(v191, v225);
									v231 = any(&v230);
									if v231 {
										v268 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v230, splat64(a0 as u64), a2, v173);
										v269 = bsl_r(v230, v268, v173);
										(v172, v173, v174, v175, v176, v177, v178) = (v230, v269, v225, v226, v227, v228, v229);
										continue 'l25;
									} else {
										(v181, v182, v183, v184, v185) = (v225, v229, v227, v226, v228);
										break 'b30;
									}
								} else {
									(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
									break 'b30;
								}
							} else {
								(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
								break 'b30;
							}
						}
						v186 = bic_r(v159, v181);
						v187 = any(&v186);
						if v187 {
							'b40: {
								v272 = a0.wrapping_add(208u64);
								v273 = (((v272 as u64)) as *const i64).read_unaligned();
								v274 = eq64(v182, splat64(v273 as u64));
								v275 = v274;
								v276 = and_r(v186, v275);
								v277 = (((base_on(&v276, (v272 as u64)) as u64)) as *const i64).read_unaligned();
								v279 = and_r(v274, splat(if ((v277 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v281 = and_r(v279, ceq_r(v183, splat(3u32 as u32)));
								v282 = a0.wrapping_add(216u64);
								v283 = (((v282 as u64)) as *const i64).read_unaligned();
								v284 = eq64(v182, splat64(v283 as u64));
								v285 = v284;
								v286 = and_r(v186, v285);
								v287 = (((base_on(&v286, (v282 as u64)) as u64)) as *const i64).read_unaligned();
								v289 = and_r(v284, splat(if ((v287 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v290 = clt_r(v183, splat(3u32 as u32));
								v294 = orr_r(v290, ceq_r(orr_r(v281, v289), R([vdupq_n_u32(0); 2])));
								v295 = and_r(v186, v294);
								v296 = any(&v295);
								if v296 {
									(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v295)] as u32));
									v300 = bsl_r(v295, splat(15u32 as u32), v184);
									v301 = orr_r(v181, v295);
									(v304, v305) = (v301, v300);
									break 'b40;
								} else {
									(v304, v305) = (v181, v184);
									break 'b40;
								}
							}
							v306 = bic_r(v186, v304);
							v307 = any(&v306);
							if v307 {
								v309 = (((v165 as u64)) as *const u64).read_unaligned();
								v310 = (((v165 as u64)) as *const u64).read_unaligned();
								v311 = i9fc1f3d18ce05876(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v306, v309, v167, v310, a2);
								(v314, v315, v316) = (v306, v311, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v317 = any(&v314);
										if v317 {
											v322 = cne_r(v315, splat(4294967295u32 as u32));
											v323 = and_r(v314, v322);
											v324 = any(&v323);
											if v324 {
												'b64: {
													v327 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v323, splat64(a0 as u64), v315);
													v328 = ceq_r(v327, R([vdupq_n_u32(0); 2]));
													v329 = v328;
													v330 = bic_r(v323, v329);
													v331 = any(&v330);
													if v331 {
														v334 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v330, splat64(a0 as u64), v315);
														v339 = bsl_r(v330, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v334, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v328);
														v342 = v339;
														break 'b64;
													} else {
														v342 = v328;
														break 'b64;
													}
												}
												'b70: {
													v343 = v342;
													v344 = and_r(v323, v343);
													v345 = bic_r(v323, v344);
													v346 = bic_r(v345, v304);
													v347 = any(&v346);
													if v347 {
														'b71: {
															v350 = cge_r(v316, splat(2u32 as u32));
															v351 = and_r(v346, v350);
															v352 = any(&v351);
															if v352 {
																v360 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
																v361 = ld64n((cx.fp as u64 + 1536) as u64);
																v362 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, splat64(a0 as u64), v315);
																i1eceaa740057572c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, splat64(a1 as u64), 8u32, splat64(v360 as u64), v361, v185, v182, v362, cat_w(a2, R([vdupq_n_u32(0); 2])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v368 = bsl_r(v346, add_r(v316, splat(1u32 as u32)), v316);
														v355 = v368;
														break 'b70;
													} else {
														v355 = v316;
														break 'b70;
													}
												}
												v356 = bic_r(v323, v304);
												v357 = any(&v356);
												if v357 {
													v370 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v356, splat64(a0 as u64), a2, v315);
													v371 = bsl_r(v356, v370, v315);
													(v314, v315, v316) = (v356, v371, v355);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v319 = bsl_r(v306, splat(4294967295u32 as u32), v305);
									v163 = v319;
									break 'b24;
								}
							} else {
								v163 = v305;
								break 'b24;
							}
						} else {
							v163 = v184;
							break 'b24;
						}
					}
				} else {
					v163 = v157;
					break 'b24;
				}
			} else {
				v163 = splat(v148 as u32);
				break 'b24;
			}
		}
		return v163;
	}
}

/// `wv_xv`, called.
pub(super) unsafe fn i3249fc4a37e26c04(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v23 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v25 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v28 = lda_u32(add64(v25, cat_w(v23, R([vdupq_n_u32(0); 2]))), v0);
				v30 = ceq_r(v28, splat(1u32 as u32));
				v31 = and_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v31);
					v41 = lda_u32(add64(a0, splat64(264u64 as u64)), v31);
					v43 = lda_u32(add64(a0, splat64(268u64 as u64)), v31);
					v45 = lda_u32(add64(a0, splat64(272u64 as u64)), v31);
					v46 = iee9889fa9efd21db(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, a2);
					v47 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, v39, v41, v43, v45, v46);
					(v50, v51) = (v31, v47);
					break 'b6;
				} else {
					(v50, v51) = (v4, splat64(v13 as u64));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				v55 = ib5d4c1073601cc1b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, v23);
				v56 = bsl_w(v52, v55, v51);
				v36 = v56;
				break 'b5;
			} else {
				v36 = v51;
				break 'b5;
			}
		} else {
			v34 = i67a15bad54749677(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn i326f99e868c8202c(cx: Cx) {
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
	i7111bc3ca17ba82e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranks_items`'s chunk of every lane.
pub(super) unsafe fn i327872ad6eb85299(cx: Cx) {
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
	ie59405a93d41a429(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_row`, called.
pub(super) unsafe fn i328daf5f7f8689cb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v24: u32;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v10.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(v14.wrapping_add(a1).wrapping_mul(v16).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
	return v24.checked_rem(v16).unwrap_or(0);
}

/// `k0_walk`, called.
pub(super) unsafe fn i32d2dc8a55077c1c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v123: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v312: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v337: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v395: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: i64;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: u32;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v451: R<4>;
	let mut v452: R<4>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v469: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v46 = (l64(a0)[first(&v1)] as u64);
		v48 = eq64(a0, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = (l64(a1)[first(&v1)] as u64);
		v52 = eq64(a1, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a3)[first(&v1)] as u64);
		v57 = eq64(a3, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = i5f3bf2994444df08(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
				v63 = v62;
				v64 = and_r(v1, v63);
				v65 = any(&v64);
				if v65 {
					v71 = idbf5f7d9631244b6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v64, a0, a1, a2, a3);
					(v74, v75) = (v64, v71);
					break 'b6;
				} else {
					(v74, v75) = (v6, splat(v7 as u32));
					break 'b6;
				}
			}
			v76 = bic_r(v1, v74);
			v77 = any(&v76);
			if v77 {
				'b11: {
					v79 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, a0, a2);
					v82 = cne_r(and_r(v79, splat(65535u32 as u32)), splat(21u32 as u32));
					v83 = and_r(v76, v82);
					v84 = any(&v83);
					if v84 {
						sta_u32(a3, v83, a2);
						v88 = bsl_r(v83, splat(4u32 as u32), v75);
						v89 = orr_r(v74, v83);
						(v92, v93) = (v89, v88);
						break 'b11;
					} else {
						(v92, v93) = (v74, v75);
						break 'b11;
					}
				}
				v94 = bic_r(v76, v92);
				v95 = any(&v94);
				if v95 {
					v97 = add64(a0, splat64(8u64 as u64));
					v98 = lda_u64(v97, v94);
					v99 = add64(a0, splat64(32u64 as u64));
					v100 = lda_u64(v97, v94);
					v101 = i93ca359610bdce31(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v94, v98, v99, v100, a2);
					(v104, v105, v106, v107) = (v94, v101, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l14: loop {
						'b19: {
							v108 = any(&v104);
							if v108 {
								v118 = cne_r(v105, splat(4294967295u32 as u32));
								v119 = and_r(v104, v118);
								v120 = any(&v119);
								if v120 {
									v123 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v119, a0, v105);
									v128 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v123, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
									v129 = and_r(v119, v128);
									v131 = ceq_r(v106, splat(0u32 as u32));
									v132 = bic_r(v129, v131);
									v134 = bsl_r(v129, bsl_r(v132, v107, v105), v107);
									v136 = bsl_r(v129, add_r(v106, splat(1u32 as u32)), v106);
									v137 = bic_r(v119, v92);
									v138 = any(&v137);
									if v138 {
										v141 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v137, a0, a2, v105);
										v142 = bsl_r(v137, v141, v105);
										(v104, v105, v106, v107) = (v137, v142, v136, v134);
										continue 'l14;
									} else {
										(v110, v111) = (v136, v134);
										break 'b19;
									}
								} else {
									(v110, v111) = (v106, v107);
									break 'b19;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b19;
							}
						}
						'b24: {
							v113 = cne_r(v110, splat(1u32 as u32));
							v114 = and_r(v94, v113);
							v115 = any(&v114);
							if v115 {
								sta_u32(a3, v114, a2);
								v146 = bsl_r(v114, splat(5u32 as u32), v93);
								v147 = orr_r(v92, v114);
								(v150, v151) = (v147, v146);
								break 'b24;
							} else {
								(v150, v151) = (v92, v93);
								break 'b24;
							}
						}
						v152 = bic_r(v94, v150);
						v153 = any(&v152);
						if v153 {
							'b29: {
								v155 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v152, a0, v111, 29u32);
								v157 = cne_r(v155, splat(4294967295u32 as u32));
								v158 = and_r(v152, v157);
								v159 = any(&v158);
								if v159 {
									sta_u32(a3, v158, v111);
									v163 = bsl_r(v158, splat(6u32 as u32), v151);
									v164 = orr_r(v150, v158);
									(v167, v168) = (v164, v163);
									break 'b29;
								} else {
									(v167, v168) = (v150, v151);
									break 'b29;
								}
							}
							v169 = bic_r(v152, v167);
							v170 = any(&v169);
							if v170 {
								'b34: {
									v172 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v169, a0, a2, 28u32);
									v174 = cne_r(v172, splat(4294967295u32 as u32));
									v175 = and_r(v169, v174);
									v176 = any(&v175);
									if v176 {
										sta_u32(a3, v175, a2);
										v180 = bsl_r(v175, splat(7u32 as u32), v168);
										v181 = orr_r(v167, v175);
										(v184, v185) = (v181, v180);
										break 'b34;
									} else {
										(v184, v185) = (v167, v168);
										break 'b34;
									}
								}
								v186 = bic_r(v169, v184);
								v187 = any(&v186);
								if v187 {
									v189 = fla(cx.fp as u64 + 1792, 8);
									v190 = i9da2a3fe2516af49(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v186, a0, v111, v189, a3);
									v192 = cne_r(v190, splat(4294967295u32 as u32));
									v193 = and_r(v186, v192);
									v194 = bsl_r(v193, v190, v185);
									v195 = orr_r(v184, v193);
									v196 = bic_r(v186, v195);
									v197 = any(&v196);
									if v197 {
										'b41: {
											v200 = add64(a0, splat64(168u64 as u64));
											v201 = lda_u64(v200, v196);
											v202 = cat_w(a2, R([vdupq_n_u32(0); 2]));
											v203 = ld64n((cx.fp as u64 + 1792) as u64);
											i1eceaa740057572c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v196, a1, 0u32, v201, v202, v203, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
											v205 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v196, a0, v111, 30u32);
											v207 = cne_r(v205, splat(4294967295u32 as u32));
											v208 = and_r(v196, v207);
											v209 = any(&v208);
											if v209 {
												v212 = if3fd51807ed80602(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v208, a0, a1, a2, splat((-1i64 as i32) as u32), v205, a3);
												v214 = cne_r(v212, splat(4294967295u32 as u32));
												v215 = and_r(v208, v214);
												v216 = bsl_r(v215, v212, v194);
												v217 = orr_r(v195, v215);
												(v220, v221) = (v217, v216);
												break 'b41;
											} else {
												(v220, v221) = (v195, v194);
												break 'b41;
											}
										}
										v222 = bic_r(v196, v220);
										v223 = any(&v222);
										if v223 {
											v225 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v222, a0, a2, 27u32);
											v227 = ceq_r(v225, splat(4294967295u32 as u32));
											v228 = and_r(v222, v227);
											v229 = bsl_r(v228, splat(4294967295u32 as u32), v221);
											v230 = orr_r(v220, v228);
											v231 = bic_r(v222, v230);
											v232 = any(&v231);
											if v232 {
												'b48: {
													v235 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v231, a0, v225);
													v238 = cne_r(and_r(v235, splat(65535u32 as u32)), splat(23u32 as u32));
													v239 = and_r(v231, v238);
													v240 = any(&v239);
													if v240 {
														sta_u32(a3, v239, v225);
														v244 = bsl_r(v239, splat(8u32 as u32), v229);
														v245 = orr_r(v230, v239);
														(v248, v249) = (v245, v244);
														break 'b48;
													} else {
														(v248, v249) = (v230, v229);
														break 'b48;
													}
												}
												v250 = bic_r(v231, v248);
												v251 = any(&v250);
												if v251 {
													v253 = lda_u64(v97, v250);
													v254 = lda_u64(v97, v250);
													v255 = i93ca359610bdce31(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v250, v253, v99, v254, v225);
													(v258, v259, v260, v261, v262) = (v250, v255, v248, splat((0i64 as i32) as u32), v249);
													'l51: loop {
														'b56: {
															v263 = any(&v258);
															if v263 {
																v271 = cne_r(v259, splat(4294967295u32 as u32));
																v272 = and_r(v258, v271);
																v273 = any(&v272);
																if v273 {
																	'b61: {
																		v276 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v272, a0, v259);
																		v278 = ceq_r(v276, R([vdupq_n_u32(0); 2]));
																		v279 = and_r(v272, v278);
																		v280 = bic_r(v272, v279);
																		v281 = bic_r(v280, v260);
																		v282 = any(&v281);
																		if v282 {
																			'b62: {
																				v285 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v281, a0, v259);
																				v286 = and_r(v285, splat(65535u32 as u32));
																				v288 = ceq_r(v286, splat(25u32 as u32));
																				v289 = and_r(v281, v288);
																				v290 = bic_r(v281, v288);
																				v291 = any(&v289);
																				if v291 {
																					v301 = lda_u64(add64(a0, splat64(176u64 as u64)), v289);
																					v302 = i9e54dd56644dd4b9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v289, a0, a1, a2, v261, v301, v259, a3);
																					v304 = cne_r(v302, splat(4294967295u32 as u32));
																					v305 = and_r(v289, v304);
																					v306 = bsl_r(v305, v302, v262);
																					v307 = orr_r(v260, v305);
																					(v310, v311) = (v306, v307);
																					break 'b62;
																				} else {
																					(v310, v311) = (v262, v260);
																					break 'b62;
																				}
																			}
																			'b69: {
																				v312 = any(&v290);
																				if v312 {
																					'b72: {
																						v315 = ceq_r(v286, splat(26u32 as u32));
																						v316 = and_r(v290, v315);
																						v317 = bic_r(v290, v315);
																						v318 = any(&v316);
																						if v318 {
																							'b73: {
																								v328 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v316, a0, v259, 33u32);
																								v330 = ceq_r(v328, splat(4294967295u32 as u32));
																								v331 = and_r(v316, v330);
																								v332 = any(&v331);
																								if v332 {
																									sta_u32(a3, v331, v259);
																									v340 = bsl_r(v331, splat(9u32 as u32), v310);
																									v341 = orr_r(v311, v331);
																									(v344, v345) = (v341, v340);
																									break 'b73;
																								} else {
																									(v344, v345) = (v311, v310);
																									break 'b73;
																								}
																							}
																							v346 = bic_r(v316, v279);
																							v347 = bic_r(v346, v344);
																							v348 = any(&v347);
																							if v348 {
																								'b85: {
																									v350 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v347, a0, v328);
																									v353 = cne_r(and_r(v350, splat(65535u32 as u32)), splat(25u32 as u32));
																									v354 = and_r(v347, v353);
																									v355 = any(&v354);
																									if v355 {
																										sta_u32(a3, v354, v328);
																										v359 = bsl_r(v354, splat(10u32 as u32), v345);
																										v360 = orr_r(v344, v354);
																										(v363, v364) = (v360, v359);
																										break 'b85;
																									} else {
																										(v363, v364) = (v344, v345);
																										break 'b85;
																									}
																								}
																								v365 = bic_r(v347, v279);
																								v366 = bic_r(v365, v363);
																								v367 = any(&v366);
																								if v367 {
																									v370 = lda_u64(add64(a0, splat64(184u64 as u64)), v366);
																									v371 = i9e54dd56644dd4b9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v366, a0, a1, a2, v261, v370, v328, a3);
																									v373 = cne_r(v371, splat(4294967295u32 as u32));
																									v374 = and_r(v366, v373);
																									v375 = bsl_r(v374, v371, v364);
																									v376 = orr_r(v363, v374);
																									(v335, v336) = (v375, v376);
																									break 'b72;
																								} else {
																									(v335, v336) = (v364, v363);
																									break 'b72;
																								}
																							} else {
																								(v335, v336) = (v345, v344);
																								break 'b72;
																							}
																						} else {
																							(v335, v336) = (v310, v311);
																							break 'b72;
																						}
																					}
																					v337 = any(&v317);
																					if v337 {
																						'b84: {
																							v380 = ceq_r(v286, splat(27u32 as u32));
																							v381 = and_r(v317, v380);
																							v382 = bic_r(v317, v380);
																							v383 = any(&v381);
																							if v383 {
																								'b86: {
																									v386 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v381, a0, v259, 35u32);
																									v388 = ceq_r(v386, splat(4294967295u32 as u32));
																									v389 = and_r(v381, v388);
																									v390 = any(&v389);
																									if v390 {
																										sta_u32(a3, v389, v259);
																										v398 = bsl_r(v389, splat(11u32 as u32), v335);
																										v399 = orr_r(v336, v389);
																										(v402, v403) = (v399, v398);
																										break 'b86;
																									} else {
																										(v402, v403) = (v336, v335);
																										break 'b86;
																									}
																								}
																								v404 = bic_r(v381, v279);
																								v405 = bic_r(v404, v402);
																								v406 = any(&v405);
																								if v406 {
																									v408 = lda_u64(v200, v405);
																									v409 = sx64(v261);
																									v410 = ((-1i64 as i32) as i64);
																									v412 = lda_u64(add64(a0, splat64(192u64 as u64)), v405);
																									v413 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v405, a0, v386);
																									i1eceaa740057572c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v405, a1, 1u32, v408, v202, v409, splat64(v410 as u64), v412, v413);
																									(v417, v418, v419, v420) = (v405, splat(0u32 as u32), v403, v402);
																									'l93: loop {
																										v421 = any(&v417);
																										if v421 {
																											v424 = clt_r(v418, splat(2u32 as u32));
																											v425 = and_r(v417, v424);
																											v426 = any(&v425);
																											if v426 {
																												'b100: {
																													v430 = ceq_r(v418, splat(0u32 as u32));
																													v431 = bic_r(v425, v430);
																													v433 = (words2(bsl_r(v431, splat(36u32 as u32), splat(34u32 as u32)))[first(&v425)] as u32);
																													v434 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v425, a0, v259, v433);
																													v436 = ceq_r(v434, splat(4294967295u32 as u32));
																													v437 = and_r(v425, v436);
																													v438 = any(&v437);
																													if v438 {
																														sta_u32(a3, v437, v259);
																														v442 = bsl_r(v437, splat(12u32 as u32), v419);
																														v443 = orr_r(v420, v437);
																														(v446, v447) = (v443, v442);
																														break 'b100;
																													} else {
																														(v446, v447) = (v420, v419);
																														break 'b100;
																													}
																												}
																												'b103: {
																													v448 = bic_r(v425, v446);
																													v449 = any(&v448);
																													if v449 {
																														v451 = lda_u64(v200, v448);
																														v452 = cat_w(v418, R([vdupq_n_u32(0); 2]));
																														i1eceaa740057572c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v448, a1, 2u32, v451, v202, v409, splat64(v410 as u64), v452, cat_w(v434, R([vdupq_n_u32(0); 2])));
																														v455 = i6a470913fb897c11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v448, a0, a1, v434, a3);
																														v457 = cne_r(v455, splat(4294967295u32 as u32));
																														v458 = and_r(v448, v457);
																														v459 = bsl_r(v458, v455, v447);
																														v460 = orr_r(v446, v458);
																														(v463, v464) = (v460, v459);
																														break 'b103;
																													} else {
																														(v463, v464) = (v446, v447);
																														break 'b103;
																													}
																												}
																												v465 = bic_r(v425, v463);
																												v466 = any(&v465);
																												if v466 {
																													v469 = bsl_r(v465, add_r(v418, splat(1u32 as u32)), v418);
																													(v417, v418, v419, v420) = (v465, v469, v464, v463);
																													continue 'l93;
																												} else {
																													(v393, v394) = (v464, v463);
																													break 'b84;
																												}
																											} else {
																												(v393, v394) = (v419, v420);
																												break 'b84;
																											}
																										} else {
																											(v393, v394) = (v419, v420);
																											break 'b84;
																										}
																									}
																								} else {
																									(v393, v394) = (v403, v402);
																									break 'b84;
																								}
																							} else {
																								(v393, v394) = (v335, v336);
																								break 'b84;
																							}
																						}
																						v395 = any(&v382);
																						if v395 {
																							sta_u32(a3, v382, v259);
																							v473 = bsl_r(v382, splat(13u32 as u32), v393);
																							v474 = orr_r(v394, v382);
																							(v321, v322) = (v474, v473);
																							break 'b69;
																						} else {
																							(v321, v322) = (v394, v393);
																							break 'b69;
																						}
																					} else {
																						(v321, v322) = (v336, v335);
																						break 'b69;
																					}
																				} else {
																					(v321, v322) = (v311, v310);
																					break 'b69;
																				}
																			}
																			v323 = bic_r(v281, v279);
																			v324 = bic_r(v323, v321);
																			v326 = bsl_r(v324, add_r(v261, splat((1i64 as i32) as u32)), v261);
																			(v294, v295, v296) = (v321, v326, v322);
																			break 'b61;
																		} else {
																			(v294, v295, v296) = (v260, v261, v262);
																			break 'b61;
																		}
																	}
																	v297 = bic_r(v272, v294);
																	v298 = any(&v297);
																	if v298 {
																		v477 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v297, a0, v225, v259);
																		v478 = bsl_r(v297, v477, v259);
																		(v258, v259, v260, v261, v262) = (v297, v478, v294, v295, v296);
																		continue 'l51;
																	} else {
																		(v265, v266) = (v294, v296);
																		break 'b56;
																	}
																} else {
																	(v265, v266) = (v260, v262);
																	break 'b56;
																}
															} else {
																(v265, v266) = (v260, v262);
																break 'b56;
															}
														}
														v267 = bic_r(v250, v265);
														v268 = bsl_r(v267, splat(4294967295u32 as u32), v266);
														v69 = v268;
														break 'b5;
													}
												} else {
													v69 = v249;
													break 'b5;
												}
											} else {
												v69 = v229;
												break 'b5;
											}
										} else {
											v69 = v221;
											break 'b5;
										}
									} else {
										v69 = v194;
										break 'b5;
									}
								} else {
									v69 = v185;
									break 'b5;
								}
							} else {
								v69 = v168;
								break 'b5;
							}
						} else {
							v69 = v151;
							break 'b5;
						}
					}
				} else {
					v69 = v93;
					break 'b5;
				}
			} else {
				v69 = v75;
				break 'b5;
			}
		} else {
			v67 = ibf34f98a3e8dbf95(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v46, v50, a2, v55);
			v69 = v67;
			break 'b5;
		}
	}
	return v69;
}

/// `change_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i3355942a7f91f393(cx: Cx) {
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
	i9a78f81c2cca2341(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_segments_inner`, called.
pub(super) unsafe fn i3371bd1317d785bb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<4>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 55808);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v53);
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
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v47, v61, v64, false);
				v109 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
			v134 = (((v113 as u64)) as *const u32).read_unaligned();
			v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v47, v134);
			i62e520d5bd70d8e0(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_source_count_items`'s chunk of every lane.
pub(super) unsafe fn i338265e223f630b0(cx: Cx) {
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
	i30acd18cc25e8e3d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

