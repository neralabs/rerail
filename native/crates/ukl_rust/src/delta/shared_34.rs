//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_map_scan_items_inner`, called.
pub(super) unsafe fn i6a85dbf1d3e178cc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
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

/// `clif_f16_size`, called.
pub(super) unsafe fn i6a87a2eaf2aefbbe(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ide4dee068a7172dd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<2, 4>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = ic078f36a1837fecf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `perm_span`, called.
pub(super) unsafe fn i6aa93d630b3c1e19(cx: Cx, k: R<2>, a0: u64, a1: i64) {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i92240420455c8599(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, splat64(a1 as u64)), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `xt_of`, called.
pub(super) unsafe fn i6ab35dc7e836d430(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = fla((cx.fp as u64).wrapping_add(8448), 288);
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v0) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v0) & 7] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a5)[first(&v0) & 7] as u64);
		v31 = eq64(a5, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			ifebcd17740a6679d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v0, a0, a1, a2, a3, a4, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v37 = fla((cx.fp as u64).wrapping_add(46592), 288);
			cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(46592), &v0, 288);
			break 'b3;
		} else {
			id21ffa2fb7faed4a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v0, v10, v14, v19, v24, a4, v29, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v41 = fla((cx.fp as u64).wrapping_add(46592), 288);
			cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(46592), &v0, 288);
			break 'b3;
		}
	}
	v44 = fla((cx.fp as u64).wrapping_add(17920), 288);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(8448), &v0, 288);
	return ;
}

/// `ch_next_step`, called.
pub(super) unsafe fn i6aec75a8841a7255(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: bool, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v27: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v20 = (cx.fp as u64).wrapping_add(20736);
			i321f90f0b5fc4a94(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = (cx.fp as u64).wrapping_add(64512);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8960), iota(0), 368), [(v20 as u64); 8], &v1, 368);
			v25 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							v43 = fla((cx.fp as u64).wrapping_add(40192), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v42);
							v45 = fla((cx.fp as u64).wrapping_add(52224), 80);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v47 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(2u32 as u32));
							v48 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v48);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v51 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(3u32 as u32));
							v52 = (!a3);
							if v52 {
								v55 = lt64s(a4, v47);
								v56 = eq64(a4, v47);
								v61 = bsl_r(v38, ceq_r(orr_r(v55, and_r(v56, lt64s(a5, v51))), R([vdupq_n_u32(0); 2])), splat(if v52 { u32::MAX } else { 0 }));
								v64 = v61;
								break 'b11;
							} else {
								v64 = splat(if v52 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v65 = v64;
							v66 = and_r(v38, v65);
							v67 = bic_r(v38, v66);
							v68 = any(&v67);
							if v68 {
								'b17: {
									v70 = ceq_r(v31, splat(4294967295u32 as u32));
									v71 = v70;
									v72 = bic_r(v67, v71);
									v73 = any(&v72);
									if v73 {
										v80 = lt64s(v47, v32);
										v81 = eq64(v47, v32);
										v85 = bsl_r(v72, orr_r(v80, and_r(v81, lt64s(v51, v33))), v70);
										v88 = v85;
										break 'b17;
									} else {
										v88 = v70;
										break 'b17;
									}
								}
								v89 = v88;
								v90 = and_r(v67, v89);
								v91 = bsl_r(v90, v30, v31);
								v92 = bsl_w(v90, v47, v32);
								v93 = bsl_w(v90, v51, v33);
								(v76, v77, v78) = (v91, v92, v93);
								break 'b16;
							} else {
								(v76, v77, v78) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v95 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v96 = bsl_r(v38, v95, v30);
							(v29, v30, v31, v32, v33) = (v38, v96, v76, v77, v78);
							continue 'l4;
						} else {
							v27 = v76;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `wv_xemit`, called.
pub(super) unsafe fn i6b3b2338684d0960(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1) & 7] as u64);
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
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					i4fecbe608e8c3c3b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = i78d866f7e710e917(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `k0_put`, called.
pub(super) unsafe fn i6b3bae0b75796f38(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v114: R<2>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(36u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 36);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v56 = fla((cx.fp as u64).wrapping_add(3360), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3360)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v59 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 36);
				v60 = add64(a0, splat64(72u64 as u64));
				v62 = add64(v60, splat64(v29.wrapping_mul(8u64) as u64));
				v63 = lda_u64(v62, v36);
				v64 = lda_u32(v31, v36);
				i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v63, v64, splat(0u32 as u32), a2);
				v66 = lda_u64(v62, v36);
				v67 = lda_u32(v31, v36);
				i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v66, v67, splat(1u32 as u32), a3);
				v70 = cgt_r(v59, splat(2u32 as u32));
				v71 = and_r(v36, v70);
				v72 = any(&v71);
				if v72 {
					v80 = lda_u64(v62, v71);
					v81 = lda_u32(v31, v71);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, v80, v81, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v86 = cgt_r(v59, splat(3u32 as u32));
				v87 = and_r(v36, v86);
				v88 = any(&v87);
				if v88 {
					v90 = lda_u64(v62, v87);
					v91 = lda_u32(v31, v87);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v90, v91, splat(3u32 as u32), a5);
					v93 = lda_u64(v62, v87);
					v94 = lda_u32(v31, v87);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v93, v94, splat(4u32 as u32), a6);
					v96 = lda_u64(v62, v87);
					v97 = lda_u32(v31, v87);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v96, v97, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v101 = lda_u64(v62, v36);
			v102 = lda_u32(v31, v36);
			v104 = lda_u32(add64(a0, splat64(148u64 as u64)), v36);
			v106 = lda_u64(add64(v101, splat64(600u64 as u64)), v36);
			sta_u32(add64(v101, add64(v106, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 2])))), v36, v104);
			i0acc438af5e97e05(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v101, v102, v104);
			v114 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v114, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v75 = add64(a0, splat64(v30 as u64));
	v76 = lda_u32(v75, v1);
	sta_u32(v75, v1, add_r(v76, splat(1u32 as u32)));
	return ;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i6b50cbce2504a01b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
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
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `own_live`, called.
pub(super) unsafe fn i6b77f8a7182f2b3a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<4>;
	let mut v26: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v3 = k;
		v12 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v13 = id9a9dbf4d22c7d67(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 2]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if ((v12 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = idc130188548dbbe0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v17, a3, a4, v12);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v17, splat(a1 as u32), splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, splat(a2 as u32));
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							v45 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v46 = fla((cx.fp as u64).wrapping_add(12032), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
							v48 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v41, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v41, 80);
							v51 = id8cf209c1756e92c(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, v45, splat64(a3 as u64), v28, splat(a4 as u32));
							v52 = v51;
							v53 = and_r(v41, v52);
							v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v32);
							v55 = orr_r(v33, v53);
							v56 = bic_r(v41, v55);
							v57 = fla((cx.fp as u64).wrapping_add(9524), 80);
							v58 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
							v59 = bsl_r(v56, v58, v31);
							(v30, v31, v32, v33) = (v56, v59, v54, v55);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v17, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b5;
			}
		} else {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v23;
}

