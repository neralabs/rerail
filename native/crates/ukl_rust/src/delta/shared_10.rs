//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_digests_items_inner`, called.
pub(super) unsafe fn i18e7443da0d1b917(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v145 = id15ad47d696299cf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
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

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe fn i191291e4706bca3b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: u32;
	let mut v148: u32;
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
								v145 = iaede6246965e1025(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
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

/// `key_cols`, called.
pub(super) unsafe fn i192e9258a0a176dc(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v39: R<4>;
	let mut v43: R<2>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v20), R([vdupq_n_u32(0); 2]))), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 2]));
						v39 = bsl_w(v26, orr_r(v21, shlv64(v34, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v20), R([vdupq_n_u32(0); 2]))), splat(63)))), v21);
						if v27 {
							v43 = bsl_r(v26, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21) = (v26, v43, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ia6ecdb4b76634445(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `probe_of_cols`, called.
pub(super) unsafe fn i194102003c17d47e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u64, a5: u32) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 368);
	v8 = (cx.fp as u64 + 18688);
	i68a5b20bc1028c16(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 60416);
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v8 as u64); 8], &v0, 368);
	v13 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

/// `k0_pass_count_inner`, called.
pub(super) unsafe fn i1961edcdd9ff0a2d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: u64;
	let mut v142: R<4>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v151: u32;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: R<2>;
	let mut v188: R<2>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64 + 7936);
	v57 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64 + 52736);
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v56 as u64) as *mut u8, 176); }
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla(cx.fp as u64 + 28160, 4);
				{ let i = words2(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla(cx.fp as u64 + 19968, 248);
				v118 = fla(cx.fp as u64 + 27904, 4);
				v119 = if5e5a831196c8cc5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla(cx.fp as u64 + 28672, 152);
				zro(at((cx.fp as u64 + 28672), iota(0), 152), &v103, 152);
				zro(at((cx.fp as u64 + 28672), iota(0), 152), &v103, 36);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 28672)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 28708, 152);
				zro(at((cx.fp as u64 + 28708), iota(0), 152), &v103, 36);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 28708)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla(cx.fp as u64 + 28744, 152);
				zro(at((cx.fp as u64 + 28744), iota(0), 152), &v103, 72);
				{ let i = words2(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64 + 28744)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla(cx.fp as u64 + 28816, 152);
				{ let i = words2(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 28816)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 28820, 152);
				{ let i = words2(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 28820)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = i32d2dc8a55077c1c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v136);
				v138 = fla(cx.fp as u64 + 35840, 176);
				cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v56 as u64); 8], &v103, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v103, v138, splat(((v140 as u32)) as u32));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v144);
				v147 = lda_u64(add64(v142, splat64(328u64 as u64)), v103);
				v148 = lo::<2, 4>(v147);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32))));
						v158 = add_r(v154, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 2])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64 + 28672).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words2(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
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
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32))));
				v188 = add_r(v184, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words2(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_header_items`'s chunk of every lane.
pub(super) unsafe fn i198483fd89d7355a(cx: Cx) {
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
	i1e0e2e2f6fbe19e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_bound`, called.
pub(super) unsafe fn i19bcea307d97e3dc(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, splat(12u32 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = clt_r(v27, a2);
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							v46 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v27, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
							(v49, v50, v51, v52) = (v37, splat(0u32 as u32), v28, v29);
							'l10: loop {
								'b15: {
									v53 = any(&v49);
									if v53 {
										v64 = clt_r(v50, v46);
										v65 = and_r(v49, v64);
										v66 = any(&v65);
										if v66 {
											'b20: {
												v69 = add_r(v27, splat(8u32 as u32));
												v71 = add_r(v69, mul_r(splat(4u32 as u32), v50));
												v73 = cge_r(v71, a2);
												v74 = and_r(v65, v73);
												v75 = bsl_r(v74, splat(4294967295u32 as u32), v51);
												v76 = orr_r(v52, v74);
												v77 = bic_r(v65, v76);
												v78 = any(&v77);
												if v78 {
													'b21: {
														v85 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v71)), R([vdupq_n_u32(0); 2]))), v77);
														v86 = ceq_r(v85, splat(1u32 as u32));
														v87 = v86;
														v88 = and_r(v77, v87);
														v89 = any(&v88);
														if v89 {
															v99 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v71, splat(2u32 as u32))));
															v102 = lda_u32(add64(a0, cat_w(v99, R([vdupq_n_u32(0); 2]))), v88);
															v103 = cat_w(v102, R([vdupq_n_u32(0); 2]));
															v107 = lda_u32(add64(a0, cat_w(add_r(v99, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v88);
															v113 = bsl_r(v88, eq64(orr_r(v103, shl64(cat_w(v107, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v86);
															v116 = v113;
															break 'b21;
														} else {
															v116 = v86;
															break 'b21;
														}
													}
													v117 = v116;
													v118 = and_r(v77, v117);
													v119 = bsl_r(v118, v71, v75);
													v120 = orr_r(v76, v118);
													(v92, v93) = (v120, v119);
													break 'b20;
												} else {
													(v92, v93) = (v76, v75);
													break 'b20;
												}
											}
											v94 = bic_r(v65, v92);
											v95 = any(&v94);
											if v95 {
												v123 = bsl_r(v94, add_r(v50, splat(1u32 as u32)), v50);
												(v49, v50, v51, v52) = (v94, v123, v93, v92);
												continue 'l10;
											} else {
												(v55, v56) = (v92, v93);
												break 'b15;
											}
										} else {
											(v55, v56) = (v52, v51);
											break 'b15;
										}
									} else {
										(v55, v56) = (v52, v51);
										break 'b15;
									}
								}
								v57 = bic_r(v37, v55);
								v61 = bsl_r(v57, add_r(v27, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46))), v27);
								(v26, v27, v28, v29) = (v57, v61, v56, v55);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = i4176083a9ee8ee7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `runs_set`, called.
