//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `uglycl_gate_run_items_inner`, called.
pub(super) unsafe fn ib8e5bc5cada8420b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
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
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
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
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8578d82242090840(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_place_items_n`, called.
pub(super) unsafe fn ib8e87749607f0ad7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v35);
	v37 = fla(cx.fp as u64 + 25600, 64);
	cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v39 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v2, v43);
	v45 = fla(cx.fp as u64 + 20748, 64);
	v46 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
	return bsl_r(v44, v46, splat(0u32 as u32));
}

/// `cache_commit_commit_items_inner`, called.
pub(super) unsafe fn ib8f258f2d3bf21be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_side`, called.
#[inline(never)]
pub(super) unsafe fn ib8fed9bbc44e4c48(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v12: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	v1 = k;
	v9 = 0u32;
	v12 = R([vdupq_n_u32(0); 2]);
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 0u32, 4u32);
	v22 = (v21 as u32);
	v23 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 4u32, 4u32);
	v24 = (v23 as u32);
	v26 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
	v27 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = lo::<2, 4>(v27);
	v30 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, add_r(v26, splat(4u32 as u32)), 4u32);
	v31 = lo::<2, 4>(v30);
	(v33, v34, v35) = (v1, v28, v31);
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, splat64(a0 as u64), splat(v24 as u32), mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<2, 4>(v52)), a4);
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, v31);
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, mul_r(splat(8u32 as u32), v34), 4u32);
				v67 = bsl_r(v40, ceq_r((lo::<2, 4>(v64)), a4), v38);
				v70 = v67;
				break 'b9;
			} else {
				v70 = v38;
				break 'b9;
			}
		}
		'b12: {
			v71 = v70;
			v72 = and_r(v1, v71);
			v73 = any(&v72);
			if v73 {
				v77 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v72, a0, v24, add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)), 4u32);
				v78 = lo::<2, 4>(v77);
				(v81, v82) = (v72, v78);
				break 'b12;
			} else {
				(v81, v82) = (v12, splat(v9 as u32));
				break 'b12;
			}
		}
		v83 = bic_r(v1, v81);
		return bsl_r(v83, splat(0u32 as u32), v82);
	}
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe fn ib8ff7e77c21ffa50(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i88b04306784da41f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `probe_of_key`, called.
pub(super) unsafe fn ib93a58be82757a7e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla(cx.fp as u64 + 6912, 352);
	i7c6b760bab5d6229(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v21, a4);
	v24 = fla(cx.fp as u64 + 59392, 352);
	cpy(at((cx.fp as u64 + 6912), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v1, 352);
	v26 = fla(cx.fp as u64 + 18432, 352);
	cpy(at((cx.fp as u64 + 18432), iota(0), 352), at((cx.fp as u64 + 6912), iota(0), 352), &v1, 352);
	return ;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe fn ib96b402f427cf90b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v224: R<4>;
	let mut v228: u64;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v287: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v312: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v459: u32;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v371: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v379: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v502: R<2>;
	let mut v508: R<2>;
	let mut v514: R<2>;
	let mut v520: R<2>;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v528: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v546: R<4>;
	let mut v547: R<2>;
	let mut v550: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v403: u32;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v381: R<2>;
	let mut v383: u32;
	let mut v385: R<4>;
	let mut v390: R<4>;
	let mut v391: i32;
	let mut v395: R<2>;
	let mut v420: bool;
	let mut v416: R<2>;
	let mut v555: R<2>;
	let mut v557: R<4>;
	let mut v562: R<2>;
	let mut v568: R<2>;
	let mut v585: R<2>;
	let mut v589: R<2>;
	let mut v590: R<4>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v411: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v573: u32;
	let mut v574: u64;
	let mut v575: R<4>;
	let mut v577: R<2>;
	let mut v595: bool;
	let mut v440: u32;
	let mut v441: R<4>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v422: R<2>;
	let mut v425: R<4>;
	let mut v583: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v448: R<2>;
	let mut v607: u32;
	let mut v608: R<4>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v631: R<2>;
	let mut v637: R<2>;
	let mut v639: R<4>;
	let mut v644: R<4>;
	let mut v645: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v651: u32;
	let mut v652: u64;
	let mut v653: R<4>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v668: u32;
	let mut v669: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v673: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 49664);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
				v175 = i59f8a4793265644b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b17: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), v198, splat(v171 as u32));
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = fla(cx.fp as u64 + 23552, 48);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = fla(cx.fp as u64 + 25088, 48);
						v214 = splat(if ((v208 == v208)) { u32::MAX } else { 0 });
						v215 = bic_r(v187, v214);
						v217 = splat(if ((v211 == v211)) { u32::MAX } else { 0 });
						v218 = bic_r(v187, v217);
						v219 = orr_r(v215, v218);
						v220 = any(&v219);
						if v220 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, splat64(v208 as u64), splat64(v211 as u64), 5u32, v173, 2u32);
							v224 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v187, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
							v228 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v228 as u64); 8], &v187, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v187, 48);
						v233 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v235 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v238 = add_r(add_r(splat(v235 as u32), mul_r(splat(128u32 as u32), v233)), splat(8u32 as u32));
						v241 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v238), 1);
						v242 = cne_r(v241, splat(0u32 as u32));
						v243 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
						v245 = cne_r(v243, splat(4294967295u32 as u32));
						v246 = and_r(v187, v245);
						v247 = any(&v246);
						if v247 {
							v249 = i734b03411fc23de9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v246, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v171, v173);
							v251 = ceq_r(v249, splat(4294967295u32 as u32));
							v252 = and_r(v246, v251);
							v253 = orr_r(v186, v252);
							v254 = bic_r(v246, v253);
							v255 = any(&v254);
							if v255 {
								'b28: {
									v262 = mul_r(splat(4u32 as u32), v249);
									v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(2u32 as u32))));
									v268 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v265), 1);
									v269 = cat_w(v268, R([vdupq_n_u32(0); 2]));
									v272 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(1u32 as u32))));
									v275 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v272), 1);
									v278 = add64(v269, sx64(v275));
									v279 = cne_r(v200, splat(268435455u32 as u32));
									v282 = and_r(v279, cne_r(v200, splat(268435454u32 as u32)));
									v283 = and_r(v254, v282);
									v284 = any(&v283);
									if v284 {
										v287 = add_r(splat(5u32 as u32), v175);
										v291 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v283, v287), 4);
										v292 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v283, v76, v291);
										(v310, v311) = (v283, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v312 = any(&v310);
												if v312 {
													v320 = clt_r(v311, v204);
													v321 = and_r(v310, v320);
													v322 = any(&v321);
													if v322 {
														v325 = (words2(v311)[first(&v321)] as u32);
														v326 = i826b43006a407f4c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v325);
														i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, v292, v200, v311, v326);
														v328 = bic_r(v321, v253);
														v329 = any(&v328);
														if v329 {
															v333 = bsl_r(v328, add_r(v311, splat(1u32 as u32)), v311);
															(v310, v311) = (v328, v333);
															continue 'l27;
														} else {
															break 'b39;
														}
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
											'b51: {
												v314 = bic_r(v283, v253);
												v315 = v242;
												v316 = and_r(v314, v315);
												v317 = any(&v316);
												if v317 {
													v336 = i429e708e847049f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, splat64(v76 as u64), splat64(v137 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, v292, v200, v204, v336);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v341 = eq64(v269, splat64((0i64 as i64) as u64));
											v342 = bic_r(v314, v341);
											v344 = bsl_r(v342, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v346 = lda_u64(add64(v292, splat64(600u64 as u64)), v314);
											v351 = add64(v292, add64(v346, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v352 = v344;
											sta_u32(v351, v314, v352);
											ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v314, v292, v200, v352);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v297 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(3u32 as u32))));
								v300 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v297), 1);
								v301 = eq64(v269, v278);
								v304 = orr_r(v301, ceq_r(v300, splat(268435455u32 as u32)));
								v305 = and_r(v254, v304);
								v306 = orr_r(v253, v305);
								v307 = bic_r(v254, v306);
								v308 = any(&v307);
								if v308 {
									'b48: {
										v356 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
										v357 = add_r(splat(5u32 as u32), v356);
										v361 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v307, v357), 4);
										v362 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v361);
										v364 = lt64s(splat64((0i64 as i64) as u64), v269);
										v365 = and_r(v307, v364);
										v366 = any(&v365);
										if v366 {
											(v377, v378) = (v365, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v379 = any(&v377);
													if v379 {
														v398 = clt_r(v378, v204);
														v399 = and_r(v377, v398);
														v400 = any(&v399);
														if v400 {
															v403 = (words2(v378)[first(&v399)] as u32);
															v404 = i826b43006a407f4c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v399, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v403);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v399, v362, v300, v378, v404);
															v406 = bic_r(v399, v306);
															v407 = any(&v406);
															if v407 {
																v411 = bsl_r(v406, add_r(v378, splat(1u32 as u32)), v378);
																(v377, v378) = (v406, v411);
																continue 'l47;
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
												v381 = bic_r(v365, v306);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v381, v362, v300, v204, v269);
												v383 = ((-1i64 as i32) as u32);
												v385 = lda_u64(add64(v362, splat64(600u64 as u64)), v381);
												v390 = add64(v362, add64(v385, cat_w(mul_r(splat(4u32 as u32), v300), R([vdupq_n_u32(0); 2]))));
												v391 = (v383 as i32);
												sta_u32(v390, v381, splat(v391 as u32));
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v381, v362, v300, splat(v391 as u32));
												v395 = bsl_r(v381, add_r(v300, splat(1u32 as u32)), v300);
												v371 = v395;
												break 'b48;
											}
										} else {
											v371 = v300;
											break 'b48;
										}
									}
									'b63: {
										v373 = lt64s(splat64((0i64 as i64) as u64), v278);
										v374 = and_r(v307, v373);
										v375 = any(&v374);
										if v375 {
											(v418, v419) = (v374, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v420 = any(&v418);
													if v420 {
														v435 = clt_r(v419, v204);
														v436 = and_r(v418, v435);
														v437 = any(&v436);
														if v437 {
															v440 = (words2(v419)[first(&v436)] as u32);
															v441 = i826b43006a407f4c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v436, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v440);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v436, v362, v371, v419, v441);
															v443 = bic_r(v436, v306);
															v444 = any(&v443);
															if v444 {
																v448 = bsl_r(v443, add_r(v419, splat(1u32 as u32)), v419);
																(v418, v419) = (v443, v448);
																continue 'l62;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
												v422 = bic_r(v374, v306);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v362, v371, v204, v278);
												v425 = lda_u64(add64(v362, splat64(600u64 as u64)), v422);
												sta_u32(add64(v362, add64(v425, cat_w(mul_r(splat(4u32 as u32), v371), R([vdupq_n_u32(0); 2])))), v422, splat((1i64 as i32) as u32));
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v422, v362, v371, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v416 = orr_r(v306, v307);
									v258 = v416;
									break 'b22;
								} else {
									v258 = v306;
									break 'b22;
								}
							} else {
								v258 = v253;
								break 'b22;
							}
						} else {
							v258 = v186;
							break 'b22;
						}
					}
					v259 = bic_r(v187, v258);
					v260 = any(&v259);
					if v260 {
						v452 = ceq_r(v200, splat(268435455u32 as u32));
						v453 = and_r(v259, v452);
						v454 = orr_r(v258, v453);
						v455 = bic_r(v259, v454);
						v456 = any(&v455);
						if v456 {
							'b42: {
								v459 = (((v153 as u64)) as *const u32).read_unaligned();
								v463 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v459 as u32), v104), splat(2u32 as u32))));
								v466 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v455, v463), 1);
								v468 = v466;
								v469 = v242;
								v470 = and_r(v455, v469);
								v471 = fla(cx.fp as u64 + 23584, 48);
								v472 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v474 = and_r(v242, cne_r(v472, splat(0u32 as u32)));
								v475 = v474;
								v476 = and_r(v455, v475);
								v477 = any(&v476);
								if v477 {
									v480 = fla(cx.fp as u64 + 27392, 128);
									v481 = i74dde5de936c3467(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v476, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v480);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v484 = v468;
								v486 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v487 = and_r(v455, v486);
								v488 = any(&v487);
								if v488 {
									'b64: {
										v490 = (((v206 as u64)) as *const u32).read_unaligned();
										v491 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, v76, v490);
										v492 = ie42ce7ca13515f50(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v174);
										v493 = mul_r(splat(8u32 as u32), v200);
										v496 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(0u32 as u32))));
										{ let i = words2(v496); stj_u32(v487, v174, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v502 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(1u32 as u32))));
										{ let i = words2(v502); stj_u32(v487, v492, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v508 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(2u32 as u32))));
										{ let i = words2(v508); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v514 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(3u32 as u32))));
										{ let i = words2(v514); stj_u32(v487, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v520 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(4u32 as u32))));
										v522 = add64(splat64(v491 as u64), cat_w(v520, R([vdupq_n_u32(0); 2])));
										v523 = and_r(v487, v475);
										v524 = bic_r(v487, v475);
										v525 = any(&v523);
										if v525 {
											v532 = mul_r(splat(8u32 as u32), v174);
											v535 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v532, splat(2u32 as u32))));
											v538 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v523, v535), 1);
											v541 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v532, splat(1u32 as u32))));
											v544 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v523, v541), 1);
											v546 = icdab8386a358393f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, v76, v538, v492, sub_r(v544, splat(1u32 as u32)));
											v547 = lo::<2, 4>(v546);
											v550 = v547;
											break 'b64;
										} else {
											v550 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words2(v520); stj_u32(v487, bsl_r(v524, splat(0u32 as u32), v550), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(5u32 as u32))));
										v557 = add64(splat64(v491 as u64), cat_w(v555, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v555); stj_u32(v487, bsl_r(v524, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v562 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(6u32 as u32))));
										{ let i = words2(v562); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v568 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(7u32 as u32))));
										{ let i = words2(v568); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v525 {
											v573 = (((v209 as u64)) as *const u32).read_unaligned();
											v574 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, v76, v573);
											v575 = fla(cx.fp as u64 + 27392, 128);
											v577 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i3469888c922dc831(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v574 as u64), v175, v575, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v577, add_r(v200, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v583 = orr_r(v454, v487);
									v528 = v583;
									break 'b58;
								} else {
									v528 = v454;
									break 'b58;
								}
							}
							v529 = bic_r(v455, v528);
							v530 = any(&v529);
							if v530 {
								v585 = add_r(splat(5u32 as u32), v175);
								v589 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v529, v585), 4);
								v590 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v529, v76, v589);
								(v593, v594) = (v529, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v595 = any(&v593);
										if v595 {
											v602 = clt_r(v594, v204);
											v603 = and_r(v593, v602);
											v604 = any(&v603);
											if v604 {
												v607 = (words2(v594)[first(&v603)] as u32);
												v608 = i826b43006a407f4c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v603, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v607);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v603, v590, v200, v594, v608);
												v610 = bic_r(v603, v528);
												v611 = any(&v610);
												if v611 {
													v615 = bsl_r(v610, add_r(v594, splat(1u32 as u32)), v594);
													(v593, v594) = (v610, v615);
													continue 'l73;
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									}
									'b89: {
										v597 = and_r(v529, v469);
										v598 = bic_r(v529, v469);
										v599 = any(&v597);
										if v599 {
											v618 = i26a8746136a4c5f0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
											v619 = i3cce81d7e625b23e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v199, v618, v171, v173);
											v622 = v619;
											break 'b89;
										} else {
											v622 = splat(v43 as u32);
											break 'b89;
										}
									}
									'b92: {
										v623 = bsl_r(v598, splat(4294967295u32 as u32), v622);
										if v599 {
											v628 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v623), splat(2u32 as u32))));
											v631 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v597, v628), 1);
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, v590, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v631), R([vdupq_n_u32(0); 2])));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									'b95: {
										v637 = v484;
										v639 = lda_u64(add64(v590, splat64(600u64 as u64)), v529);
										v644 = add64(v590, add64(v639, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v645 = v637;
										sta_u32(v644, v529, v645);
										ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v529, v590, v200, v645);
										v648 = and_r(v529, v475);
										v649 = any(&v648);
										if v649 {
											v651 = (((v209 as u64)) as *const u32).read_unaligned();
											v652 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v648, v76, v651);
											v653 = fla(cx.fp as u64 + 27392, 128);
											v654 = ie42ce7ca13515f50(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v648, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v174);
											v655 = cne_r(v654, splat(4294967295u32 as u32));
											v656 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i3469888c922dc831(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v648, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v652 as u64), v175, v653, v204, v655, orr_r(v656, add_r(v200, splat(1u32 as u32))));
											break 'b95;
										} else {
											break 'b95;
										}
									}
									v664 = and_r(v474, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v665 = and_r(v529, v664);
									v666 = any(&v665);
									if v666 {
										v668 = (((v209 as u64)) as *const u32).read_unaligned();
										v669 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v665, v76, v668);
										v670 = (((v206 as u64)) as *const u32).read_unaligned();
										v671 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v665, v76, v670);
										v673 = (((v671.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v665, splat64(v669 as u64), splat(v673 as u32), v175, v590, v200);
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

/// `probe_val`, called.
pub(super) unsafe fn ib977e51696da9d32(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v28: i64;
	let mut v30: i64;
	let mut v33: i64;
	let mut v36: i64;
	'b5: {
		v2 = k;
		v12 = a0.wrapping_add(176u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		if ((v13 == 0u64)) {
			if ((a1 == 0u32)) {
				v33 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v30 = v33;
				break 'b5;
			} else {
				v36 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v30 = v36;
				break 'b5;
			}
		} else {
			v18 = (((v12 as u64)) as *const u64).read_unaligned();
			v20 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
			v22 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
			v28 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v18, v20, ((((v22.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wv_flips`, called.
pub(super) unsafe fn ib9a79d5d95e15787(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v31 = lda_u32(add64(v27, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v36 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v37 = and_r(v1, v36);
			v38 = bic_r(v1, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v45 = add64(a0, splat64(184u64 as u64));
					v46 = lda_u64(v45, v38);
					v47 = (a4 > (0i64 as i32));
					if v47 {
						v52 = 3u32;
						break 'b8;
					} else {
						v52 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v53 = mul_r(splat(8u32 as u32), a2);
					v59 = lda_u32(add64(v46, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v52 as u32)))), R([vdupq_n_u32(0); 2]))), v38);
					v60 = lda_u64(v45, v38);
					if v47 {
						v64 = 2u32;
						break 'b11;
					} else {
						v64 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v70 = lda_u32(add64(v60, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v64 as u32)))), R([vdupq_n_u32(0); 2]))), v38);
					v71 = i69811a59a51cab72(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, a0, a1, a2, v59, a3, v70);
					v72 = ceq_r(v71, splat(4294967295u32 as u32));
					v73 = v72;
					v74 = and_r(v38, v73);
					v75 = any(&v74);
					if v75 {
						v77 = i69811a59a51cab72(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a0, a1, a2, v59, a3, v59);
						v79 = bsl_r(v74, ceq_r(v77, a3), v72);
						v82 = v79;
						break 'b14;
					} else {
						v82 = v72;
						break 'b14;
					}
				}
				v83 = bsl_r(v38, v82, splat(if true { u32::MAX } else { 0 }));
				v43 = v83;
				break 'b5;
			} else {
				v43 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v41 = ie98ee3fd5760a3f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1, a2, a3, a4);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `wave_semi_scan_items`'s chunk of every lane.
pub(super) unsafe fn ib9eeee42d2bb4505(cx: Cx) {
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
	i7111dc82f0b5276c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write_inner`, called.
pub(super) unsafe fn iba3825c25137c06c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v187: R<2>;
	let mut v193: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v248: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: u64;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v265: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u32;
	let mut v297: R<4>;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v304: u64;
	let mut v273: R<2>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	v8 = k;
	v59 = (l64(a3)[first(&v8)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v8, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 48128);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v8, v73);
		v75 = bic_r(v8, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words2(v71)[first(&v75)] as u32);
				v81 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
				v141 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v65, v140);
				v143 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
				v144 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v65, v143);
				v146 = lda_u32(add64(v94, splat64(12u64 as u64)), v136);
				v148 = lda_u32(add64(v94, splat64(8u64 as u64)), v136);
				v149 = (words2(v146)[first(&v136)] as u32);
				v150 = (words2(v148)[first(&v136)] as u32);
				v151 = i98cf9f7e9b24dcd5(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v141, v144, v107, v149, v150);
				v152 = mul_r(splat(8u32 as u32), v107);
				v158 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v136);
				v159 = ceq_r(v151, splat(4294967295u32 as u32));
				v162 = orr_r(v159, ceq_r(v158, splat(268435455u32 as u32)));
				v163 = and_r(v136, v162);
				v164 = orr_r(v135, v163);
				v165 = bic_r(v136, v164);
				v166 = any(&v165);
				if v166 {
					v173 = add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
					v174 = lda_u32(v173, v165);
					v180 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v165);
					v181 = mul_r(splat(8u32 as u32), v180);
					v187 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v181, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v165);
					v193 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v165);
					v199 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v181, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v165);
					v201 = ceq_r(v174, splat(6u32 as u32));
					v202 = bic_r(v165, v201);
					v203 = bsl_r(v202, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
					v208 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(2u32 as u32), v151), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v165);
					v209 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v165, v65, v208);
					(v212, v213) = (v165, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v214 = any(&v212);
							if v214 {
								v235 = clt_r(v213, v199);
								v236 = and_r(v212, v235);
								v237 = any(&v236);
								if v237 {
									'b22: {
										v240 = icdab8386a358393f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v236, v65, v187, v193, v213);
										v241 = add_r(v213, splat(1u32 as u32));
										v243 = clt_r(v241, v199);
										v244 = and_r(v236, v243);
										v245 = any(&v244);
										if v245 {
											v248 = fla(cx.fp as u64 + 23296, 128);
											sta_u64(add64(v248, mul64(cat_w(v213, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v244, v240);
											break 'b22;
										} else {
											break 'b22;
										}
									}
									v255 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v258 = and_r(v255, ceq_r(v241, v199));
									v259 = and_r(v236, v258);
									v265 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v259);
									i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v236, v209, v158, v213, bsl_w(v259, cat_w(sub_r(splat(4294967295u32 as u32), v265), R([vdupq_n_u32(0); 2])), v240));
									v270 = bic_r(v236, v164);
									v271 = any(&v270);
									if v271 {
										v273 = bsl_r(v270, v241, v213);
										(v212, v213) = (v270, v273);
										continue 'l12;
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
						v216 = v203;
						v218 = lda_u64(add64(v209, splat64(600u64 as u64)), v165);
						v223 = add64(v209, add64(v218, cat_w(mul_r(splat(4u32 as u32), v158), R([vdupq_n_u32(0); 2]))));
						v224 = v216;
						sta_u32(v223, v165, v224);
						ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v165, v209, v158, v224);
						v228 = cne_r(v148, splat(4u32 as u32));
						v229 = and_r(v165, v228);
						v230 = orr_r(v164, v229);
						v231 = bic_r(v165, v230);
						v232 = any(&v231);
						if v232 {
							'b27: {
								v276 = fla(cx.fp as u64 + 27392, 48);
								v277 = add64(v88, splat64(40u64 as u64));
								v278 = lda_u32(v277, v231);
								v279 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v65, v278);
								v280 = fla(cx.fp as u64 + 28928, 48);
								v281 = (l64(v144)[first(&v231)] as u64);
								v283 = eq64(v144, splat64(v281 as u64));
								v284 = bic_r(v231, v283);
								v285 = (l64(v279)[first(&v231)] as u64);
								v287 = eq64(v279, splat64(v285 as u64));
								v288 = bic_r(v231, v287);
								v289 = orr_r(v284, v288);
								v290 = any(&v289);
								if v290 {
									v293 = (l64(v88)[first(&v231)] as u64);
									v294 = (words2(v146)[first(&v231)] as u32);
									v295 = (words2(v148)[first(&v231)] as u32);
									i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v293, v144, v279, 2u32, v294, v295);
									v297 = fla(cx.fp as u64 + 34304, 48);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v231, 48);
									break 'b27;
								} else {
									v300 = (l64(v88)[first(&v231)] as u64);
									v301 = (words2(v146)[first(&v231)] as u32);
									v302 = (words2(v148)[first(&v231)] as u32);
									i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v300, v281, v285, 2u32, v301, v302);
									v304 = (cx.fp as u64 + 34304);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), [(v304 as u64); 8], &v231, 48);
									break 'b27;
								}
							}
							cpy(at((cx.fp as u64 + 27392), iota(0), 48), at((cx.fp as u64 + 28928), iota(0), 48), &v231, 48);
							v308 = lda_u32(v277, v231);
							v309 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v65, v308);
							v310 = fla(cx.fp as u64 + 23296, 128);
							v311 = sub_r(v199, splat(1u32 as u32));
							v312 = R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i3469888c922dc831(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, splat64(v65 as u64), v141, v276, v309, v151, v310, v311, splat(if true { u32::MAX } else { 0 }), orr_r(v312, add_r(v158, splat(1u32 as u32))));
							v317 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v318 = bic_r(v231, v317);
							sta_u32(v173, v231, bsl_r(v318, splat(4u32 as u32), splat(3u32 as u32)));
							v322 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v323 = and_r(v231, v322);
							v324 = any(&v323);
							if v324 {
								v326 = lda_u32(v277, v323);
								v327 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v323, v65, v326);
								v329 = lda_u32(add64(v144, splat64(360u64 as u64)), v323);
								ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v323, v327, v329, v151, v209, v158);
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i6a9ba8a2c0d8a14a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `bloom_word_at`, called.
pub(super) unsafe fn ibaad5032671cc7d2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = ie7a688e623432f08(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(splat(a2 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(splat(a2 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `anti_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn ibaf048c9bdb5e326(cx: Cx) {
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
	i20c0b2eec060cff0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_seal_items_inner`, called.
pub(super) unsafe fn ibb5ffe5308cf2d91(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i6b4a0158c42a3993(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i072f01883d54185e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn ibb7fabe8d92065d6(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v56: i64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v105: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v135: u32;
	let mut v136: bool;
	let mut v150: R<2>;
	let mut v147: u32;
	let mut v148: bool;
	let mut v141: u32;
	let mut v142: bool;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v155: u32;
	let mut v157: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v167: u32;
	let mut v161: i32;
	let mut v163: R<2>;
	let mut v190: R<4>;
	let mut v194: R<4>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<4>;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<4>;
	let mut v225: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<4>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v382: R<4>;
	let mut v383: u32;
	let mut v384: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v351: R<4>;
	let mut v385: R<2>;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v402: u32;
	let mut v352: bool;
	let mut v406: bool;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v362: R<4>;
	let mut v413: R<4>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v476: R<4>;
	let mut v477: u32;
	let mut v478: R<4>;
	let mut v417: R<2>;
	let mut v420: R<4>;
	let mut v423: R<2>;
	let mut v426: R<4>;
	let mut v379: R<2>;
	let mut v479: R<2>;
	let mut v480: u32;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v486: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<4>;
	let mut v496: u32;
	let mut v434: u32;
	let mut v436: u64;
	let mut v438: u32;
	let mut v440: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v463: u64;
	let mut v506: R<4>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v445: u32;
	let mut v450: u32;
	let mut v452: u64;
	let mut v456: u32;
	let mut v458: u64;
	let mut v459: i64;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v513: R<2>;
	let mut v516: R<4>;
	let mut v519: R<2>;
	let mut v522: R<4>;
	let mut v468: u64;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v575: u32;
	let mut v580: R<4>;
	let mut v581: R<2>;
	let mut v530: u32;
	let mut v532: u64;
	let mut v534: u32;
	let mut v536: u64;
	let mut v469: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v559: u64;
	let mut v541: u32;
	let mut v546: u32;
	let mut v548: u64;
	let mut v552: u32;
	let mut v554: u64;
	let mut v555: i64;
	let mut v564: u64;
	let mut v565: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v45 = 0u32;
		v56 = 0i64;
		v59 = 0u64;
		v62 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v68 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v72 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v68 >= v72)) {
				return;
			} else {
				v77 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v82 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v77 >= v82)) {
					return;
				} else {
					v86 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v91 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v86 >= v91)) {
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
	v96 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v97 = iota(cx.lid0);
	v98 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v99 = (cx.fp as u64 + 16896);
	v100 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v102 = (cx.fp as u64 + 79872);
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v100 as u64) as *mut u8, 176); }
	{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v99 as u64) as *mut u8, 176); }
	v105 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v96);
	if ((v105 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v109 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v105);
			v113 = v12.wrapping_add((((v105.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v116 = v13.wrapping_add(((v105.wrapping_mul(v64) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = v15.wrapping_add(v122);
			v124 = v16.wrapping_add(v122);
			v125 = v96.wrapping_sub(v109);
			v127 = ceq_r(v97, splat(0u32 as u32));
			v128 = any(&v127);
			if v128 {
				'b17: {
					v130 = v43.wrapping_add(0u64);
					v135 = (((v123.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v136 = (v125 >= v135);
					if v136 {
						v150 = splat(if v136 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v147 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v148 = (v147 != 0u32);
							if v148 {
								v159 = splat(if v148 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v155 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v127, splat(if ((v155 != 0u32)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
								v159 = v157;
								break 'b24;
							}
						}
						v161 = (words2(and_r(v159, splat(1)))[first(&v127)] as i32);
						v163 = bsl_r(v127, splat(if ((v161 != 0)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v150 = v163;
						break 'b17;
					}
				}
				'b27: {
					v151 = (words2(v150)[first(&v127)] != 0);
					if v151 {
						v167 = 1u32;
						break 'b27;
					} else {
						v167 = 0u32;
						break 'b27;
					}
				}
				(((v130 as u64)) as *mut u32).write_unaligned(v167);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v141 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v142 = (v141 != 0u32);
		if v142 {
			return;
		} else {
			'b28: {
				v171 = fla(cx.fp as u64 + 29184, 208);
				v172 = fla(cx.fp as u64 + 35840, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v113, v116, false);
				v174 = fla(cx.fp as u64 + 82432, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 82432), iota(0), 208), &v10, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v10, 208);
				v177 = fla(cx.fp as u64 + 42496, 64);
				v178 = v113.wrapping_add(4u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v179);
				v181 = fla(cx.fp as u64 + 29388, 208);
				v182 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v183 = fla(cx.fp as u64 + 44544, 64);
				v185 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
				v186 = bic_r(v10, v185);
				v187 = any(&v186);
				if v187 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v180 as u64), v182);
					v190 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v10, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v180, v182);
					v194 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v10, 64);
				v198 = (((v178 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v198);
				v200 = fla(cx.fp as u64 + 46848, 104);
				v202 = (((v113.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v202);
				v204 = fla(cx.fp as u64 + 62976, 64);
				cpy(at((cx.fp as u64 + 62976), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v10, 64);
				v206 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v208 = lda_u32(add64(v206, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v209 = fla(cx.fp as u64 + 50176, 104);
				v211 = splat(if ((v203 == v203)) { u32::MAX } else { 0 });
				v212 = bic_r(v10, v211);
				v213 = (l64(v171)[first(&v10)] as u64);
				v215 = eq64(v171, splat64(v213 as u64));
				v216 = bic_r(v10, v215);
				v217 = orr_r(v212, v216);
				v218 = any(&v217);
				if v218 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v203 as u64), v171, v208);
					v221 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v10, 104);
					break 'b31;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v203, v213, v208);
					v225 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v10, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v10, 104);
				v229 = fla(cx.fp as u64 + 53504, 280);
				v231 = splat(if ((v199 == v199)) { u32::MAX } else { 0 });
				v232 = bic_r(v10, v231);
				v233 = orr_r(v216, v232);
				v234 = any(&v233);
				if v234 {
					i5e2c54aae0dd2a47(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v171, splat64(v199 as u64));
					v237 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v10, 280);
					break 'b34;
				} else {
					i8e38e92b986d0e2a(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v213, v199);
					v241 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v10, 280);
					break 'b34;
				}
			}
			v244 = fla(cx.fp as u64 + 63232, 104);
			cpy(at((cx.fp as u64 + 63232), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v10, 104);
			v246 = fla(cx.fp as u64 + 66560, 280);
			cpy(at((cx.fp as u64 + 66560), iota(0), 280), at((cx.fp as u64 + 53504), iota(0), 280), &v10, 280);
			(v249, v250, v251) = (v10, splat(v125 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v252 = any(&v249);
					if v252 {
						v267 = add64(v246, splat64(12u64 as u64));
						v269 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v270 = add64(v267, v269);
						v271 = lda_u32(v270, v249);
						v273 = add64(add64(v246, splat64(24u64 as u64)), v269);
						v274 = lda_u32(v273, v249);
						v277 = cge_r(v250, mul_r(v271, v274));
						v278 = and_r(v249, v277);
						v279 = any(&v278);
						if v279 {
							v282 = lda_u32(v270, v278);
							v283 = lda_u32(v273, v278);
							v286 = bsl_r(v278, sub_r(v250, mul_r(v282, v283)), v250);
							v288 = bsl_r(v278, add_r(v251, splat(1u32 as u32)), v251);
							(v249, v250, v251) = (v278, v286, v288);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v254 = add64(v246, splat64(24u64 as u64));
					v256 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v257 = add64(v254, v256);
					v258 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v259 = { let w0 = words2(v250); let w1 = words2(v258); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v260 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v261 = { let w0 = words2(v250); let w1 = words2(v260); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v263 = ceq_r(v251, splat(0u32 as u32));
					v264 = bic_r(v10, v263);
					v265 = any(&v263);
					if v265 {
						v292 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v263, add64(v246, splat64(40u64 as u64)));
						v295 = v292;
						break 'b43;
					} else {
						v295 = splat(v45 as u32);
						break 'b43;
					}
				}
				'b46: {
					v296 = any(&v264);
					if v296 {
						v299 = lda_u32(add64(v246, v256), v264);
						v301 = add_r(add_r(v299, splat(40u32 as u32)), splat(0u32 as u32));
						v304 = ld_u32((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v264, v301), 1);
						v305 = bsl_r(v264, v304, v295);
						v308 = v305;
						break 'b46;
					} else {
						v308 = v295;
						break 'b46;
					}
				}
				v310 = mul_r(add_r(v261, splat(1u32 as u32)), splat(1024u32 as u32));
				v312 = clt_r(v310, v308);
				v313 = bic_r(v10, v312);
				v314 = bsl_r(v313, v308, v310);
				v315 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v317 = add_r(mul_r(v261, splat(1024u32 as u32)), v97);
				(v319, v320, v321, v322, v323, v324, v325) = (v10, v317, splat64(v56 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v56 as u64), splat64(v315 as u64), splat64(v56 as u64));
				'l47: loop {
					'b52: {
						v326 = any(&v319);
						if v326 {
							v336 = clt_r(v320, v314);
							v337 = and_r(v319, v336);
							v338 = any(&v337);
							if v338 {
								'b56: {
									v341 = and_r(v337, v263);
									v342 = bic_r(v337, v263);
									v343 = any(&v341);
									if v343 {
										v347 = i7c6238b9c4656a69(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v341, add64(v246, splat64(40u64 as u64)), v320, v259);
										v348 = bsl_w(v341, v347, v321);
										v351 = v348;
										break 'b56;
									} else {
										v351 = v321;
										break 'b56;
									}
								}
								'b63: {
									v352 = any(&v342);
									if v352 {
										v355 = lda_u32(add64(v246, v256), v342);
										v357 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v342, splat64(v199 as u64), add_r(v355, splat(40u32 as u32)), v320, v259);
										v359 = bsl_w(v342, v357, v351);
										v362 = v359;
										break 'b63;
									} else {
										v362 = v351;
										break 'b63;
									}
								}
								v364 = lt64s(v362, v322);
								v365 = and_r(v337, v364);
								v366 = bic_r(v337, v364);
								v368 = bsl_w(v366, v322, bsl_w(v365, v362, v323));
								v369 = bsl_w(v337, v368, v322);
								v371 = lt64s(v324, v362);
								v372 = and_r(v337, v371);
								v373 = bic_r(v337, v371);
								v375 = bsl_w(v373, v324, bsl_w(v372, v362, v325));
								v376 = bsl_w(v337, v375, v324);
								if v338 {
									v379 = bsl_r(v337, add_r(v320, splat(v98 as u32)), v320);
									(v319, v320, v321, v322, v323, v324, v325) = (v337, v379, v362, v369, v368, v376, v375);
									continue 'l47;
								} else {
									(v328, v329) = (v369, v376);
									break 'b52;
								}
							} else {
								(v328, v329) = (v322, v324);
								break 'b52;
							}
						} else {
							(v328, v329) = (v322, v324);
							break 'b52;
						}
					}
					v330 = v328;
					v331 = and_r(v97, splat(7));
					v332 = R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32(-3))));
					v333 = v98.checked_div(8u32).unwrap_or(0);
					(v382, v383, v384) = (v330, 1u32, splat64(v59 as u64));
					'l55: loop {
						v385 = lo::<2, 4>(v382);
						v386 = (v383 & 7u32);
						v387 = { let v = words2(v385); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v390 = { let v = words2((lo::<2, 4>(shr64(v382, (32u64 as u32) % 64)))); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v392 = shl64(cat_w(v390, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v394 = orr_r(v392, cat_w(v387, R([vdupq_n_u32(0); 2])));
						v395 = v382;
						v398 = lt64s(v395, v394);
						v399 = bic_r(v10, v398);
						v401 = bsl_w(v399, v394, bsl_w(v398, v382, v384));
						v402 = v383.wrapping_shl(1u32 as u32);
						if ((v402 < 8u32)) {
							(v382, v383, v384) = (v401, v402, v401);
							continue 'l55;
						} else {
							'b64: {
								v406 = (v333 <= 1u32);
								if v406 {
									v413 = v401;
									break 'b64;
								} else {
									'b70: {
										v410 = ceq_r(v331, splat(0u32 as u32));
										v411 = any(&v410);
										if v411 {
											v417 = mul_r(splat(2u32 as u32), v332);
											v420 = add64(splat64(v44 as u64), mul64(cat_w(v417, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v417); stj_u32(v410, (lo::<2, 4>(v401)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v423 = add_r(v417, splat(1u32 as u32));
											v426 = add64(splat64(v44 as u64), mul64(cat_w(v423, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v423); stj_u32(v410, (lo::<2, 4>(shr64(v401, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v434 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v436 = ((v434 as u64)).wrapping_shl(32u64 as u32);
										v438 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v440 = (v436 | ((v438 as u64)));
										if ((1u32 < v333)) {
											(v443, v444) = (v440, 1u32);
											'l77: loop {
												'b87: {
													v445 = 2u32.wrapping_mul(v444);
													v450 = (((v44.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v452 = ((v450 as u64)).wrapping_shl(32u64 as u32);
													v456 = (((v44.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v458 = (v452 | ((v456 as u64)));
													v459 = (v443 as i64);
													if ((v459 < ((v458 as i64)))) {
														v468 = v443;
														break 'b87;
													} else {
														v468 = v458;
														break 'b87;
													}
												}
												v469 = v444.wrapping_add(1u32);
												if ((v469 < v333)) {
													(v443, v444) = (v468, v469);
													continue 'l77;
												} else {
													v463 = v468;
													break 'b78;
												}
											}
										} else {
											v463 = v440;
											break 'b78;
										}
									}
									v413 = splat64(v463 as u64);
									break 'b64;
								}
							}
							v414 = v413;
							v415 = v329;
							(v476, v477, v478) = (v415, 1u32, splat64(v59 as u64));
							'l69: loop {
								v479 = lo::<2, 4>(v476);
								v480 = (v477 & 7u32);
								v481 = { let v = words2(v479); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v484 = { let v = words2((lo::<2, 4>(shr64(v476, (32u64 as u32) % 64)))); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v486 = shl64(cat_w(v484, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v488 = orr_r(v486, cat_w(v481, R([vdupq_n_u32(0); 2])));
								v489 = v476;
								v492 = lt64s(v489, v488);
								v493 = bic_r(v10, v492);
								v495 = bsl_w(v493, v476, bsl_w(v492, v488, v478));
								v496 = v477.wrapping_shl(1u32 as u32);
								if ((v496 < 8u32)) {
									(v476, v477, v478) = (v495, v496, v495);
									continue 'l69;
								} else {
									'b79: {
										if v406 {
											v506 = v495;
											break 'b79;
										} else {
											'b86: {
												v503 = ceq_r(v331, splat(0u32 as u32));
												v504 = any(&v503);
												if v504 {
													v513 = mul_r(splat(2u32 as u32), v332);
													v516 = add64(splat64(v44 as u64), mul64(cat_w(v513, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v513); stj_u32(v503, (lo::<2, 4>(v495)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v519 = add_r(v513, splat(1u32 as u32));
													v522 = add64(splat64(v44 as u64), mul64(cat_w(v519, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v519); stj_u32(v503, (lo::<2, 4>(shr64(v495, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v530 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v532 = ((v530 as u64)).wrapping_shl(32u64 as u32);
												v534 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v536 = (v532 | ((v534 as u64)));
												if ((1u32 < v333)) {
													(v539, v540) = (v536, 1u32);
													'l92: loop {
														'b96: {
															v541 = 2u32.wrapping_mul(v540);
															v546 = (((v44.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v548 = ((v546 as u64)).wrapping_shl(32u64 as u32);
															v552 = (((v44.wrapping_add((((v541 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v554 = (v548 | ((v552 as u64)));
															v555 = (v539 as i64);
															if ((v555 < ((v554 as i64)))) {
																v564 = v554;
																break 'b96;
															} else {
																v564 = v539;
																break 'b96;
															}
														}
														v565 = v540.wrapping_add(1u32);
														if ((v565 < v333)) {
															(v539, v540) = (v564, v565);
															continue 'l92;
														} else {
															v559 = v564;
															break 'b93;
														}
													}
												} else {
													v559 = v536;
													break 'b93;
												}
											}
											v506 = splat64(v559 as u64);
											break 'b79;
										}
									}
									v507 = v506;
									v509 = cne_r(v97, splat(0u32 as u32));
									v510 = bic_r(v10, v509);
									v511 = any(&v510);
									if v511 {
										v572 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v573 = fla(cx.fp as u64 + 63248, 104);
										v574 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v575 = 16u32.wrapping_mul(v125);
										sta_u64(add64(v572, cat_w(add_r(v574, splat(v575 as u32)), R([vdupq_n_u32(0); 2]))), v510, v414);
										v580 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v581 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v580, cat_w(add_r(add_r(v581, splat(v575 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v510, v507);
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