/// `po_added`, called.
pub(super) unsafe fn i6b8bee3882f7dff8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v2 = k;
		v10 = lda_u64(a0, v2);
		v11 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v10, 65536u64);
		v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v2);
		v14 = add64(v11, v13);
		v16 = lt64(v14, v11);
		v17 = bic_r(v2, v16);
		v18 = bsl_w(v17, v14, splat64(18446744073709551615u64 as u64));
		v19 = ge64(splat64(4294967295u64 as u64), a2);
		v22 = and_r(v19, ge64(splat64(4294967295u64 as u64), v18));
		v23 = and_r(v2, v22);
		v25 = shr64(mul64(a2, v18), (16u64 as u32) % 64);
		v26 = bic_r(v2, v23);
		v27 = any(&v26);
		if v27 {
			v30 = ge64(a2, v18);
			v31 = bic_r(v26, v30);
			v32 = bsl_w(v31, v18, a2);
			v33 = bsl_w(v31, a2, v18);
			v35 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v26, shr64(v32, (16u64 as u32) % 64), v33);
			v36 = bsl_w(v26, v35, v25);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v25;
			break 'b3;
		}
	}
	v40 = add64(a1, v39);
	v42 = lt64(v40, a1);
	v43 = bic_r(v2, v42);
	v44 = bsl_w(v43, v40, splat64(18446744073709551615u64 as u64));
	v46 = lda_u64(add64(a0, splat64(32u64 as u64)), v2);
	v47 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v46, 65536u64);
	v48 = add64(v44, v47);
	v50 = lt64(v48, v44);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