pub(super) unsafe fn i19bd9072b905172f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `po_line_of`, called.
pub(super) unsafe fn i19d074a6ada28055(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<2>) {
	let mut v3: R<2>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v53: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v90: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v25 = fla(cx.fp as u64 + 8192, 64);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 8200, 64);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(a2 as u64), |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 8208, 64);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(a3 as u64), |j| (((cx.fp as u64 + 8208)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 8216, 64);
		v34 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a5), 1);
		{ let i = words2(iota(0)); stj_u64(v3, sx64(v34), |j| (((cx.fp as u64 + 8216)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 8224, 64);
		v39 = add_r(a5, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v39), 1);
		{ let i = words2(iota(0)); stj_u64(v3, sx64(v42), |j| (((cx.fp as u64 + 8224)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		if ((v22 == 4294967295u32)) {
			v53 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v49 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
			v50 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
			v51 = i5361e569d85499a7(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v22, v49, v50);
			v53 = v51;
			break 'b3;
		}
	}
	'b6: {
		v54 = fla(cx.fp as u64 + 8232, 64);
		v56 = ceq_r(v53, splat(4294967295u32 as u32));
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v57, a0, v22, v53, 2u32);
			v61 = bsl_w(v57, v60, splat64((0i64 as i64) as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	{ let i = words2(iota(0)); stj_u64(v3, v64, |j| (((cx.fp as u64 + 8232)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 8240, 64);
	v67 = add_r(a5, splat(20u32 as u32));
	v70 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v67), 1);
	v72 = ceq_r(v70, splat(2u32 as u32));
	v73 = bic_r(v3, v72);
	{ let i = words2(iota(0)); stj_u32(v3, bsl_r(v73, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v76 = fla(cx.fp as u64 + 8248, 64);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v80 = fla(cx.fp as u64 + 8244, 64);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v82 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
	v83 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
	v84 = iea90b8ad9f4fdc66(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v82, v83, true, (0i64 as i64), (0i64 as i64));
	(v86, v87) = (v3, v84);
	'l7: loop {
		'b12: {
			v88 = any(&v86);
			if v88 {
				v94 = cne_r(v87, splat(4294967295u32 as u32));
				v95 = and_r(v86, v94);
				v96 = any(&v95);
				if v96 {
					v99 = ld_u32(((cx.fp as u64 + 8244)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v95, add_r(v99, splat(1u32 as u32)), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v96 {
						v104 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
						v105 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
						v106 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, a0, v24, v87, 2u32);
						v107 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, a0, v24, v87, 3u32);
						v108 = i5ed58433e0f6383e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v95, a0, v104, v105, false, v106, v107);
						v109 = bsl_r(v95, v108, v87);
						(v86, v87) = (v95, v109);
						continue 'l7;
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
		v90 = fla(cx.fp as u64 + 10752, 64);
		cpy(at((cx.fp as u64 + 10752), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v3, 64);
		return ;
	}
}

/// `delta_wide_grid`, called.
pub(super) unsafe fn i19f46376ece71108(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v5: R<2>;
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

/// `phase_parts`, called.
pub(super) unsafe fn i19fd8a4defde2c6a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v83: u32;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v88: u64;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: u32;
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
	v26 = (l64(a3)[first(&v1)] as u64);
	v28 = eq64(a3, splat64(v26 as u64));
	v29 = bic_r(v1, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		'b5: {
			v33 = fla(cx.fp as u64 + 12800, 24);
			v34 = fla(cx.fp as u64 + 13568, 24);
			v35 = any(&v19);
			if v35 {
				i894d67b08ff66216(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
				v40 = fla(cx.fp as u64 + 19968, 24);
				cpy(at((cx.fp as u64 + 13568), iota(0), 24), at((cx.fp as u64 + 19968), iota(0), 24), &v1, 24);
				break 'b5;
			} else {
				i180c2997cfe418bb(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v16, a4);
				v44 = fla(cx.fp as u64 + 19968, 24);
				cpy(at((cx.fp as u64 + 13568), iota(0), 24), at((cx.fp as u64 + 19968), iota(0), 24), &v1, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 12800), iota(0), 24), at((cx.fp as u64 + 13568), iota(0), 24), &v1, 24);
		v48 = fla(cx.fp as u64 + 14336, 48);
		zro(at((cx.fp as u64 + 14336), iota(0), 48), &v1, 48);
		v50 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
		v51 = i66c29527bb61c4ee(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v50);
		{ let i = words2(iota(0)); stj_u64(v1, v51, |j| (((cx.fp as u64 + 14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v53 = fla(cx.fp as u64 + 14344, 48);
		v54 = fla(cx.fp as u64 + 12804, 24);
		v55 = ld_u32(((cx.fp as u64 + 12804)) as *const u8, iota(0), 24);
		v56 = i53109246348f6758(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v55);
		v57 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
		v58 = i53109246348f6758(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v57);
		{ let i = words2(iota(0)); stj_u64(v1, sub64(v56, v58), |j| (((cx.fp as u64 + 14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v62 = fla(cx.fp as u64 + 14352, 48);
		v63 = fla(cx.fp as u64 + 12812, 24);
		v64 = ld_u32(((cx.fp as u64 + 12812)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v64, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v67 = fla(cx.fp as u64 + 14360, 48);
		v68 = fla(cx.fp as u64 + 12816, 24);
		v69 = ld_u32(((cx.fp as u64 + 12816)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v69, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 14368, 48);
		v73 = fla(cx.fp as u64 + 12808, 24);
		v74 = ld_u32(((cx.fp as u64 + 12808)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v74, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 14376, 48);
		v78 = fla(cx.fp as u64 + 12820, 24);
		v79 = ld_u32(((cx.fp as u64 + 12820)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v79, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v83 = 0u32;
		'l6: loop {
			v85 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
			v86 = lo::<2, 4>(v85);
			v88 = ((v83 as u64)).wrapping_mul(8u64);
			v90 = ld_u64(((cx.fp as u64 + 14336).wrapping_add((v88 as u64))) as *const u8, iota(0), 48);
			v91 = add_r(v86, splat(40u32 as u32));
			v93 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a3, v91, a4, v83, v90);
			v94 = any(&v1);
			if v94 {
				v96 = v83.wrapping_add(1u32);
				if v94 {
					if ((v96 < 6u32)) {
						v83 = v96;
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
		ic1696eaff031a47c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, v26, a4);
		return ;
	}
}

/// `cand_key`, called.
pub(super) unsafe fn i1a1fa7827c934ff0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = clt_r(a4, splat(v12 as u32));
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = idb5507c9eda67ddb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ic09364471e60307c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `consolidate_places`'s chunk of every lane.
pub(super) unsafe fn i1a210ddd2afdf65b(cx: Cx) {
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
	i98d9440c2024931c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_key_lowest`, called.
pub(super) unsafe fn i1a5972e66ac7876e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v138: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v195: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v287: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a5, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(v40, v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v62, v28, a2, v40);
								v70 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v40))));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v28, a2, a3, a4, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v138 = bsl_r(v100, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v138, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v141 = fla(cx.fp as u64 + 11520, 368);
					v142 = fla(cx.fp as u64 + 23296, 368);
					i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, a0, a5);
					v144 = fla(cx.fp as u64 + 55296, 368);
					cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 55296), iota(0), 368), &v32, 368);
					cpy(at((cx.fp as u64 + 11520), iota(0), 368), at((cx.fp as u64 + 23296), iota(0), 368), &v32, 368);
					v147 = fla(cx.fp as u64 + 11824, 368);
					{ let i = words2(iota(0)); stj_u32(v32, v48, |j| (((cx.fp as u64 + 11824)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v149 = fla(cx.fp as u64 + 11800, 368);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11800)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v155 = fla(cx.fp as u64 + 11784, 368);
					{ let i = words2(iota(0)); stj_u64(v32, v51, |j| (((cx.fp as u64 + 11784)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v157 = fla(cx.fp as u64 + 11792, 368);
					{ let i = words2(iota(0)); stj_u64(v32, v52, |j| (((cx.fp as u64 + 11792)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v159 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, v141);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a1, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(v191, v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v214 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v191))));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v220, a0, v28, a2, a5, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v220, a0, v28, a2, a5, v163, and_r(R(core::array::from_fn(|r| vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v244, a0, v28, a2, a5, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 2]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v276, a0, v28, a2, a5, v163, v191);
																			v281 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v276, a0, v28, a2, a3, a4, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v287 = bsl_r(v250, add_r(v191, splat(1u32 as u32)), v191);
																(v190, v191, v192) = (v250, v287, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v290 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v187, v141);
										v291 = bsl_r(v187, v290, v163);
										(v162, v163, v164) = (v187, v291, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `delta_net_of`, called.
pub(super) unsafe fn i1aa4fa5815531cfb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v23: u32;
	let mut v29: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v42: u32;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v76: bool;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v78: R<2>;
	let mut v110: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v18)) {
			(v22, v23) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v24 = i937fad0e044fe793(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v23);
				v26 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v22, v24);
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v30 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = and_r((lo::<2, 4>(v30)), splat(v36 as u32));
	(v50, v51, v52, v53) = (v4, v38, splat(v16 as u32), v10);
	'l7: loop {
		'b15: {
			v57 = { let a = at(0u64.wrapping_add((v34 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v50, v59);
			v61 = bsl_r(v60, splat((0i64 as i32) as u32), v52);
			v62 = orr_r(v53, v60);
			v63 = bic_r(v50, v62);
			v64 = any(&v63);
			if v64 {
				(v73, v74, v75) = (v63, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v76 = any(&v73);
						if v76 {
							v85 = and_r(clt_r(v74, splat(v18 as u32)), v75);
							v86 = and_r(v73, v85);
							v87 = any(&v86);
							if v87 {
								v91 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v86, v19, sub_r(v57, splat(1u32 as u32)), v74);
								v92 = i1077e53a1f1a27b4(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v86, a1, a2, v74);
								v94 = bsl_r(v86, eq64(v91, v92), v75);
								v95 = bic_r(v86, v62);
								v96 = any(&v95);
								if v96 {
									v100 = bsl_r(v95, add_r(v74, splat(1u32 as u32)), v74);
									(v73, v74, v75) = (v95, v100, v94);
									continue 'l14;
								} else {
									v78 = v94;
									break 'b22;
								}
							} else {
								v78 = v75;
								break 'b22;
							}
						} else {
							v78 = v75;
							break 'b22;
						}
					}
					v79 = v78;
					v80 = and_r(v63, v79);
					v81 = any(&v80);
					if v81 {
						v103 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v80, v19, v51);
						v104 = bsl_r(v80, v103, v61);
						v105 = orr_r(v62, v80);
						(v68, v69) = (v105, v104);
						break 'b15;
					} else {
						(v68, v69) = (v62, v61);
						break 'b15;
					}
				}
			} else {
				(v68, v69) = (v62, v61);
				break 'b15;
			}
		}
		v70 = bic_r(v50, v68);
		v71 = any(&v70);
		if v71 {
			v110 = bsl_r(v70, and_r(add_r(v51, splat(1u32 as u32)), splat(v36 as u32)), v51);
			if v71 {
				(v50, v51, v52, v53) = (v70, v110, v69, v68);
				continue 'l7;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `consolidate_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i1ac493e5d8ade993(cx: Cx) {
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
	ibc5549a9de20ad3b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `claim`, called.
pub(super) unsafe fn i1af5e04cfe98e00b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `state_reading`, called.
pub(super) unsafe fn i1afd5636a0eb6249(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v59: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	(((a3 as u64)) as *mut u64).write_unaligned(0u64);
	v11 = a3.wrapping_add(8u64);
	(((v11 as u64)) as *mut u64).write_unaligned(0u64);
	v13 = a3.wrapping_add(16u64);
	(((v13 as u64)) as *mut u64).write_unaligned(0u64);
	(v16, v17, v18) = (v1, a1, v8);
	'l1: loop {
		v19 = any(&v16);
		if v19 {
			v22 = cne_r(v17, splat(4294967295u32 as u32));
			v23 = and_r(v16, v22);
			v24 = any(&v23);
			if v24 {
				'b10: {
					v27 = fla(cx.fp as u64 + 6656, 80);
					v28 = fla(cx.fp as u64 + 9216, 80);
					i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, a0, v17);
					v30 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v23, 80);
					cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v23, 80);
					v33 = fla(cx.fp as u64 + 6720, 80);
					v34 = cne_r(ld_u8(((cx.fp as u64 + 6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v36 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
					v37 = and_r(v23, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = id8af9e3f73c8d7b1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v37, v27, a2, splat64(a3 as u64));
							v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
							v44 = and_r(v37, v43);
							v45 = any(&v44);
							if v45 {
								(((a3 as u64)) as *mut u64).write_unaligned(0u64);
								(((v11 as u64)) as *mut u64).write_unaligned(0u64);
								(((v13 as u64)) as *mut u64).write_unaligned(0u64);
								break 'b11;
							} else {
								break 'b11;
							}
						}
						v59 = orr_r(v18, v37);
						v48 = v59;
						break 'b10;
					} else {
						v48 = v18;
						break 'b10;
					}
				}
				v49 = bic_r(v23, v48);
				v50 = fla(cx.fp as u64 + 6708, 80);
				v51 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
				v52 = bsl_r(v49, v51, v17);
				(v16, v17, v18) = (v49, v52, v48);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_rel`, called.
pub(super) unsafe fn i1b1435e3c322b86f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v15: R<4>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i42210352887f9cb8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 5u32);
	return v15;
}

/// `drop_parts_drop`'s chunk of every lane.
pub(super) unsafe fn i1b48263e56099372(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v49: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<2>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<2>;
	let mut v181: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v183: R<2>;
	let mut v195: u32;
	let mut v197: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: u32;
	let mut v187: bool;
	let mut v207: R<2>;
	let mut v210: u32;
	let mut v217: u32;
	let mut v212: u32;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v256: u64;
	let mut v257: R<2>;
	let mut v226: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v263: u32;
	let mut v231: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v269: u32;
	let mut v270: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v253: R<2>;
	let mut v279: u32;
	let mut v281: R<2>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v295: R<4>;
	let mut v333: R<2>;
	let mut v334: u32;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: u32;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: u32;
	let mut v313: R<2>;
	let mut v315: R<4>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v320: u32;
	let mut v322: R<4>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v453: u32;
	let mut v455: R<2>;
	let mut v458: R<4>;
	let mut v459: u32;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: u64;
	let mut v463: i64;
	let mut v465: R<2>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v470: u32;
	let mut v471: u32;
	let mut v472: u32;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v402: R<4>;
	let mut v403: R<2>;
	let mut v434: u32;
	let mut v409: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v418: R<4>;
	let mut v422: u32;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v425: u32;
	let mut v426: u32;
	let mut v429: u64;
	let mut v430: u32;
	let mut v432: u32;
	let mut v445: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v49 = 0u32;
		v53 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v93 = (cx.fp as u64 + 216576);
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v14, v12, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v14, v12, v96);
			v104 = v10.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v11.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v13.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v42.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words2(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b26: {
					v142 = (words2(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b26;
					} else {
						v158 = 0u32;
						break 'b26;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			v162 = (cx.fp as u64 + 29184);
			{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v162 as u64) as *mut u8, 16); }
			v165 = (((v104.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v90, v165);
			v168 = (((v104.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v90, v168);
			v170 = (((v162 as u64)) as *const u64).read_unaligned();
			v171 = (v170 as u32);
			v172 = fla(cx.fp as u64 + 30208, 5200);
			v173 = i5a054cb3f5ce745b(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, splat64(v90 as u64), v171, v172);
			v175 = (((v166.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v176 = (v175 as u32);
			(v178, v179, v180) = (v8, v88, splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v181 = any(&v178);
					if v181 {
						v190 = clt_r(v179, splat(v176 as u32));
						v191 = and_r(v178, v190);
						v192 = any(&v191);
						if v192 {
							v195 = (words2(v173)[first(&v191)] as u32);
							v197 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v179));
							v200 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v191, v197), 1);
							v201 = ied426ff0f7e78fd9(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v191, v172, v195, v200, 0u64, splat(0u32 as u32), (0i64 as i32));
							v203 = bsl_r(v191, add_r(v180, v201), v180);
							if v192 {
								v207 = bsl_r(v191, add_r(v179, splat(v89 as u32)), v179);
								(v178, v179, v180) = (v191, v207, v203);
								continue 'l25;
							} else {
								v183 = v203;
								break 'b31;
							}
						} else {
							v183 = v180;
							break 'b31;
						}
					} else {
						v183 = v180;
						break 'b31;
					}
				}
				'b36: {
					v184 = and_r(v88, splat(7));
					v185 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
					v186 = v89.checked_div(8u32).unwrap_or(0);
					v187 = (v186 <= 1u32);
					if v187 {
						v210 = { let v = words2(v183); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v217 = v210;
						break 'b36;
					} else {
						'b41: {
							v212 = { let v = words2(v183); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v214 = ceq_r(v184, splat(0u32 as u32));
							v215 = any(&v214);
							if v215 {
								{ let i = words2(v185); stj_u32(v214, splat(v212 as u32), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v226 = fla(cx.fp as u64 + 201728, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
						(v229, v230) = (v8, v184);
						'l43: loop {
							'b52: {
								v231 = any(&v229);
								if v231 {
									v238 = clt_r(v230, splat(v186 as u32));
									v239 = and_r(v229, v238);
									v240 = any(&v239);
									if v240 {
										v246 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v239, v230), 4);
										v247 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stj_u32(v239, add_r(v247, v246), |j| (((cx.fp as u64 + 201728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v240 {
											v253 = bsl_r(v239, add_r(v230, splat(8u32 as u32)), v230);
											(v229, v230) = (v239, v253);
											continue 'l43;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v233 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
							v234 = { let v = words2(v233); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v217 = v234;
							break 'b36;
						}
					}
				}
				'b42: {
					if v119 {
						v256 = v43.wrapping_add(0u64);
						v257 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v118, v169, v217);
						(((v256 as u64)) as *mut u32).write_unaligned((words2(v257)[last(&v118)] as u32));
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v263 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v263 == 4294967295u32)) {
					return;
				} else {
					if ((0u32 < v176)) {
						(v269, v270) = (0u32, 0u32);
						'l53: loop {
							'b58: {
								v271 = add_r(splat(v269 as u32), v88);
								v273 = clt_r(v271, splat(v176 as u32));
								v274 = bic_r(v8, v273);
								v275 = any(&v273);
								if v275 {
									v279 = (words2(v173)[first(&v273)] as u32);
									v281 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v271));
									v284 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v273, v281), 1);
									v285 = ied426ff0f7e78fd9(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v273, v172, v279, v284, 0u64, splat(0u32 as u32), (0i64 as i32));
									v288 = v285;
									break 'b58;
								} else {
									v288 = splat(v49 as u32);
									break 'b58;
								}
							}
							'b67: {
								v289 = bsl_r(v274, splat(0u32 as u32), v288);
								v290 = fla(cx.fp as u64 + 198656, 8);
								if v187 {
									v292 = fla(cx.fp as u64 + 201728, 4);
									{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
									(v297, v298) = (v289, 1u32);
									'l61: loop {
										v299 = { let v = words2(v297); let l = words2(splat(v298 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
										v300 = iota(cx.lid0 % 32);
										v302 = cge_r(v300, splat(v298 as u32));
										v303 = bic_r(v8, v302);
										v304 = bsl_r(v303, v297, v299);
										v306 = cge_r(v184, splat(v298 as u32));
										v308 = bsl_r(v306, add_r(v297, v304), v297);
										v309 = v298.wrapping_shl(1u32 as u32);
										if ((v309 < 8u32)) {
											(v297, v298) = (v308, v309);
											continue 'l61;
										} else {
											v313 = { let v = words2(v308); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
											{ let v: R<2> = v313; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
											v315 = fla(cx.fp as u64 + 201472, 8);
											{ let i = words2(iota(0)); stjf_u32(sub_r(v308, v289), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v318 = fla(cx.fp as u64 + 201476, 8);
											v319 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
											v320 = (((cx.fp as u64 + 201728).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words2(iota(0)); stjf_u32(splat(v320 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v322 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v8, 8);
											break 'b67;
										}
									}
								} else {
									v295 = fla(cx.fp as u64 + 201728, 4);
									(v333, v334) = (v289, 1u32);
									'l62: loop {
										v335 = { let v = words2(v333); let l = words2(splat(v334 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
										v336 = iota(cx.lid0 % 32);
										v338 = cge_r(v336, splat(v334 as u32));
										v339 = bic_r(v8, v338);
										v340 = bsl_r(v339, v333, v335);
										v342 = cge_r(v184, splat(v334 as u32));
										v344 = bsl_r(v342, add_r(v333, v340), v333);
										v345 = v334.wrapping_shl(1u32 as u32);
										if ((v345 < 8u32)) {
											(v333, v334) = (v344, v345);
											continue 'l62;
										} else {
											'b72: {
												{ let v: R<2> = v344; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
												v351 = ceq_r(v184, splat(7u32 as u32));
												v352 = any(&v351);
												if v352 {
													v356 = add64(splat64(v42 as u64), mul64(cat_w(v185, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v357 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
													{ let i = words2(v185); stj_u32(v351, v357, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b72;
												} else {
													break 'b72;
												}
											}
											'b86: {
												if ((v186 <= 8u32)) {
													v365 = clt_r(v184, splat(v186 as u32));
													v366 = bic_r(v8, v365);
													v370 = ld_u32(base_on(&v365, 0u64.wrapping_add((v42 as u64))), ix_on(v365, v184), 4);
													v371 = bsl_r(v366, splat(0u32 as u32), v370);
													(v379, v380) = (v371, 1u32);
													'l78: loop {
														v381 = { let v = words2(v379); let l = words2(splat(v380 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
														v383 = cge_r(v336, splat(v380 as u32));
														v384 = bic_r(v8, v383);
														v385 = bsl_r(v384, v379, v381);
														v387 = cge_r(v184, splat(v380 as u32));
														v389 = bsl_r(v387, add_r(v379, v385), v379);
														v390 = v380.wrapping_shl(1u32 as u32);
														if ((v390 < 8u32)) {
															(v379, v380) = (v389, v390);
															continue 'l78;
														} else {
															v394 = fla(cx.fp as u64 + 201472, 8);
															v395 = sub_r(v389, v371);
															v397 = { let v = words2(v395); let l = words2(and_r(v185, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															v398 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
															{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v397, v398), v289), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v402 = fla(cx.fp as u64 + 201476, 8);
															v403 = { let v = words2(v389); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															{ let i = words2(iota(0)); stjf_u32(v403, |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b86;
														}
													}
												} else {
													'b85: {
														if v119 {
															'b89: {
																if v119 {
																	if ((0u32 < v186)) {
																		(v425, v426) = (0u32, 0u32);
																		'l90: loop {
																			v429 = v42.wrapping_add((((v425 as u64)).wrapping_mul(4u64)));
																			v430 = (((v429 as u64)) as *const u32).read_unaligned();
																			(((v429 as u64)) as *mut u32).write_unaligned(v426);
																			v432 = v426.wrapping_add(v430);
																			if v119 {
																				v445 = v425.wrapping_add(1u32);
																				if v119 {
																					if ((v445 < v186)) {
																						(v425, v426) = (v445, v432);
																						continue 'l90;
																					} else {
																						v434 = v432;
																						break 'b89;
																					}
																				} else {
																					v434 = v432;
																					break 'b89;
																				}
																			} else {
																				v434 = v432;
																				break 'b89;
																			}
																		}
																	} else {
																		v434 = 0u32;
																		break 'b89;
																	}
																} else {
																	v434 = 0u32;
																	break 'b89;
																}
															}
															(((v42.wrapping_add((((v186 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v434);
															break 'b85;
														} else {
															break 'b85;
														}
													}
													v409 = fla(cx.fp as u64 + 201472, 8);
													v413 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v185, 4);
													v414 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v413, v414), v289), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v418 = fla(cx.fp as u64 + 201476, 8);
													v422 = (((v42.wrapping_add((((v186 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words2(iota(0)); stjf_u32(splat(v422 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b86;
												}
											}
											v375 = fla(cx.fp as u64 + 201472, 8);
											v376 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v8, 8);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v325 = fla(cx.fp as u64 + 202752, 8);
								v326 = fla(cx.fp as u64 + 198912, 8);
								cpy(at((cx.fp as u64 + 198912), iota(0), 8), at((cx.fp as u64 + 202752), iota(0), 8), &v8, 8);
								cpy(at((cx.fp as u64 + 198656), iota(0), 8), at((cx.fp as u64 + 198912), iota(0), 8), &v8, 8);
								v330 = cne_r(v289, splat(0u32 as u32));
								v331 = any(&v330);
								if v331 {
									v453 = (words2(v173)[first(&v330)] as u32);
									v455 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v271));
									v458 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v330, v455), 1);
									v459 = v263.wrapping_add(v270);
									v460 = ld_u32(((cx.fp as u64 + 198656)) as *const u8, iota(0), 8);
									v461 = add_r(splat(v459 as u32), v460);
									v462 = (cx.fp as u64 + 29192);
									v463 = (((v462 as u64)) as *const i64).read_unaligned();
									v465 = ied426ff0f7e78fd9(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v330, v172, v453, v458, v169, v461, ((v463 as i32)));
									break 'b73;
								} else {
									break 'b73;
								}
							}
							v468 = fla(cx.fp as u64 + 198660, 8);
							v469 = ld_u32(((cx.fp as u64 + 198660)) as *const u8, iota(0), 8);
							v470 = (((cx.fp as u64 + 198660).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
							v471 = v270.wrapping_add(v470);
							v472 = v269.wrapping_add(v89);
							if ((v472 < v176)) {
								(v269, v270) = (v472, v471);
								continue 'l53;
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `enc_form`, called.
pub(super) unsafe fn i1b7299066cb59223(cx: Cx, k: R<2>, a0: u32, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `po_entry`, called.
pub(super) unsafe fn i1ba7fc4a59f3ecd5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v42: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	'b4: {
		v1 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v19 = i1b1435e3c322b86f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
		(((a3 as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((a4 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v22 = ib23190924cb69a87(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
		v23 = ib62d0b154d4782c4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v16, v19, v22);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lo::<2, 4>(v19);
			v32 = (((v18.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			(v37, v38, v39) = (v27, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v40 = any(&v37);
					if v40 {
						v50 = clt_r(v38, splat(v32 as u32));
						v53 = and_r(v50, ceq_r(v39, splat(4294967295u32 as u32)));
						v54 = and_r(v37, v53);
						v55 = any(&v54);
						if v55 {
							v58 = cne_r(v30, splat(0u32 as u32));
							v59 = v58;
							v60 = and_r(v54, v59);
							v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(0u32 as u32))));
							v67 = ld_u32(base_on(&v60, 0u64.wrapping_add((v18 as u64))), ix_on(v60, v64), 1);
							v70 = and_r(v58, ceq_r(v67, v30));
							v71 = and_r(v54, v70);
							v72 = bsl_r(v71, v38, v39);
							v73 = bic_r(v54, v26);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v38, splat(1u32 as u32)), v38);
								(v37, v38, v39) = (v73, v78, v72);
								continue 'l3;
							} else {
								v42 = v72;
								break 'b9;
							}
						} else {
							v42 = v39;
							break 'b9;
						}
					} else {
						v42 = v39;
						break 'b9;
					}
				}
				v44 = ceq_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v27, v44);
				v46 = orr_r(v26, v45);
				v47 = bic_r(v27, v46);
				v48 = any(&v47);
				if v48 {
					v81 = mul_r(splat(8u32 as u32), v42);
					v84 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v81, splat(3u32 as u32))));
					v87 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v47, v84), 1);
					(((a4 as u64)) as *mut u32).write_unaligned((words2(v87)[last(&v47)] as u32));
					v91 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v81, splat(2u32 as u32))));
					v94 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v47, v91), 1);
					(((a3 as u64)) as *mut u32).write_unaligned((words2(v94)[last(&v47)] as u32));
					v96 = bsl_r(v47, v42, splat(4294967295u32 as u32));
					v35 = v96;
					break 'b4;
				} else {
					v35 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `ch_arity`, called.
pub(super) unsafe fn i1bf3085c58c07c45(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: R<4>;
	let mut v45: u32;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v58: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v59: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla(cx.fp as u64 + 8192, 368);
					v31 = lda_u32(v18, v23);
					v32 = fla(cx.fp as u64 + 19968, 368);
					v33 = (l64(a0)[first(&v23)] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words2(v31)[first(&v23)] as u32);
						ic5e5d12b3e4f0c68(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, a0, v40, 0u32, a1, 1u32, a2);
						v42 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v23, 368);
						break 'b8;
					} else {
						v45 = (words2(v31)[first(&v23)] as u32);
						i01dfe16b667c1dbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, v33, v45, 0u32, a1, 1u32, a2);
						v47 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v23, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v23, 368);
				v51 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, v30);
				(v53, v54, v55) = (v23, v51, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v56 = any(&v53);
						if v56 {
							v62 = cne_r(v54, splat(4294967295u32 as u32));
							v63 = and_r(v53, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v67 = lda_u32(v18, v63);
									v68 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v67, v54, splat(2u32 as u32));
									v69 = eq64(v68, a3);
									v70 = v69;
									v71 = and_r(v63, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u32(v18, v71);
										v76 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v71, a0, v75, v54, splat(3u32 as u32));
										v78 = bsl_r(v71, eq64(v76, a4), v69);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v69;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v63, v82);
								v85 = bsl_r(v83, add_r(v55, splat(1u32 as u32)), v55);
								v86 = bic_r(v63, v22);
								v87 = any(&v86);
								if v87 {
									v89 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v86, v30);
									v90 = bsl_r(v86, v89, v54);
									(v53, v54, v55) = (v86, v90, v85);
									continue 'l9;
								} else {
									v58 = v85;
									break 'b14;
								}
							} else {
								v58 = v55;
								break 'b14;
							}
						} else {
							v58 = v55;
							break 'b14;
						}
					}
					v59 = bsl_r(v23, v58, splat(0u32 as u32));
					v28 = v59;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i58e89ac19dd3c38b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