/// `wv_cell`, called.
pub(super) unsafe fn i6b976c3d2817095a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: i64;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: i64;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v214: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v225: R<4>;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v266: R<4>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v262: R<2>;
	let mut v264: R<4>;
	'b5: {
		v2 = k;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ceq_r(a5, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = bic_r(v2, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ceq_r(a3, splat(6u32 as u32));
				v53 = and_r(v44, v52);
				v54 = add64(a1, splat64(16u64 as u64));
				v55 = lda_u64(v54, v53);
				v56 = ceq_r(a5, splat(1u32 as u32));
				v57 = v56;
				v58 = bic_r(v53, v57);
				v62 = lda_u32(add64(v55, cat_w(bsl_r(v58, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v64 = bsl_w(v53, cat_w(v62, R([vdupq_n_u32(0); 2])), a2);
				v65 = orr_r(v43, v53);
				v66 = bic_r(v44, v65);
				v67 = any(&v66);
				if v67 {
					'b10: {
						v70 = cle_r(a3, splat(1u32 as u32));
						v71 = ceq_r(a5, splat(2u32 as u32));
						v73 = and_r(v70, v71);
						v74 = and_r(v66, v73);
						v75 = any(&v74);
						if v75 {
							v78 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, a1, a4);
							v84 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
							v86 = bsl_w(v74, cat_w(v84, R([vdupq_n_u32(0); 2])), v64);
							v87 = orr_r(v65, v74);
							(v90, v91) = (v87, v86);
							break 'b10;
						} else {
							(v90, v91) = (v65, v64);
							break 'b10;
						}
					}
					v92 = bic_r(v66, v90);
					v93 = any(&v92);
					if v93 {
						'b15: {
							v95 = ceq_r(a3, splat(0u32 as u32));
							v96 = ceq_r(a5, splat(3u32 as u32));
							v98 = and_r(v95, v96);
							v99 = and_r(v92, v98);
							v100 = any(&v99);
							if v100 {
								v103 = add64(a1, splat64(8u64 as u64));
								v104 = lda_u64(v103, v99);
								v105 = add64(a1, splat64(40u64 as u64));
								v106 = lda_u64(v103, v99);
								v107 = ia3fd3b67369d143b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
								v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), v91);
								v110 = orr_r(v90, v99);
								(v113, v114) = (v110, v109);
								break 'b15;
							} else {
								(v113, v114) = (v90, v91);
								break 'b15;
							}
						}
						v115 = bic_r(v92, v113);
						v116 = any(&v115);
						if v116 {
							'b20: {
								v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
								v121 = and_r(v115, v120);
								v122 = any(&v121);
								if v122 {
									v125 = add64(a1, splat64(8u64 as u64));
									v126 = lda_u64(v125, v121);
									v127 = add64(a1, splat64(40u64 as u64));
									v128 = lda_u64(v125, v121);
									v129 = i0ff0b7592c34c840(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
									v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 2])), v114);
									v132 = orr_r(v113, v121);
									(v135, v136) = (v132, v131);
									break 'b20;
								} else {
									(v135, v136) = (v113, v114);
									break 'b20;
								}
							}
							v137 = bic_r(v115, v135);
							v138 = any(&v137);
							if v138 {
								'b25: {
									v140 = ceq_r(a3, splat(2u32 as u32));
									v141 = ceq_r(a3, splat(3u32 as u32));
									v144 = and_r(orr_r(v140, v141), v56);
									v145 = and_r(v137, v144);
									v146 = any(&v145);
									if v146 {
										v149 = i3de1869b9da57bc0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v145, a1, a4);
										v151 = ceq_r(v149, splat(4294967295u32 as u32));
										v152 = bic_r(v145, v151);
										v153 = ((-1i64 as i32) as i64);
										v156 = bsl_w(v145, bsl_w(v152, cat_w(v149, R([vdupq_n_u32(0); 2])), splat64(v153 as u64)), v136);
										v157 = orr_r(v135, v145);
										(v160, v161) = (v157, v156);
										break 'b25;
									} else {
										(v160, v161) = (v135, v136);
										break 'b25;
									}
								}
								v162 = bic_r(v137, v160);
								v163 = any(&v162);
								if v163 {
									'b30: {
										v166 = and_r(v140, v71);
										v167 = and_r(v162, v166);
										v168 = any(&v167);
										if v168 {
											v171 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v167, a1, a4);
											v180 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v171, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 2]))), v167);
											v182 = bsl_w(v167, cat_w(v180, R([vdupq_n_u32(0); 2])), v161);
											v183 = orr_r(v160, v167);
											(v186, v187) = (v183, v182);
											break 'b30;
										} else {
											(v186, v187) = (v160, v161);
											break 'b30;
										}
									}
									v188 = bic_r(v162, v186);
									v189 = any(&v188);
									if v189 {
										'b37: {
											v192 = and_r(v141, v96);
											v193 = and_r(v188, v192);
											v194 = any(&v193);
											if v194 {
												'b38: {
													v197 = i3de1869b9da57bc0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v193, a1, a4);
													v199 = ceq_r(v197, splat(4294967295u32 as u32));
													v200 = bic_r(v193, v199);
													v201 = ((-1i64 as i32) as i64);
													v202 = any(&v200);
													if v202 {
														v210 = ib874fba782827c92(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v200, a1, v197, a4);
														v211 = bsl_w(v200, v210, splat64(v201 as u64));
														v214 = v211;
														break 'b38;
													} else {
														v214 = splat64(v201 as u64);
														break 'b38;
													}
												}
												v215 = bsl_w(v193, v214, v187);
												v216 = orr_r(v186, v193);
												(v205, v206) = (v216, v215);
												break 'b37;
											} else {
												(v205, v206) = (v186, v187);
												break 'b37;
											}
										}
										v207 = bic_r(v188, v205);
										v208 = any(&v207);
										if v208 {
											'b43: {
												v220 = and_r(ceq_r(a3, splat(4u32 as u32)), v71);
												v221 = and_r(v207, v220);
												v222 = any(&v221);
												if v222 {
													v225 = lda_u64(v54, v221);
													v230 = lda_u32(add64(v225, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v221);
													v232 = bsl_w(v221, cat_w(v230, R([vdupq_n_u32(0); 2])), v206);
													v233 = orr_r(v205, v221);
													(v236, v237) = (v233, v232);
													break 'b43;
												} else {
													(v236, v237) = (v205, v206);
													break 'b43;
												}
											}
											v238 = bic_r(v207, v236);
											v239 = any(&v238);
											if v239 {
												'b50: {
													v243 = and_r(ceq_r(a3, splat(5u32 as u32)), v71);
													v244 = and_r(v238, v243);
													v245 = any(&v244);
													if v245 {
														v248 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words2(iota(0)); stj_u64(v244, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v250 = i6f9c82587df881fd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v244, a1, a4, v248);
														v251 = v250;
														v252 = and_r(v244, v251);
														v253 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v254 = bsl_w(v252, v253, v237);
														v255 = orr_r(v236, v252);
														v256 = bic_r(v244, v255);
														v257 = any(&v256);
														if v257 {
															v266 = lda_u64(v54, v256);
															v273 = lda_u32(add64(v266, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v256);
															v275 = bsl_w(v256, cat_w(v273, R([vdupq_n_u32(0); 2])), v254);
															v276 = orr_r(v255, v256);
															(v260, v261) = (v276, v275);
															break 'b50;
														} else {
															(v260, v261) = (v255, v254);
															break 'b50;
														}
													} else {
														(v260, v261) = (v236, v237);
														break 'b50;
													}
												}
												v262 = bic_r(v238, v260);
												v264 = bsl_w(v262, cat_w(a4, R([vdupq_n_u32(0); 2])), v261);
												v49 = v264;
												break 'b5;
											} else {
												v49 = v237;
												break 'b5;
											}
										} else {
											v49 = v206;
											break 'b5;
										}
									} else {
										v49 = v187;
										break 'b5;
									}
								} else {
									v49 = v161;
									break 'b5;
								}
							} else {
								v49 = v136;
								break 'b5;
							}
						} else {
							v49 = v114;
							break 'b5;
						}
					} else {
						v49 = v91;
						break 'b5;
					}
				} else {
					v49 = v64;
					break 'b5;
				}
			} else {
				v49 = a2;
				break 'b5;
			}
		} else {
			v47 = i9b6501f6e80c2191(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30, v34, a2, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `cand_id`, called.
pub(super) unsafe fn i6cdec8fdbc98f0c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v28: R<2>;
	let mut v20: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v10 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v12 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1 as u64)) as *const u32).read_unaligned();
		if v10 {
			v28 = a2;
			break 'b3;
		} else {
			v20 = v12.wrapping_sub(v14);
			v22 = clt_r(a2, splat(v20 as u32));
			v23 = and_r(v0, v22);
			v24 = add_r(splat(v14 as u32), a2);
			v25 = bic_r(v0, v23);
			v26 = any(&v25);
			if v26 {
				v30 = sub_r(a2, splat(v20 as u32));
				(v33, v34, v35, v36, v37) = (v25, splat(v16 as u32), v30, v24, v23);
				'l6: loop {
					'b11: {
						v38 = any(&v33);
						if v38 {
							v43 = cne_r(v34, splat(v17 as u32));
							v46 = and_r(v43, cne_r(v34, splat(4294967295u32 as u32)));
							v47 = and_r(v33, v46);
							v48 = any(&v47);
							if v48 {
								'b14: {
									v51 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v52 = fla((cx.fp as u64).wrapping_add(9472), 80);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v47, a0, v34);
									v54 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v47, 80);
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v47, 80);
									v57 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v47, v51);
									v59 = clt_r(v35, v57);
									v60 = and_r(v47, v59);
									v61 = any(&v60);
									if v61 {
										v64 = i6800f4d6438b2cec(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, splat64(a0 as u64), v51, v35);
										v66 = clt_r(v64, splat(v14 as u32));
										v67 = bic_r(v60, v66);
										v69 = bsl_r(v60, bsl_r(v67, splat(4294967295u32 as u32), v64), v36);
										v70 = orr_r(v37, v60);
										(v73, v74) = (v70, v69);
										break 'b14;
									} else {
										(v73, v74) = (v37, v36);
										break 'b14;
									}
								}
								v75 = bic_r(v47, v73);
								v77 = bsl_r(v75, sub_r(v35, v57), v35);
								v78 = fla((cx.fp as u64).wrapping_add(6964), 80);
								v79 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
								v80 = bsl_r(v75, v79, v34);
								(v33, v34, v35, v36, v37) = (v75, v80, v77, v74, v73);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v40 = bic_r(v25, v37);
					v41 = bsl_r(v40, splat(4294967295u32 as u32), v36);
					v28 = v41;
					break 'b3;
				}
			} else {
				v28 = v24;
				break 'b3;
			}
		}
	}
	return v28;
}

/// `po_kind`, called.
pub(super) unsafe fn i6cf4d91853609944(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v22 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
				v24 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
				v25 = i59b3ad07fab6bb35(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v22, v24, a2);
				v26 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v20, v25);
				v27 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v28 = any(&v11);
				if v28 {
					i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v26);
					v35 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
					break 'b6;
				} else {
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v8, v26);
					v39 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
					break 'b6;
				}
			}
			v42 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v27, v25, splat(4u32 as u32));
			v32 = v42;
			break 'b5;
		} else {
			v30 = i547c2554779511b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wv_key_hash`, called.
pub(super) unsafe fn i6cfb881123c68b45(cx: Cx, k: R<2>, a0: R<2>, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, splat(0u32 as u32), v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(v15, a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v25, v15), 8);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<2, 4>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<2, 4>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v46 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v46, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `wv_map_set`, called.
pub(super) unsafe fn i6d540364196e1dfe(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i3add04a5f640410b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, splat(0u32 as u32), v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(v29, v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i669be9c574fd49c2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = l64(v43); let xs = words2(a8); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); let b = bits(&v46); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v98 = bsl_r(v94, add_r(v29, splat(1u32 as u32)), v29);
					(v28, v29, v30, v31) = (v94, v98, v93, v88);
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

/// `merge_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i6d5ef5b1ff398661(cx: Cx) {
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
	i982dcf33cf32a07d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `live_row`, called.
pub(super) unsafe fn i6d7d507c2086f68a(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v14: R<2>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla((cx.fp as u64).wrapping_add(7680), 80);
						v24 = fla((cx.fp as u64).wrapping_add(10240), 80);
						v25 = (l64(a0)[first(&v19) & 7] as u64);
						v27 = eq64(a0, splat64(v25 as u64));
						v28 = bic_r(v19, v27);
						v29 = any(&v28);
						if v29 {
							i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, a0, v9);
							v33 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v19, 80);
							break 'b9;
						} else {
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, v25, v9);
							v37 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v19, 80);
							break 'b9;
						}
					}
					'b12: {
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v19, 80);
						v41 = ibbf5d16f091a7634(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, a0, v23, a2);
						v42 = cne_r(v41, splat(4294967295u32 as u32));
						v43 = v42;
						v44 = and_r(v19, v43);
						v45 = any(&v44);
						if v45 {
							v47 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v44, a0, splat(a1 as u32), v41);
							v48 = bsl_r(v44, v47, v42);
							v51 = v48;
							break 'b12;
						} else {
							v51 = v42;
							break 'b12;
						}
					}
					v52 = v51;
					v53 = and_r(v19, v52);
					v54 = bsl_r(v53, v41, v10);
					v55 = orr_r(v11, v53);
					v56 = bic_r(v19, v55);
					v57 = fla((cx.fp as u64).wrapping_add(7732), 80);
					v58 = ld_u32(((cx.fp as u64).wrapping_add(7732)) as *const u8, iota(0), 80);
					v59 = bsl_r(v56, v58, v9);
					(v8, v9, v10, v11) = (v56, v59, v54, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `wv_put`, called.
pub(super) unsafe fn i6da5d5cedad59d38(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32, a4: i32, a5: u32, a6: u32) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words2(mul_r(v44, splat(a4 as u32)))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned(a6);
		return ;
	} else {
		return ;
	}
}

/// `unheld_one`, called.
pub(super) unsafe fn i6da790e1d6dd1c61(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: u32;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v71: u64;
	let mut v72: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v115: u32;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v122: R<4>;
	let mut v123: i32;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v132: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, a0, a1, a2);
				v28 = fla((cx.fp as u64).wrapping_add(15616), 80);
				ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, a0, v27);
				v30 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v24, 80);
				v32 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, v28, a2, splat(a5 as u32));
				v34 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v36 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v34 < v36)) {
					(v44, v45, v46, v47, v48, v49) = (v24, splat(0u32 as u32), splat(v34 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v44, v45, v46, v47, v48, v49) = (v24, splat(0u32 as u32), splat(v36 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v50 = any(&v44);
					if v50 {
						v56 = clt_r(v45, v46);
						v57 = and_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							'b16: {
								v62 = R(core::array::from_fn(|r| vshlq_u32(add_r(v45, v46).0[r], vdupq_n_s32(-1))));
								v63 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v57, a3, v62, 0u32);
								v65 = eq64(v63, v32);
								v66 = and_r(v57, v65);
								v67 = any(&v66);
								if v67 {
									v71 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = mul_r(splat(4u32 as u32), v62);
									v77 = ld_u32((0u64.wrapping_add((v71 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v66, v72), 1);
									v79 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v77.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v80 = and_r(v66, v79);
									v81 = bsl_r(v80, splat(0u32 as u32), v47);
									v82 = orr_r(v48, v80);
									v83 = bic_r(v66, v49);
									v84 = bic_r(v83, v82);
									v85 = orr_r(v49, v84);
									(v88, v89, v90) = (v85, v82, v81);
									break 'b16;
								} else {
									(v88, v89, v90) = (v49, v48, v47);
									break 'b16;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = bic_r(v91, v89);
							v94 = lt64s(v63, v32);
							v95 = and_r(v92, v94);
							v96 = bic_r(v92, v94);
							v98 = bsl_r(v95, add_r(v62, splat(1u32 as u32)), v45);
							v99 = bsl_r(v96, v62, v46);
							(v44, v45, v46, v47, v48, v49) = (v92, v98, v99, v90, v89, v88);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v52 = bic_r(v24, v48);
				v53 = any(&v52);
				if v53 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v53 {
									if ((0u32 < a4)) {
										v108 = 0u32;
										'l25: loop {
											v109 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, a1, a2);
											ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, v109);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
											v112 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v28, a2, splat(v108 as u32));
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a6, a7, v108, v112);
											if v53 {
												v132 = v108.wrapping_add(1u32);
												if v53 {
													if ((v132 < a4)) {
														v108 = v132;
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
							v115 = ((-1i64 as i32) as u32);
							v117 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v118 = mul_r(splat(4u32 as u32), a7);
							v122 = add64(splat64(a6 as u64), add64(splat64(v117 as u64), cat_w(v118, R([vdupq_n_u32(0); 2]))));
							v123 = (v115 as i32);
							{ let i = words2(v118); stj_u32(v52, splat(v123 as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i0c409ba07c1bdbd5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v52, a6, a7, v123);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v106 = bsl_r(v52, splat(1u32 as u32), v47);
					v40 = v106;
					break 'b5;
				} else {
					v40 = v47;
					break 'b5;
				}
			}
		} else {
			v40 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `po_term`, called.
pub(super) unsafe fn i6dabf33446f6ed2f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v1) & 7] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(a1, v1);
			v28 = add64(a1, splat64(24u64 as u64));
			v29 = lda_u64(v28, v1);
			v30 = add64(a1, splat64(32u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = lda_u64(v28, v1);
			v33 = lda_u64(v30, v1);
			v34 = i59b3ad07fab6bb35(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v32, v33, a2);
			v35 = ib5c064afdc92ed19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v27, v29, v31, v34, splat(a3 as u32));
			sta_u64(a4, v1, splat64((0i64 as i64) as u64));
			v38 = ceq_r(v35, splat(4294967295u32 as u32));
			v39 = and_r(v1, v38);
			v40 = bic_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v47 = lda_u64(v28, v40);
				v49 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v40, a0, v47, cat_w(v35, R([vdupq_n_u32(0); 2])), a4);
				v50 = bsl_r(v40, v49, splat(0u32 as u32));
				v45 = v50;
				break 'b5;
			} else {
				v45 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v43 = ib7d77e01b0b07331(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2, a3, v20);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `wv_present`, called.
pub(super) unsafe fn i6dd994694463142f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v124: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v197: R<2>;
	let mut v221: R<2>;
	'b5: {
		v3 = k;
		v28 = (l64(a0)[first(&v3) & 7] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = (l64(a1)[first(&v3) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a2)[first(&v3) & 7] as u64);
		v39 = eq64(a2, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			v50 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
			v51 = sub_r(v50, splat(1u32 as u32));
			v52 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v51);
			v53 = add64(a2, splat64(52u64 as u64));
			v54 = lda_u32(v53, v3);
			v55 = ceq_r(v54, splat(4u32 as u32));
			v56 = v55;
			v57 = and_r(v3, v56);
			v58 = add64(a2, splat64(44u64 as u64));
			v59 = lda_u32(v58, v57);
			v61 = and_r(v55, ceq_r(v59, splat(1u32 as u32)));
			v62 = v61;
			v63 = and_r(v3, v62);
			v64 = add64(a2, splat64(48u64 as u64));
			v65 = lda_u32(v64, v63);
			v69 = and_r(v61, lt64s(cat_w(v65, R([vdupq_n_u32(0); 2])), v52));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v78 = lda_u32(v53, v71);
				v79 = ceq_r(v78, splat(4u32 as u32));
				v80 = v79;
				v81 = and_r(v71, v80);
				v82 = lda_u32(v58, v81);
				v84 = and_r(v79, ceq_r(v82, splat(1u32 as u32)));
				v85 = v84;
				v86 = and_r(v71, v85);
				v87 = lda_u32(v64, v86);
				v90 = and_r(v84, eq64(v52, cat_w(v87, R([vdupq_n_u32(0); 2]))));
				(v93, v94) = (v71, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v95 = any(&v93);
						if v95 {
							v108 = clt_r(v94, v51);
							v109 = and_r(v93, v108);
							v110 = any(&v109);
							if v110 {
								v113 = fla((cx.fp as u64).wrapping_add(9728), 128);
								v116 = add64(v113, mul64(cat_w(v94, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
								v117 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v109, a0, a1, a3, a5, a6, v94);
								sta_u64(v116, v109, v117);
								v119 = bic_r(v109, v70);
								v120 = any(&v119);
								if v120 {
									v124 = bsl_r(v119, add_r(v94, splat(1u32 as u32)), v94);
									(v93, v94) = (v119, v124);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v97 = fla((cx.fp as u64).wrapping_add(9728), 128);
					v98 = i0701626d1286f218(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v71, a0, a1, a2, a4, v97, v51);
					v100 = ceq_r(v98, splat(0u32 as u32));
					v101 = and_r(v71, v100);
					v102 = bsl_r(v101, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v103 = orr_r(v70, v101);
					v104 = bic_r(v71, v103);
					v105 = any(&v104);
					if v105 {
						v129 = cne_r(and_r(v98, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v130 = and_r(v104, v129);
						v132 = bsl_r(v130, ceq_r(v90, R([vdupq_n_u32(0); 2])), v102);
						v133 = orr_r(v103, v130);
						v134 = bic_r(v104, v133);
						v135 = any(&v134);
						if v135 {
							'b20: {
								v139 = sub_r(and_r(v98, splat(268435455u32 as u32)), splat(1u32 as u32));
								v140 = a7;
								v141 = and_r(v134, v140);
								v142 = any(&v141);
								if v142 {
									v146 = lda_u64(add64(a2, splat64(8u64 as u64)), v141);
									v151 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v141);
									v153 = bsl_r(v141, cge_r(v139, v151), a7);
									v156 = v153;
									break 'b20;
								} else {
									v156 = a7;
									break 'b20;
								}
							}
							'b23: {
								v157 = v156;
								v158 = and_r(v134, v157);
								v159 = any(&v158);
								if v159 {
									v162 = lda_u64(add64(a2, splat64(8u64 as u64)), v158);
									v168 = lda_u32(add64(v162, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v158);
									v170 = bsl_r(v158, clt_r(v139, v168), v156);
									v173 = v170;
									break 'b23;
								} else {
									v173 = v156;
									break 'b23;
								}
							}
							'b28: {
								v174 = v173;
								v175 = and_r(v134, v174);
								v176 = any(&v175);
								if v176 {
									'b29: {
										v178 = lda_u32(v53, v175);
										v179 = ceq_r(v178, splat(2u32 as u32));
										v180 = v179;
										v181 = and_r(v175, v180);
										v182 = lda_u32(v58, v181);
										v184 = and_r(v179, ceq_r(v182, splat(1u32 as u32)));
										v185 = v184;
										v186 = and_r(v175, v185);
										v188 = lda_u32(add64(a2, splat64(40u64 as u64)), v186);
										v190 = and_r(v184, cne_r(v188, splat(0u32 as u32)));
										v191 = v190;
										v192 = bic_r(v175, v191);
										v193 = any(&v192);
										if v193 {
											v199 = lda_u64(a2, v192);
											v201 = lda_u32(add64(a2, splat64(32u64 as u64)), v192);
											v206 = lda_u32(add64(v199, mul64(cat_w(add_r(v201, a4), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v192);
											v207 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v192, a0, v206);
											v209 = lda_u64(add64(v207, splat64(600u64 as u64)), v192);
											v215 = lda_u32(add64(v207, add64(v209, cat_w(mul_r(splat(4u32 as u32), v139), R([vdupq_n_u32(0); 2])))), v192);
											v217 = bsl_r(v192, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v215.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v190);
											v220 = v217;
											break 'b29;
										} else {
											v220 = v190;
											break 'b29;
										}
									}
									v221 = bsl_r(v175, v220, v173);
									v196 = v221;
									break 'b28;
								} else {
									v196 = v173;
									break 'b28;
								}
							}
							v197 = bsl_r(v134, v196, v132);
							v76 = v197;
							break 'b5;
						} else {
							v76 = v132;
							break 'b5;
						}
					} else {
						v76 = v102;
						break 'b5;
					}
				}
			} else {
				v76 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v74 = iad5cfa23c7f3b55c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v28, v32, v37, a3, a4, a5, a6, a7);
			v76 = v74;
			break 'b5;
		}
	}
	return v76;
}

/// `k0_text`, called.
#[inline]
pub(super) unsafe fn i6e1f5e474eba6ace(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v12: u32;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v7.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return ((v12 as i64));
}

/// `consolidate_places`'s chunk of every lane.
pub(super) unsafe fn i6e207c259f865337(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i5ca77f7b97874c5f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_header_inner`, called.
pub(super) unsafe fn i6e3dbf77c1785cf2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i9ea3d6a1763f9dd0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_put`, called.
pub(super) unsafe fn i6e527249f8034f58(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `ungiven_one`, called.
pub(super) unsafe fn i6e7d3f77af13b162(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v89: R<2>;
	let mut v91: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v108: i32;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v117: u32;
	'b5: {
		v4 = k;
		v17 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 2]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			(v37, v38, v39, v40) = (v21, splat(0u32 as u32), splat(0u32 as u32), v20);
			'l7: loop {
				'b12: {
					v41 = any(&v37);
					if v41 {
						v49 = clt_r(v38, splat(v35 as u32));
						v50 = and_r(v37, v49);
						v51 = any(&v50);
						if v51 {
							'b17: {
								v55 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v56 = mul_r(splat(4u32 as u32), v38);
								v61 = ld_u32((0u64.wrapping_add((v55 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v50, v56), 1);
								v62 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v61.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v63 = v62;
								v64 = and_r(v50, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i5850891c159d2203(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v64, a0, a1, a2, a3, v38, a4);
									v69 = bsl_r(v64, v68, v62);
									v72 = v69;
									break 'b17;
								} else {
									v72 = v62;
									break 'b17;
								}
							}
							v73 = v72;
							v74 = and_r(v50, v73);
							v75 = bsl_r(v74, splat(0u32 as u32), v39);
							v76 = orr_r(v40, v74);
							v77 = bic_r(v50, v76);
							v78 = any(&v77);
							if v78 {
								v81 = bsl_r(v77, add_r(v38, splat(1u32 as u32)), v38);
								(v37, v38, v39, v40) = (v77, v81, v75, v76);
								continue 'l7;
							} else {
								(v43, v44) = (v76, v75);
								break 'b12;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b12;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b12;
					}
				}
				v45 = bic_r(v21, v43);
				v46 = any(&v45);
				if v46 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v46 {
									if ((0u32 < a4)) {
										v91 = 0u32;
										'l28: loop {
											v92 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, a1, a2);
											v93 = fla((cx.fp as u64).wrapping_add(14592), 80);
											ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, v92);
											v95 = fla((cx.fp as u64).wrapping_add(26624), 80);
											cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v45, 80);
											v97 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, v93, a2, splat(v91 as u32));
											i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a5, a6, v91, v97);
											if v46 {
												v117 = v91.wrapping_add(1u32);
												if v46 {
													if ((v117 < a4)) {
														v91 = v117;
														continue 'l28;
													} else {
														break 'b27;
													}
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v100 = ((-1i64 as i32) as u32);
							v102 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v107 = a5.wrapping_add(((v102.wrapping_add(((4u32.wrapping_mul(a6) as u64))) as u64)));
							v108 = (v100 as i32);
							(((v107 as u64)) as *mut i32).write_unaligned(v108);
							id71ba27a09c47594(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v45, a5, a6, v108);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v89 = bsl_r(v45, splat(1u32 as u32), v44);
					v31 = v89;
					break 'b5;
				} else {
					v31 = v44;
					break 'b5;
				}
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `consolidate_pscan_items_inner`, called.
pub(super) unsafe fn i6e7db01452e646c1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = iba93aafb2bcbe50c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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

/// `text_ascii`, called.
pub(super) unsafe fn i6e96f1afed9fd11e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v24: u8;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20, v21) = (v0, a1, v9, v5);
			'l6: loop {
				'b10: {
					v24 = (((base_on(&v18, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) >= 128u32)) {
						v35 = if any(&v18) { 4294967295u32 } else { v20 };
						v36 = orr_r(v21, v18);
						(v39, v40) = (v36, v35);
						break 'b10;
					} else {
						(v39, v40) = (v21, v20);
						break 'b10;
					}
				}
				v41 = bic_r(v18, v39);
				v42 = any(&v41);
				if v42 {
					v45 = if any(&v41) { v19.wrapping_add(1u32) } else { v19 };
					if v42 {
						if ((v45 < v15)) {
							(v18, v19, v20, v21) = (v41, v45, v40, v39);
							continue 'l6;
						} else {
							(v28, v29) = (v39, v40);
							break 'b7;
						}
					} else {
						(v28, v29) = (v39, v40);
						break 'b7;
					}
				} else {
					(v28, v29) = (v39, v40);
					break 'b7;
				}
			}
		} else {
			(v28, v29) = (v5, v9);
			break 'b7;
		}
	}
	v30 = bic_r(v0, v28);
	return (if any(&v30) { v15 } else { v29 });
}

/// `ch_fn_pattern`, called.
pub(super) unsafe fn i6ea528c97d75cadd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v87: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v163: R<2>;
	'b5: {
		v0 = k;
		sta_u32(a5, v0, splat(4294967295u32 as u32));
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = i62f52b3bb322a1a2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v20, a0, a1, v23);
			sta_u32(a5, v20, v24);
			v26 = lda_u32(a5, v20);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = lda_u32(a5, v31);
				v38 = i432610781694a20e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, splat(0u32 as u32), splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(v44, v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v44.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, clt_r(v44, splat(2u32 as u32)));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, v44, sub_r(splat(1u32 as u32), v44)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v87 = bsl_r(v83, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45) = (v83, v87, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v90 = and_r(v48, v40);
						v92 = ceq_r(v90, v40);
						v93 = and_r(v54, v92);
						v94 = bsl_r(v93, splat(0u32 as u32), splat(4294967295u32 as u32));
						v95 = orr_r(v53, v93);
						v96 = bic_r(v54, v95);
						v97 = any(&v96);
						if v97 {
							v101 = and_r(v40, mvn_r(v48));
							v104 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v109 = orr_r(v104, cne_r(and_r(v101, sub_r(v101, splat(1u32 as u32))), splat(0u32 as u32)));
							v110 = and_r(v96, v109);
							v111 = bsl_r(v110, splat(4294967295u32 as u32), v94);
							v112 = orr_r(v95, v110);
							v113 = bic_r(v96, v112);
							v114 = any(&v113);
							if v114 {
								(v119, v120, v121, v122) = (v113, splat(1u32 as u32), v111, v112);
								'l23: loop {
									'b28: {
										v123 = any(&v119);
										if v123 {
											v131 = clt_r(v120, splat(3u32 as u32));
											v132 = and_r(v119, v131);
											v133 = any(&v132);
											if v133 {
												v136 = lda_u32(a5, v132);
												v137 = add_r(splat(1u32 as u32), v120);
												v139 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v136));
												v144 = lda_u32(add64(a0, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v137)), R([vdupq_n_u32(0); 2]))), v132);
												v145 = cne_r(v144, splat(0u32 as u32));
												v148 = and_r(v145, ceq_r(and_r(v144, splat(15u32 as u32)), v90));
												v154 = and_r(v148, ceq_r(v101, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v144.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
												v155 = and_r(v132, v154);
												v156 = bsl_r(v155, v120, v121);
												v157 = orr_r(v122, v155);
												v158 = bic_r(v132, v157);
												v159 = any(&v158);
												if v159 {
													v163 = bsl_r(v158, add_r(v120, splat(1u32 as u32)), v120);
													(v119, v120, v121, v122) = (v158, v163, v156, v157);
													continue 'l23;
												} else {
													(v125, v126) = (v157, v156);
													break 'b28;
												}
											} else {
												(v125, v126) = (v122, v121);
												break 'b28;
											}
										} else {
											(v125, v126) = (v122, v121);
											break 'b28;
										}
									}
									v127 = bic_r(v113, v125);
									v128 = bsl_r(v127, splat(4294967295u32 as u32), v126);
									v35 = v128;
									break 'b5;
								}
							} else {
								v35 = v111;
								break 'b5;
							}
						} else {
							v35 = v94;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `k0_pass_count_items_inner`, called.
pub(super) unsafe fn i6ed2ca02712fcc6a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ib3c49887246f0c23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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

