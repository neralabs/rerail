//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_bound`, called.
pub(super) unsafe fn i9c0e891a44823293(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: bool;
	let mut v20: u32;
	let mut v22: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v29: i64;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v42: bool;
	let mut v36: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v88: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v46: R<2>;
	let mut v94: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v83: R<2>;
	let mut v118: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v130: bool;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v160: R<2>;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v156: R<2>;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v26 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v29 = ((-1i64 as i32) as i64);
			v30 = i0b3590fc25a1aeb9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, v22, v24, v29, v29);
			(v38, v39, v40, v41) = (v4, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(v39, v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b18: {
								v54 = i31ec147be34dee18(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, v22, v24, v29, v29, v39);
								v55 = cne_r(v54, splat(4294967295u32 as u32));
								v56 = v55;
								v57 = and_r(v50, v56);
								v58 = any(&v57);
								if v58 {
									v61 = cat_w(v54, R([vdupq_n_u32(0); 2]));
									v62 = fla(cx.fp as u64 + 10240, 8);
									v63 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v57, splat64(a0 as u64), splat64(v22 as u64), v61, v62);
									v65 = bsl_r(v57, ceq_r(v63, splat(1u32 as u32)), v55);
									v68 = v65;
									break 'b18;
								} else {
									v68 = v55;
									break 'b18;
								}
							}
							v69 = v68;
							v70 = and_r(v50, v69);
							v71 = fla(cx.fp as u64 + 10240, 8);
							v72 = ld64n((cx.fp as u64 + 10240) as u64);
							v75 = and_r(v68, eq64(v72, a2));
							v76 = and_r(v50, v75);
							v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v40);
							v78 = orr_r(v41, v76);
							v79 = bic_r(v50, v78);
							v80 = any(&v79);
							if v80 {
								v83 = bsl_r(v79, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v79, v83, v77, v78);
								continue 'l3;
							} else {
								(v44, v45) = (v78, v77);
								break 'b11;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b11;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b11;
					}
				}
				v46 = bic_r(v4, v44);
				(v33, v34, v35) = (v46, v44, v45);
				break 'b4;
			}
		} else {
			(v33, v34, v35) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v36 = any(&v33);
		if v36 {
			(v90, v91, v92, v93) = (v33, splat(0u32 as u32), v34, v35);
			'l12: loop {
				'b21: {
					v94 = any(&v90);
					if v94 {
						v102 = clt_r(v91, splat(v26 as u32));
						v103 = and_r(v90, v102);
						v104 = any(&v103);
						if v104 {
							'b27: {
								v111 = eq64(and_r(shrv64(splat64(a3 as u64), and_r(lo::<2, 4>(cat_w(v91, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v112 = and_r(v103, v111);
								v113 = bic_r(v103, v112);
								v114 = bic_r(v113, v92);
								v115 = any(&v114);
								if v115 {
									v118 = if9316a91147efd6b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v114, a0, a1, v91);
									(v126, v127, v128, v129) = (v114, splat(0u32 as u32), v93, v92);
									'l26: loop {
										v130 = any(&v126);
										if v130 {
											v133 = clt_r(v127, v118);
											v134 = and_r(v126, v133);
											v135 = any(&v134);
											if v135 {
												v138 = fla(cx.fp as u64 + 10240, 8);
												v139 = (words2(v127)[first(&v134)] as u32);
												v140 = ib245c340deb12909(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v134, splat64(a0 as u64), splat64(a1 as u64), v91, v139, v138);
												v141 = ceq_r(v140, splat(1u32 as u32));
												v142 = v141;
												v143 = and_r(v134, v142);
												v144 = ld64n((cx.fp as u64 + 10240) as u64);
												v147 = and_r(v141, eq64(v144, a2));
												v148 = and_r(v134, v147);
												v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v128);
												v150 = orr_r(v129, v148);
												v151 = bic_r(v134, v150);
												v152 = any(&v151);
												if v152 {
													v156 = bsl_r(v151, add_r(v127, splat(1u32 as u32)), v127);
													(v126, v127, v128, v129) = (v151, v156, v149, v150);
													continue 'l26;
												} else {
													(v121, v122) = (v150, v149);
													break 'b27;
												}
											} else {
												(v121, v122) = (v129, v128);
												break 'b27;
											}
										} else {
											(v121, v122) = (v129, v128);
											break 'b27;
										}
									}
								} else {
									(v121, v122) = (v92, v93);
									break 'b27;
								}
							}
							v123 = bic_r(v103, v121);
							v124 = any(&v123);
							if v124 {
								v160 = bsl_r(v123, add_r(v91, splat(1u32 as u32)), v91);
								(v90, v91, v92, v93) = (v123, v160, v121, v122);
								continue 'l12;
							} else {
								(v96, v97) = (v121, v122);
								break 'b21;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b21;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b21;
					}
				}
				v98 = bic_r(v33, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b13;
			}
		} else {
			v88 = v35;
			break 'b13;
		}
	}
	return v88;
}

/// `ch_rules`, called.
pub(super) unsafe fn i9c6cc1520531b490(cx: Cx, k: R<2>, a0: u64, a1: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = splat(0u32 as u32);
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = i3dbe1b8e51b4350a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `cache_open_open_items_inner`, called.
pub(super) unsafe fn i9c7b54a5125f0dc2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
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
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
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
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `po_line_of`, called.
pub(super) unsafe fn i9c9fcaf81e5b104f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) {
	let mut v3: R<2>;
	let mut v13: i64;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v98: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	'b3: {
		v3 = k;
		v13 = 0i64;
		v22 = fla(cx.fp as u64 + 8192, 64);
		{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 8200, 64);
		{ let i = words2(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 8208, 64);
		{ let i = words2(iota(0)); stj_u64(v3, a3, |j| (((cx.fp as u64 + 8208)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v28 = fla(cx.fp as u64 + 8216, 64);
		v31 = lda_u32(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 2]))), v3);
		{ let i = words2(iota(0)); stj_u64(v3, sx64(v31), |j| (((cx.fp as u64 + 8216)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v35 = fla(cx.fp as u64 + 8224, 64);
		v39 = lda_u32(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		{ let i = words2(iota(0)); stj_u64(v3, sx64(v39), |j| (((cx.fp as u64 + 8224)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v43 = add64(a0, splat64(176u64 as u64));
		v44 = lda_u32(v43, v3);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = lda_u32(v43, v47);
			v51 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
			v52 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
			v53 = (words2(v50)[first(&v47)] as u32);
			v54 = i479e270986c9e5c7(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v47, a0, v53, v51, v52);
			v55 = bsl_r(v47, v54, splat(4294967295u32 as u32));
			v58 = v55;
			break 'b3;
		} else {
			v58 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v59 = fla(cx.fp as u64 + 8232, 64);
		v61 = ceq_r(v58, splat(4294967295u32 as u32));
		v62 = bic_r(v3, v61);
		v63 = any(&v62);
		if v63 {
			v65 = lda_u32(v43, v62);
			v66 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v62, a0, v65, v58, splat(2u32 as u32));
			v67 = bsl_w(v62, v66, splat64((0i64 as i64) as u64));
			v70 = v67;
			break 'b6;
		} else {
			v70 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	{ let i = words2(iota(0)); stj_u64(v3, v70, |j| (((cx.fp as u64 + 8232)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v72 = fla(cx.fp as u64 + 8240, 64);
	v76 = lda_u32(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v78 = ceq_r(v76, splat(2u32 as u32));
	v79 = bic_r(v3, v78);
	{ let i = words2(iota(0)); stj_u32(v3, bsl_r(v79, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v82 = fla(cx.fp as u64 + 8248, 64);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v86 = fla(cx.fp as u64 + 8244, 64);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v88 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
	v89 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
	v90 = i157f80a63d8bb962(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v88, v89, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v92, v93, v94, v95) = (v3, v90, splat64(v13 as u64), splat64(v13 as u64));
	'l7: loop {
		'b12: {
			v96 = any(&v92);
			if v96 {
				v102 = cne_r(v93, splat(4294967295u32 as u32));
				v103 = and_r(v92, v102);
				v104 = any(&v103);
				if v104 {
					v107 = ld_u32(((cx.fp as u64 + 8244)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v103, add_r(v107, splat(1u32 as u32)), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v104 {
						v112 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
						v113 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
						v114 = add64(a0, splat64(180u64 as u64));
						v115 = lda_u32(v114, v103);
						v116 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, a0, v115, v93, splat(2u32 as u32));
						v117 = bsl_w(v103, v116, v94);
						v118 = lda_u32(v114, v103);
						v119 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, a0, v118, v93, splat(3u32 as u32));
						v120 = bsl_w(v103, v119, v95);
						v121 = i157f80a63d8bb962(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v103, a0, v112, v113, splat(if false { u32::MAX } else { 0 }), v117, v120);
						v122 = bsl_r(v103, v121, v93);
						(v92, v93, v94, v95) = (v103, v122, v117, v120);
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
		v98 = fla(cx.fp as u64 + 10752, 64);
		cpy(at((cx.fp as u64 + 10752), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v3, 64);
		return ;
	}
}

/// `wv_known_mask`, called.
pub(super) unsafe fn i9caaa728acf14ccb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(v23, v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23)))), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), v27);
						if v38 {
							v63 = bsl_r(v37, add_r(v23, splat(1u32 as u32)), v23);
							(v22, v23, v24, v25, v26, v27) = (v37, v63, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i265f997f70e6a56f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `k0_nodes`, called.
pub(super) unsafe fn i9cb1736a1eabcfef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `sk_sat_mul`, called.
pub(super) unsafe fn i9cd165166c577d67(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u64 {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v23: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v26: u64;
	let mut v28: u64;
	'b6: {
		'b5: {
			v2 = k;
			v7 = a0.wrapping_shr(32u64 as u32);
			v8 = (a0 & 4294967295u64);
			v9 = a1.wrapping_shr(32u64 as u32);
			v10 = (a1 & 4294967295u64);
			if ((v7 != 0u64)) {
				if ((v9 != 0u64)) {
					v23 = 18446744073709551615u64;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v18 = v7.wrapping_mul(v10);
		v20 = v18.wrapping_add(v8.wrapping_mul(v9));
		if ((v20 > 4294967295u64)) {
			v23 = 18446744073709551615u64;
			break 'b6;
		} else {
			v26 = v8.wrapping_mul(v10);
			v28 = v26.wrapping_add(v20.wrapping_shl(32u64 as u32));
			if ((v28 < v26)) {
				v23 = 18446744073709551615u64;
				break 'b6;
			} else {
				v23 = v28;
				break 'b6;
			}
		}
	}
	return v23;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i9cd85b8358879aa5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i9ce1a5f2b11d6e12(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v23: R<4>;
	let mut v25: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v78: R<4>;
	let mut v79: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: bool;
	let mut v118: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<4>;
	let mut v135: bool;
	let mut v138: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<4>;
	let mut v139: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v171: R<2>;
	let mut v153: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v221: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 2]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<2, 4>(shrv64(v36, and_r(lo::<2, 4>(cat_w(v40, R([vdupq_n_u32(0); 2]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<2, 4>(v36)), v53);
		v58 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i89f6d1db711224bf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(a1, and_r((lo::<2, 4>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, a1), 1);
				v84 = i2766760ec2d9aa66(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				v89 = cne_r(and_r(ceq_r(v83, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v90 = and_r(v68, v89);
				v91 = bic_r(v68, v89);
				v92 = any(&v90);
				if v92 {
					'b14: {
						v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v85), 1);
						v100 = bsl_r(v90, v99, splat(0u32 as u32));
						v102 = bsl_w(v90, cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v103 = add_r(a1, splat(4u32 as u32));
						v106 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v103), 1);
						v107 = bsl_r(v90, v106, splat(0u32 as u32));
						v111 = cne_r(and_r(ceq_r(v107, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v112 = and_r(v90, v111);
						v113 = bic_r(v90, v111);
						v114 = bsl_w(v112, v102, splat64(0u64 as u64));
						v115 = any(&v113);
						if v115 {
							'b17: {
								v129 = cne_r(and_r(ceq_r(v107, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v134 = bsl_w(v130, sx64(v100), splat64(0u64 as u64));
								v135 = any(&v131);
								if v135 {
									'b19: {
										v145 = bsl_r(v131, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v148 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v145), 1);
										v149 = bsl_r(v131, v148, splat(0u32 as u32));
										if v135 {
											(v155, v156, v157, v158, v159, v160, v161, v162) = (v131, splat(0u32 as u32), v149, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v166 = cne_r(and_r(clt_r(v156, v157), splat(1)), splat((0i64 as i32) as u32));
													v167 = and_r(v155, v166);
													v168 = bic_r(v155, v166);
													v169 = any(&v167);
													if v169 {
														v177 = add_r(v156, R(core::array::from_fn(|r| vshlq_u32(sub_r(v157, v156).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v179 = bsl_r(v167, R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v158);
														v181 = add_r(add_r(v145, v179), splat(8u32 as u32));
														v184 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v167, v181), 1);
														v186 = and_r(cle_r(v184, a3), splat(1));
														v187 = add_r(v177, splat(1u32 as u32));
														v189 = cne_r(v186, splat((0i64 as i32) as u32));
														v190 = and_r(v167, v189);
														v191 = bic_r(v167, v189);
														v193 = bsl_r(v191, v156, bsl_r(v190, v187, v159));
														v195 = bsl_r(v191, v177, bsl_r(v190, v157, v160));
														v196 = bsl_r(v167, v193, v156);
														v197 = bsl_r(v167, v195, v157);
														(v200, v201, v202, v203, v204) = (v196, v197, v179, v193, v195);
														break 'b24;
													} else {
														(v200, v201, v202, v203, v204) = (v156, v157, v158, v159, v160);
														break 'b24;
													}
												}
												v205 = bsl_r(v168, v200, v161);
												v206 = orr_r(v162, v168);
												v207 = bic_r(v155, v206);
												v208 = any(&v207);
												if v208 {
													(v155, v156, v157, v158, v159, v160, v161, v162) = (v207, v200, v201, v202, v203, v204, v205, v206);
													continue 'l18;
												} else {
													v171 = v205;
													break 'b19;
												}
											}
										} else {
											v171 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v135 {
										v214 = add_r(add_r(v145, R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v217 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v214), 1);
										v221 = bsl_w(v131, orr_r(shl64(cat_w(v217, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v102), v134);
										v152 = v221;
										break 'b17;
									} else {
										v152 = v134;
										break 'b17;
									}
								} else {
									v152 = v134;
									break 'b17;
								}
							}
							v153 = bsl_w(v113, v152, v114);
							v138 = v153;
							break 'b14;
						} else {
							v138 = v114;
							break 'b14;
						}
					}
					v139 = bsl_w(v90, v138, splat64(0u64 as u64));
					v118 = v139;
					break 'b11;
				} else {
					v118 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v121 = ld_u64(base_on(&v91, 0u64.wrapping_add((a0 as u64))), ix_on(v91, v85), 1);
			v123 = bsl_w(v68, bsl_w(v91, v121, v118), v78);
			v95 = v123;
			break 'b8;
		} else {
			v95 = v78;
			break 'b8;
		}
	}
	return v95;
}

/// `src_item`, called.
pub(super) unsafe fn i9d0930b9f4402bb1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v13: i64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0i64;
	v15 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v18 = fla(cx.fp as u64 + 7680, 80);
	v19 = fla(cx.fp as u64 + 10240, 80);
	i2a0b774dcd9e11fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v15);
	v21 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v25, v26, v27, v28, v29, v30, v31) = (v2, a1, splat(0u32 as u32), splat(v9 as u32), splat64(v13 as u64), splat(v9 as u32), v10);
	'l1: loop {
		'b6: {
			v32 = fla(cx.fp as u64 + 7728, 80);
			v33 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v34 = fla(cx.fp as u64 + 7724, 80);
			v35 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v36 = sub_r(v33, v35);
			v37 = i664a999e4de13eee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v25, v18);
			v38 = add_r(v36, v37);
			v39 = clt_r(v26, v38);
			v40 = add_r(v27, splat(1u32 as u32));
			v43 = orr_r(v39, ceq_r(v40, splat(v17 as u32)));
			v44 = and_r(v25, v43);
			v45 = any(&v44);
			if v45 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words2(cge_r(v26, v36))[last(&v44)] != 0) as u8));
					v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v49 {
						v59 = fla(cx.fp as u64 + 7696, 80);
						v60 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v61 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v63 = lda_u32(add64(v61, splat64(8u64 as u64)), v44);
						v64 = bsl_r(v44, v63, v28);
						v67 = i45efb9cffd04edce(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v44, v60, 0u32, sub_r(add_r(v64, v26), v36), splat(1u32 as u32), 0u64);
						v69 = bsl_w(v44, v67, v29);
						v71 = bsl_r(v44, (lo::<2, 4>(v69)), v30);
						(v77, v78, v79) = (v71, v64, v69);
						break 'b7;
					} else {
						v73 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
						v75 = bsl_r(v44, add_r(v73, v26), v30);
						(v77, v78, v79) = (v75, v28, v29);
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words2(v77)[last(&v44)] as u32));
				v81 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v44, 80);
				v83 = orr_r(v31, v44);
				(v52, v53, v54, v55) = (v83, v78, v79, v77);
				break 'b6;
			} else {
				(v52, v53, v54, v55) = (v31, v28, v29, v30);
				break 'b6;
			}
		}
		'b10: {
			v56 = bic_r(v25, v52);
			v57 = any(&v56);
			if v57 {
				v86 = bsl_r(v56, sub_r(v26, v38), v26);
				v87 = fla(cx.fp as u64 + 7732, 80);
				v88 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
				v89 = fla(cx.fp as u64 + 13568, 80);
				ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v56, a0, v88);
				cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v56, 80);
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v56, 80);
				v95 = v86;
				break 'b10;
			} else {
				v95 = v26;
				break 'b10;
			}
		}
		if v57 {
			v97 = bsl_r(v56, v40, v27);
			if v57 {
				(v25, v26, v27, v28, v29, v30, v31) = (v56, v95, v97, v53, v54, v55, v52);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_change_clear`'s chunk of every lane.
pub(super) unsafe fn i9d2d4d90314d701b(cx: Cx) {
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
	i4c35cd4d204df620(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_serves`, called.
pub(super) unsafe fn i9d3074f234c784ec(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v13: u32;
	let mut v22: i32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v49: R<2>;
	let mut v65: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v148: u32;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v175: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v194: R<4>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v213: R<2>;
	let mut v217: R<2>;
	'b5: {
		v7 = k;
		v13 = 0u32;
		v22 = 0i32;
		v23 = (l64(a0)[first(&v7)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v7, v25);
		v27 = any(&v26);
		if v27 {
			v30 = ceq_r(a2, splat(0u32 as u32));
			v31 = and_r(v7, v30);
			v32 = bic_r(v7, v31);
			v33 = any(&v32);
			if v33 {
				v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v32);
				v41 = cle_r(a2, v40);
				(v44, v45, v46) = (v32, splat(0u32 as u32), v41);
				'l6: loop {
					'b11: {
						v47 = any(&v44);
						if v47 {
							v59 = and_r(clt_r(v45, a2), v46);
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								v65 = lda_u64(add64(a0, splat64(24u64 as u64)), v60);
								v68 = lda_u8(add64(v65, cat_w(v45, R([vdupq_n_u32(0); 2]))), v60);
								v69 = v68;
								v76 = bsl_r(v60, ceq_r(v69, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v45), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v46);
								v77 = bic_r(v60, v31);
								v78 = any(&v77);
								if v78 {
									v82 = bsl_r(v77, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46) = (v77, v82, v76);
									continue 'l6;
								} else {
									v49 = v76;
									break 'b11;
								}
							} else {
								v49 = v46;
								break 'b11;
							}
						} else {
							v49 = v46;
							break 'b11;
						}
					}
					v50 = v49;
					v51 = and_r(v32, v50);
					v52 = bsl_r(v51, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v53 = orr_r(v31, v51);
					v54 = bic_r(v32, v53);
					v55 = any(&v54);
					if v55 {
						'b18: {
							v85 = ceq_r(a2, splat(1u32 as u32));
							v86 = v85;
							v87 = and_r(v54, v86);
							v88 = add64(a0, splat64(32u64 as u64));
							v89 = lda_u64(v88, v87);
							v91 = and_r(v85, ne64(v89, splat64(0u64 as u64)));
							v92 = v91;
							v93 = and_r(v54, v92);
							v95 = lda_u32(add64(a0, splat64(40u64 as u64)), v93);
							v97 = and_r(v91, cne_r(v95, splat(2u32 as u32)));
							v98 = v97;
							v99 = and_r(v54, v98);
							v100 = any(&v99);
							if v100 {
								v103 = lda_u64(v88, v99);
								v106 = ie683718d4ef0de9e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v99, v103, and_r((lo::<2, 4>(a1)), splat(15u32 as u32)));
								v108 = bsl_r(v99, ne64(v106, splat64(0u64 as u64)), v97);
								v111 = v108;
								break 'b18;
							} else {
								v111 = v97;
								break 'b18;
							}
						}
						v112 = v111;
						v113 = and_r(v54, v112);
						v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), v52);
						v115 = orr_r(v53, v113);
						v116 = bic_r(v54, v115);
						v117 = any(&v116);
						if v117 {
							v120 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v116), R([vdupq_n_u32(0); 2]));
							v121 = v120;
							v122 = bic_r(v116, v121);
							v123 = lda_u64(a0, v122);
							v125 = lda_u32(add64(v123, splat64(36u64 as u64)), v122);
							v126 = bsl_r(v122, v125, splat(0u32 as u32));
							(v129, v130, v131, v132, v133, v134) = (v116, splat(0u32 as u32), splat(v22 as u32), splat(v13 as u32), v115, v114);
							'l21: loop {
								'b26: {
									v135 = any(&v129);
									if v135 {
										v143 = clt_r(v130, v126);
										v144 = and_r(v129, v143);
										v145 = any(&v144);
										if v145 {
											v148 = (words2(v130)[first(&v144)] as u32);
											v149 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v144, a0, v148);
											v151 = lda_u32(add64(v149, splat64(0u64 as u64)), v144);
											v153 = lda_u32(add64(v149, splat64(4u64 as u64)), v144);
											v154 = ceq_r(v153, splat(2u32 as u32));
											v157 = orr_r(v154, ceq_r(v153, splat(3u32 as u32)));
											v158 = and_r(v144, v157);
											v159 = bic_r(v144, v157);
											v162 = bsl_r(v158, and_r(cge_r(v151, a2), splat(1)), v131);
											v163 = ceq_r(v153, splat(0u32 as u32));
											v167 = bsl_r(v159, and_r(and_r(v163, ceq_r(v151, a2)), splat(1)), v162);
											v168 = cne_r(v167, R([vdupq_n_u32(0); 2]));
											(v171, v172, v173, v174) = (v144, splat(0u32 as u32), v168, v132);
											'l27: loop {
												'b32: {
													v175 = any(&v171);
													if v175 {
														v189 = and_r(clt_r(v172, a2), v173);
														v190 = and_r(v171, v189);
														v191 = any(&v190);
														if v191 {
															v194 = add64(v149, splat64(8u64 as u64));
															v198 = lda_u16(add64(v194, cat_w(mul_r(splat(2u32 as u32), v172), R([vdupq_n_u32(0); 2]))), v190);
															v200 = bsl_r(v190, v198, v174);
															v207 = bsl_r(v190, ceq_r(v200, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v172), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v173);
															v208 = bic_r(v190, v133);
															v209 = any(&v208);
															if v209 {
																v213 = bsl_r(v208, add_r(v172, splat(1u32 as u32)), v172);
																(v171, v172, v173, v174) = (v208, v213, v207, v200);
																continue 'l27;
															} else {
																(v177, v178) = (v207, v200);
																break 'b32;
															}
														} else {
															(v177, v178) = (v173, v174);
															break 'b32;
														}
													} else {
														(v177, v178) = (v173, v174);
														break 'b32;
													}
												}
												v179 = bic_r(v144, v133);
												v180 = v177;
												v181 = and_r(v179, v180);
												v182 = bsl_r(v181, splat(if true { u32::MAX } else { 0 }), v134);
												v183 = orr_r(v133, v181);
												v184 = bic_r(v144, v183);
												v185 = any(&v184);
												if v185 {
													v217 = bsl_r(v184, add_r(v130, splat(1u32 as u32)), v130);
													(v129, v130, v131, v132, v133, v134) = (v184, v217, v167, v178, v183, v182);
													continue 'l21;
												} else {
													(v137, v138) = (v183, v182);
													break 'b26;
												}
											}
										} else {
											(v137, v138) = (v133, v134);
											break 'b26;
										}
									} else {
										(v137, v138) = (v133, v134);
										break 'b26;
									}
								}
								v139 = bic_r(v116, v137);
								v140 = bsl_r(v139, splat(if false { u32::MAX } else { 0 }), v138);
								v37 = v140;
								break 'b5;
							}
						} else {
							v37 = v114;
							break 'b5;
						}
					} else {
						v37 = v52;
						break 'b5;
					}
				}
			} else {
				v37 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v35 = ib75fbf010db0f2bb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v23, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `merge_passes_inner`, called.
pub(super) unsafe fn i9d372640f79fa543(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: u32;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 55808);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words2(v55)[first(&v59)] as u32);
				v65 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
				v154 = lda_u32(v132, v120);
				v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v154);
				v156 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v157 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v158 = fla(cx.fp as u64 + 33808, 64);
				v159 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
				v160 = fla(cx.fp as u64 + 33812, 64);
				v161 = ld_u32(((cx.fp as u64 + 33812)) as *const u8, iota(0), 64);
				v162 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v163 = (((cx.fp as u64 + 33808).wrapping_add(first(&v120) as u64 * 64)) as *const u32).read_unaligned();
				i3575b0f02b699e73(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v123, v156, 12u32, v157, v163, v161, v162, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		id8e63f193e72d33a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_head_col`, called.
pub(super) unsafe fn i9d5a5528e0a34e61(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v13: R<2>;
	let mut v17: i64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	'b3: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = 0i64;
		v20 = a6.wrapping_add(324u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a7), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a1, v28);
		v31 = cne_r(v29, splat(0u32 as u32));
		v32 = and_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla(cx.fp as u64 + 9216, 280);
			iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, a0, a1, a4, a6, a7, a5);
			v37 = fla(cx.fp as u64 + 47104, 280);
			cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 47104), iota(0), 280), &v32, 280);
			v43 = i7b2a7756b65fad08(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, v35, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v46, v47) = (v32, v43);
			break 'b3;
		} else {
			(v46, v47) = (v13, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b6: {
		v48 = bic_r(v1, v46);
		v49 = any(&v48);
		if v49 {
			v51 = (((v20 as u64)) as *const u32).read_unaligned();
			v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v51 as u32), a7), splat(1u32 as u32))));
			v58 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v48, v55), 1);
			v59 = fla(cx.fp as u64 + 18432, 168);
			v60 = fla(cx.fp as u64 + 23808, 168);
			i85579f9cc6cc950d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, a0, a2, v58, a3);
			v62 = fla(cx.fp as u64 + 41472, 168);
			cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 41472), iota(0), 168), &v48, 168);
			cpy(at((cx.fp as u64 + 18432), iota(0), 168), at((cx.fp as u64 + 23808), iota(0), 168), &v48, 168);
			v68 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v58), splat(0u32 as u32))));
			v71 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v48, v68), 1);
			v72 = v71;
			v77 = i127e7f28ea9ded6d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, splat64(a1 as u64), v59, v72, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v78 = bsl_w(v48, v77, v47);
			v81 = v78;
			break 'b6;
		} else {
			v81 = v47;
			break 'b6;
		}
	}
	return v81;
}

/// `fx_of`, called.
pub(super) unsafe fn i9d5e398d9abab200(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32, a4: u32, a5: u32) {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	v3 = k;
	v10 = fla(cx.fp as u64 + 1536, 48);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64 + 1536)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v12 = fla(cx.fp as u64 + 1544, 48);
	{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 1544)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 1552, 48);
	{ let i = words2(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64 + 1552)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 1560, 48);
	{ let i = words2(iota(0)); stj_u32(v3, splat(a3 as u32), |j| (((cx.fp as u64 + 1560)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 1564, 48);
	{ let i = words2(iota(0)); stj_u32(v3, splat(a4 as u32), |j| (((cx.fp as u64 + 1564)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 1568, 48);
	v22 = lda_u32(add64(a1, splat64(352u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u32(v3, v22, |j| (((cx.fp as u64 + 1568)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1572, 48);
	v26 = lda_u32(add64(a1, splat64(364u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u32(v3, v26, |j| (((cx.fp as u64 + 1572)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 1576, 48);
	v30 = lda_u32(add64(a1, splat64(368u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u32(v3, v30, |j| (((cx.fp as u64 + 1576)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 1580, 48);
	{ let i = words2(iota(0)); stj_u32(v3, splat(a5 as u32), |j| (((cx.fp as u64 + 1580)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 3072, 48);
	cpy(at((cx.fp as u64 + 3072), iota(0), 48), at((cx.fp as u64 + 1536), iota(0), 48), &v3, 48);
	return ;
}

/// `member_serves`, called.
pub(super) unsafe fn i9d66fc07fae4d20e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	'b5: {
		v3 = k;
		v12 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v13 = (((a0 as u64)) as *const u64).read_unaligned();
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if v12 {
					v27 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32))));
					v30 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v17, v27), 1);
					v32 = and_r(ne64(v30, splat64(0u64 as u64)), splat(1));
					v37 = v32;
					break 'b6;
				} else {
					v34 = ib75fbf010db0f2bb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v17, a0, a1, a2);
					v35 = and_r(v34, splat(1));
					v37 = v35;
					break 'b6;
				}
			}
			v39 = bsl_r(v17, cne_r(v37, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v22 = v39;
			break 'b5;
		} else {
			v22 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v22;
}

/// `order_passes_items_n`, called.
pub(super) unsafe fn i9d6f19bbe4867fb4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v6 = fla(cx.fp as u64 + 7424, 144);
		v7 = fla(cx.fp as u64 + 12032, 144);
		i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = fla(cx.fp as u64 + 31744, 144);
		cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
		cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = fla(cx.fp as u64 + 7560, 144);
		v16 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 7552, 144);
			v22 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
			v23 = fla(cx.fp as u64 + 7532, 144);
			v24 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v27 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v18, v22), 1);
			v29 = clt_r(v27, v24);
			v30 = bic_r(v18, v29);
			v32 = bsl_r(v18, bsl_r(v30, splat(0u32 as u32), v24), splat(0u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn i9d79d9ced9b3a06e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
	let mut v53: bool;
	let mut v62: i32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v143: u32;
	let mut v144: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v160: bool;
	let mut v172: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v266: bool;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v268: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v231: bool;
	let mut v289: bool;
	let mut v534: u64;
	let mut v535: u64;
	let mut v233: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v249: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<4>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v372: R<2>;
	let mut v360: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v531: R<2>;
	let mut v385: R<2>;
	let mut v389: R<2>;
	let mut v390: R<4>;
	let mut v391: u32;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: u32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<4>;
	let mut v417: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<4>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<4>;
	let mut v522: u32;
	let mut v466: R<2>;
	let mut v472: R<2>;
	let mut v470: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v519: R<2>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v494: R<2>;
	let mut v500: bool;
	let mut v504: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v516: R<4>;
	v10 = k;
	v40 = 0u32;
	v53 = false;
	v62 = 0i32;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (cx.fp as u64 + 7936);
	v69 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v71 = (cx.fp as u64 + 41472);
	{ let f = [(v71 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v69 as u64) as *mut u8, 176); }
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v68 as u64) as *mut u8, 176); }
	v74 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v78 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v66) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v96 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(8u32) as u32), a28);
			v101 = (((v92.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v96, splat(v101 as u32));
			v103 = v102;
			v104 = bic_r(v10, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v108 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v109 = (v108 != 0u32);
					if v109 {
						v124 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v122 = bsl_r(v104, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
						v124 = v122;
						break 'b8;
					}
				}
				v125 = bsl_r(v104, v124, v102);
				v112 = v125;
				break 'b7;
			} else {
				v112 = v102;
				break 'b7;
			}
		}
		v113 = v112;
		v114 = and_r(v10, v113);
		v115 = bic_r(v10, v114);
		v116 = any(&v115);
		if v116 {
			'b15: {
				v128 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v115, v68, v128);
				v131 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v115, v68, v131);
				v134 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (v136 == 4u32);
				if v139 {
					v143 = (((v132.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
					v144 = (v143 == 0u32);
					v145 = splat(if v144 { u32::MAX } else { 0 });
					v146 = bic_r(v115, v145);
					v148 = (((base_on(&v146, (v132.wrapping_add(356u64) as u64)) as u64)) as *const u32).read_unaligned();
					v151 = splat(if ((v144 | ((v148 != 0u32)))) { u32::MAX } else { 0 });
					v152 = and_r(v115, v151);
					v153 = orr_r(v114, v152);
					v154 = bic_r(v115, v153);
					v155 = any(&v154);
					if v155 {
						v163 = (((v132.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v165 = (((v132.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
						(v168, v169, v170, v171) = (v154, splat(0u32 as u32), splat(v40 as u32), splat(v40 as u32));
						'l16: loop {
							v172 = any(&v168);
							if v172 {
								v175 = clt_r(v169, splat(v138 as u32));
								v176 = and_r(v168, v175);
								v177 = any(&v176);
								if v177 {
									'b31: {
										v180 = mul_r(splat(8u32 as u32), v169);
										v183 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v180, splat(5u32 as u32))));
										v185 = add64(splat64(v132 as u64), cat_w(v183, R([vdupq_n_u32(0); 2])));
										v186 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v176, v183), 1);
										v189 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v180, splat(2u32 as u32))));
										v192 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v176, v189), 1);
										v193 = cne_r(v192, splat(0u32 as u32));
										v194 = (v163 == 1u32);
										v196 = and_r(splat(if v194 { u32::MAX } else { 0 }), ceq_r(v186, splat(1u32 as u32)));
										v197 = v196;
										v198 = and_r(v176, v197);
										v201 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v180, splat(4u32 as u32))));
										v204 = ld_u32(base_on(&v198, 0u64.wrapping_add((v132 as u64))), ix_on(v198, v201), 1);
										v207 = and_r(v196, ceq_r(v204, splat(v165 as u32)));
										v208 = and_r(v176, v207);
										v209 = bic_r(v176, v207);
										v210 = any(&v208);
										if v210 {
											v214 = ceq_r(v193, R([vdupq_n_u32(0); 2]));
											v215 = and_r(v208, v214);
											v216 = bic_r(v208, v214);
											v217 = bsl_r(v215, splat(5u32 as u32), v170);
											v220 = cle_r(sub_r(splat(4294967295u32 as u32), v192), splat(v165 as u32));
											v221 = and_r(v216, v220);
											v222 = bic_r(v216, v220);
											v224 = bsl_r(v222, splat(7u32 as u32), bsl_r(v221, splat(2u32 as u32), v171));
											v225 = bsl_r(v216, v224, v217);
											{ let i = words2(v183); stj_u32(v208, v225, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(v229, v230) = (v225, v224);
											break 'b31;
										} else {
											(v229, v230) = (v170, v171);
											break 'b31;
										}
									}
									'b41: {
										v231 = any(&v209);
										if v231 {
											v233 = (v163 == 2u32);
											v237 = and_r(and_r(splat(if v233 { u32::MAX } else { 0 }), ceq_r(v186, splat(3u32 as u32))), v193);
											v238 = and_r(v209, v237);
											v239 = any(&v238);
											if v239 {
												{ let i = words2(v183); stj_u32(v238, splat(6u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b41;
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									}
									v242 = bic_r(v176, v153);
									v243 = any(&v242);
									if v243 {
										v249 = bsl_r(v242, add_r(v169, splat(1u32 as u32)), v169);
										(v168, v169, v170, v171) = (v242, v249, v229, v230);
										continue 'l16;
									} else {
										(v158, v159) = (v154, v153);
										break 'b15;
									}
								} else {
									(v158, v159) = (v154, v153);
									break 'b15;
								}
							} else {
								(v158, v159) = (v154, v153);
								break 'b15;
							}
						}
					} else {
						(v158, v159) = (v154, v153);
						break 'b15;
					}
				} else {
					(v158, v159) = (v115, v114);
					break 'b15;
				}
			}
			v160 = any(&v158);
			if v160 {
				(v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v158, splat(0u32 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(if v53 { u32::MAX } else { 0 }), splat(v62 as u32), splat64(0u64 as u64));
				'l21: loop {
					'b30: {
						v266 = any(&v254);
						if v266 {
							v273 = clt_r(v255, splat(8u32 as u32));
							v274 = and_r(v254, v273);
							v275 = any(&v274);
							if v275 {
								(v280, v281, v282, v283, v284, v285, v286, v287, v288) = (v274, splat(0u32 as u32), v256, v257, v258, v259, splat(0u32 as u32), v260, splat(0u32 as u32));
								'l32: loop {
									'b44: {
										v289 = any(&v280);
										if v289 {
											v302 = clt_r(v281, splat(v138 as u32));
											v303 = and_r(v280, v302);
											v304 = any(&v303);
											if v304 {
												'b51: {
													v307 = ie97f9722926eef59(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v303, splat64(v129 as u64), splat64(v132 as u64), v281, v134, v136);
													v309 = cne_r(v307, v255);
													v310 = and_r(v303, v309);
													v311 = bic_r(v303, v310);
													v312 = bic_r(v311, v159);
													v313 = any(&v312);
													if v313 {
														v319 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v281), splat(5u32 as u32))));
														v322 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v312, v319), 1);
														v324 = bsl_r(v312, cne_r(v322, splat(6u32 as u32)), v282);
														v325 = v324;
														v326 = and_r(v312, v325);
														v327 = bic_r(v312, v325);
														v329 = bsl_r(v327, splat(0u32 as u32), bsl_r(v326, splat(1u32 as u32), v283));
														v330 = ceq_r(v322, splat(6u32 as u32));
														v332 = orr_r(v330, ceq_r(v322, splat(7u32 as u32)));
														v333 = bsl_r(v312, v332, v284);
														v334 = v333;
														v335 = and_r(v312, v334);
														v336 = bic_r(v312, v334);
														v338 = bsl_r(v336, splat(0u32 as u32), bsl_r(v335, splat(1u32 as u32), v285));
														v341 = bsl_r(v312, add_r(v286, add_r(v329, v338)), v286);
														v342 = bsl_r(v312, v332, v287);
														v343 = v342;
														v344 = and_r(v312, v343);
														v346 = bsl_r(v344, add_r(v288, splat(1u32 as u32)), v288);
														(v349, v350, v351, v352, v353, v354, v355) = (v324, v329, v333, v338, v341, v342, v346);
														break 'b51;
													} else {
														(v349, v350, v351, v352, v353, v354, v355) = (v282, v283, v284, v285, v286, v287, v288);
														break 'b51;
													}
												}
												v356 = bic_r(v303, v159);
												v357 = any(&v356);
												if v357 {
													v360 = bsl_r(v356, add_r(v281, splat(1u32 as u32)), v281);
													(v280, v281, v282, v283, v284, v285, v286, v287, v288) = (v356, v360, v349, v350, v351, v352, v353, v354, v355);
													continue 'l32;
												} else {
													(v291, v292, v293, v294, v295, v296, v297) = (v355, v353, v349, v350, v351, v352, v354);
													break 'b44;
												}
											} else {
												(v291, v292, v293, v294, v295, v296, v297) = (v288, v286, v282, v283, v284, v285, v287);
												break 'b44;
											}
										} else {
											(v291, v292, v293, v294, v295, v296, v297) = (v288, v286, v282, v283, v284, v285, v287);
											break 'b44;
										}
									}
									'b54: {
										v298 = bic_r(v274, v159);
										v299 = any(&v298);
										if v299 {
											'b57: {
												if v139 {
													v372 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), v255));
													{ let i = words2(v372); stj_u32(v298, v291, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											v379 = ceq_r(v292, splat(0u32 as u32));
											v380 = and_r(v298, v379);
											v381 = bic_r(v298, v380);
											v382 = bic_r(v381, v159);
											v383 = any(&v382);
											if v383 {
												v385 = add_r(splat(2u32 as u32), v255);
												v389 = ld_u32((0u64.wrapping_add((v82 as u64))) as *const u8, ix_on(v382, v385), 4);
												v390 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v382, v68, v389);
												v391 = (words2(v292)[first(&v382)] as u32);
												v392 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v382, v390, v391);
												v394 = ceq_r(v392, splat(4294967295u32 as u32));
												v395 = and_r(v382, v394);
												v396 = bic_r(v382, v394);
												v398 = bsl_r(v396, v392, bsl_r(v395, splat(268435455u32 as u32), v261));
												if v383 {
													(v401, v402, v403, v404, v405, v406) = (v262, v263, 0u32, v264, v398, v265);
													'l64: loop {
														(v410, v411, v412, v413, v414, v415, v416) = (v382, splat(0u32 as u32), v401, v402, v404, v405, v406);
														'l65: loop {
															'b70: {
																v417 = any(&v410);
																if v417 {
																	v426 = clt_r(v411, splat(v138 as u32));
																	v427 = and_r(v410, v426);
																	v428 = any(&v427);
																	if v428 {
																		'b77: {
																			v431 = ie97f9722926eef59(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v427, splat64(v129 as u64), splat64(v132 as u64), v411, v134, v136);
																			v433 = cne_r(v431, v255);
																			v434 = and_r(v427, v433);
																			v435 = bic_r(v427, v434);
																			v436 = bic_r(v435, v159);
																			v437 = any(&v436);
																			if v437 {
																				'b80: {
																					v440 = mul_r(splat(8u32 as u32), v411);
																					v443 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
																					v446 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v436, v443), 1);
																					v448 = bsl_r(v436, cne_r(v446, splat(6u32 as u32)), v412);
																					v449 = ceq_r(v446, splat(6u32 as u32));
																					v452 = bsl_r(v436, orr_r(v449, ceq_r(v446, splat(7u32 as u32))), v413);
																					v453 = (v403 != 0u32);
																					if v453 {
																						v466 = bsl_r(v436, and_r(ceq_r(v452, R([vdupq_n_u32(0); 2])), splat(1)), v414);
																						v472 = v466;
																						break 'b80;
																					} else {
																						v470 = bsl_r(v436, and_r(ceq_r(v448, R([vdupq_n_u32(0); 2])), splat(1)), v414);
																						v472 = v470;
																						break 'b80;
																					}
																				}
																				v474 = cne_r(v472, R([vdupq_n_u32(0); 2]));
																				v475 = and_r(v436, v474);
																				v476 = orr_r(v434, v475);
																				v477 = bic_r(v436, v476);
																				v478 = bic_r(v477, v159);
																				v479 = any(&v478);
																				if v479 {
																					'b89: {
																						if v453 {
																							v483 = bsl_r(v478, v448, splat(if v453 { u32::MAX } else { 0 }));
																							v486 = v483;
																							break 'b89;
																						} else {
																							v486 = splat(if v453 { u32::MAX } else { 0 });
																							break 'b89;
																						}
																					}
																					'b92: {
																						v487 = v486;
																						v488 = and_r(v478, v487);
																						v489 = bic_r(v478, v487);
																						v490 = any(&v488);
																						if v490 {
																							v494 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
																							{ let i = words2(v494); stj_u32(v488, v415, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							break 'b92;
																						} else {
																							break 'b92;
																						}
																					}
																					'b95: {
																						v500 = any(&v489);
																						if v500 {
																							v504 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
																							{ let i = words2(v504); stj_u32(v489, v415, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							break 'b95;
																						} else {
																							break 'b95;
																						}
																					}
																					v511 = cne_r(v415, splat(268435455u32 as u32));
																					v512 = and_r(v478, v511);
																					v514 = bsl_r(v512, add_r(v415, splat(1u32 as u32)), v415);
																					v516 = bsl_w(v512, add64(v416, splat64(1u64 as u64)), v416);
																					(v456, v457, v458, v459, v460) = (v448, v452, v472, v514, v516);
																					break 'b77;
																				} else {
																					(v456, v457, v458, v459, v460) = (v448, v452, v472, v415, v416);
																					break 'b77;
																				}
																			} else {
																				(v456, v457, v458, v459, v460) = (v412, v413, v414, v415, v416);
																				break 'b77;
																			}
																		}
																		v461 = bic_r(v427, v159);
																		v462 = any(&v461);
																		if v462 {
																			v519 = bsl_r(v461, add_r(v411, splat(1u32 as u32)), v411);
																			(v410, v411, v412, v413, v414, v415, v416) = (v461, v519, v456, v457, v458, v459, v460);
																			continue 'l65;
																		} else {
																			(v419, v420, v421, v422, v423) = (v456, v457, v458, v459, v460);
																			break 'b70;
																		}
																	} else {
																		(v419, v420, v421, v422, v423) = (v412, v413, v414, v415, v416);
																		break 'b70;
																	}
																} else {
																	(v419, v420, v421, v422, v423) = (v412, v413, v414, v415, v416);
																	break 'b70;
																}
															}
															if v383 {
																v522 = v403.wrapping_add(1u32);
																if v383 {
																	if ((v522 < 2u32)) {
																		(v401, v402, v403, v404, v405, v406) = (v419, v420, v522, v421, v422, v423);
																		continue 'l64;
																	} else {
																		(v365, v366, v367, v368, v369) = (v398, v419, v420, v421, v423);
																		break 'b54;
																	}
																} else {
																	(v365, v366, v367, v368, v369) = (v398, v419, v420, v421, v423);
																	break 'b54;
																}
															} else {
																(v365, v366, v367, v368, v369) = (v398, v419, v420, v421, v423);
																break 'b54;
															}
														}
													}
												} else {
													(v365, v366, v367, v368, v369) = (v398, v262, v263, v264, v265);
													break 'b54;
												}
											} else {
												(v365, v366, v367, v368, v369) = (v261, v262, v263, v264, v265);
												break 'b54;
											}
										} else {
											(v365, v366, v367, v368, v369) = (v261, v262, v263, v264, v265);
											break 'b54;
										}
									}
									if v299 {
										v531 = bsl_r(v298, add_r(v255, splat(1u32 as u32)), v255);
										(v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v298, v531, v293, v294, v295, v296, v297, v365, v366, v367, v368, v369);
										continue 'l21;
									} else {
										v268 = v369;
										break 'b30;
									}
								}
							} else {
								v268 = v265;
								break 'b30;
							}
						} else {
							v268 = v265;
							break 'b30;
						}
					}
					v269 = bic_r(v158, v159);
					v270 = any(&v269);
					if v270 {
						v534 = v132.wrapping_add(344u64);
						v535 = (((v534 as u64)) as *const u64).read_unaligned();
						(((v534 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v535 as u64), v268))[last(&v269)] as u64));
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
	}
}

/// `wave_gate_pick_items`'s chunk of every lane.
pub(super) unsafe fn i9d96b1c5a69a1c8a(cx: Cx) {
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
	i11771ecdd36f6ec2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_line`, called.
pub(super) unsafe fn i9d981886e8c00a81(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v16: R<2>;
	let mut v18: u32;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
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
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<4>;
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
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v205: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v332: bool;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v334: R<2>;
	let mut v250: u32;
	let mut v360: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v251: bool;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v379: R<2>;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	v8 = k;
	v16 = R([vdupq_n_u32(0); 2]);
	v18 = 0u32;
	v41 = (l64(a0)[first(&v8)] as u64);
	v43 = eq64(a0, splat64(v41 as u64));
	v44 = bic_r(v8, v43);
	v45 = (l64(a1)[first(&v8)] as u64);
	v47 = eq64(a1, splat64(v45 as u64));
	v48 = bic_r(v8, v47);
	v49 = orr_r(v44, v48);
	v50 = (l64(a2)[first(&v8)] as u64);
	v52 = eq64(a2, splat64(v50 as u64));
	v53 = bic_r(v8, v52);
	v54 = orr_r(v49, v53);
	v55 = (l64(a3)[first(&v8)] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v8, v57);
	v59 = orr_r(v54, v58);
	v60 = (l64(a4)[first(&v8)] as u64);
	v62 = eq64(a4, splat64(v60 as u64));
	v63 = bic_r(v8, v62);
	v64 = orr_r(v59, v63);
	v65 = any(&v64);
	if v65 {
		'b5: {
			v68 = lda_u32(add64(a1, splat64(488u64 as u64)), v8);
			v73 = lda_u32(add64(a1, cat_w(add_r(v68, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v8);
			v75 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
			v79 = lda_u32(add64(a1, cat_w(add_r(v73, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v83 = lda_u32(add64(a1, cat_w(add_r(v73, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v87 = lda_u32(add64(a1, cat_w(add_r(v73, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v91 = lda_u32(add64(a1, cat_w(add_r(v73, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v94 = add64(a2, cat_w(add_r(v75, splat(416u32 as u32)), R([vdupq_n_u32(0); 2])));
			v95 = lda_u32(v94, v8);
			sta_u32(v94, v8, splat(0u32 as u32));
			v97 = ceq_r(v83, splat(0u32 as u32));
			v98 = v97;
			v99 = bic_r(v8, v98);
			v105 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v87)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
			v108 = orr_r(v97, cne_r(v105, splat(0u32 as u32)));
			v109 = and_r(v8, v108);
			v110 = any(&v109);
			if v110 {
				sta_u32(add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v109, splat(0u32 as u32));
				v120 = v109;
				break 'b5;
			} else {
				v120 = v16;
				break 'b5;
			}
		}
		v121 = bic_r(v8, v120);
		v122 = any(&v121);
		if v122 {
			'b10: {
				v124 = fla(cx.fp as u64 + 10240, 64);
				v125 = fla(cx.fp as u64 + 12288, 64);
				v126 = (l64(a0)[first(&v121)] as u64);
				v128 = eq64(a0, splat64(v126 as u64));
				v129 = bic_r(v121, v128);
				v130 = (l64(a1)[first(&v121)] as u64);
				v132 = eq64(a1, splat64(v130 as u64));
				v133 = bic_r(v121, v132);
				v134 = orr_r(v129, v133);
				v135 = (l64(a3)[first(&v121)] as u64);
				v137 = eq64(a3, splat64(v135 as u64));
				v138 = bic_r(v121, v137);
				v139 = orr_r(v134, v138);
				v140 = (l64(a2)[first(&v121)] as u64);
				v142 = eq64(a2, splat64(v140 as u64));
				v143 = bic_r(v121, v142);
				v144 = orr_r(v139, v143);
				v145 = any(&v144);
				if v145 {
					i9c9fcaf81e5b104f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a1, a3, a2, a5, v73);
					v149 = fla(cx.fp as u64 + 31232, 64);
					cpy(at((cx.fp as u64 + 12288), iota(0), 64), at((cx.fp as u64 + 31232), iota(0), 64), &v121, 64);
					break 'b10;
				} else {
					ia7ea4818c84da078(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, v126, v130, v135, v140, a5, v73);
					v153 = fla(cx.fp as u64 + 31232, 64);
					cpy(at((cx.fp as u64 + 12288), iota(0), 64), at((cx.fp as u64 + 31232), iota(0), 64), &v121, 64);
					break 'b10;
				}
			}
			'b13: {
				cpy(at((cx.fp as u64 + 10240), iota(0), 64), at((cx.fp as u64 + 12288), iota(0), 64), &v121, 64);
				v158 = ceq_r(v79, splat(4294967295u32 as u32));
				v159 = bic_r(v121, v158);
				v162 = bsl_w(v159, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v79, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
				v166 = lda_u32(add64(a2, cat_w(add_r(v75, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
				v167 = cat_w(v166, R([vdupq_n_u32(0); 2]));
				v169 = eq64(v167, splat64(0u64 as u64));
				v170 = and_r(v121, v169);
				v171 = bsl_w(v170, splat64(1u64 as u64), v167);
				v172 = fla(cx.fp as u64 + 14848, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v174 = fla(cx.fp as u64 + 15104, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v176 = fla(cx.fp as u64 + 15360, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v178 = fla(cx.fp as u64 + 15616, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v180 = fla(cx.fp as u64 + 16128, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v182 = fla(cx.fp as u64 + 16384, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v184 = fla(cx.fp as u64 + 16640, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v186 = fla(cx.fp as u64 + 16896, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v188 = fla(cx.fp as u64 + 17152, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v190 = fla(cx.fp as u64 + 17408, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v192 = fla(cx.fp as u64 + 17664, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v194 = fla(cx.fp as u64 + 17920, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if ((a6 != 0u64)) {
					ia5d9fc0d3bf74d45(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a2, v75, a6, a5);
					v205 = splat(4u32 as u32);
					break 'b13;
				} else {
					'b17: {
						v200 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, v124, v162, splat(0u32 as u32), v174, v188, a2, false, v182);
						v201 = v200;
						v202 = and_r(v121, v201);
						v203 = any(&v202);
						if v203 {
							v233 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v202, a0, v124, v162, splat(1u32 as u32), v176, v190, a2, false, v184);
							v234 = bsl_r(v202, v233, v200);
							v237 = v234;
							break 'b17;
						} else {
							v237 = v200;
							break 'b17;
						}
					}
					'b25: {
						v238 = ceq_r(v200, R([vdupq_n_u32(0); 2]));
						v241 = orr_r(v238, ceq_r(v237, R([vdupq_n_u32(0); 2])));
						v242 = and_r(v121, v241);
						v243 = bic_r(v121, v241);
						v244 = any(&v242);
						if v244 {
							i5c0f648ba45e0263(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v242, a2, v75);
							{ let i = words2(iota(0)); stj_u64(v242, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v250 = 3u32;
							break 'b25;
						} else {
							v250 = v18;
							break 'b25;
						}
					}
					v251 = any(&v243);
					if v251 {
						'b35: {
							v253 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(4 * r))));
							v254 = ld64n((cx.fp as u64 + 15360) as u64);
							v255 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(4 * r))));
							v256 = ld64n((cx.fp as u64 + 15104) as u64);
							v257 = clt_r(v253, v255);
							v258 = ceq_r(v253, v255);
							v262 = orr_r(v257, and_r(v258, lt64(v254, v256)));
							v263 = bic_r(v243, v262);
							v264 = bsl_r(v263, splat(0u32 as u32), splat(1u32 as u32));
							v265 = and_r(v243, v262);
							v266 = ld64n((cx.fp as u64 + 15360) as u64);
							v267 = ld64n((cx.fp as u64 + 15104) as u64);
							v268 = bsl_w(v263, v267, v266);
							v269 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(4 * r))));
							v270 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(4 * r))));
							v271 = bsl_r(v263, v270, v269);
							v273 = bsl_r(v243, bsl_r(v263, splat(1u32 as u32), splat(2u32 as u32)), splat(v250 as u32));
							v274 = ceq_r(v95, splat(2u32 as u32));
							v275 = v274;
							v276 = bic_r(v243, v275);
							v277 = any(&v276);
							if v277 {
								v280 = ld64n((cx.fp as u64 + 15360) as u64);
								v282 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v276, shr64(v280, (16u64 as u32) % 64), v171);
								v284 = bsl_r(v276, ge64(v282, splat64(250u64 as u64)), v274);
								v287 = v284;
								break 'b35;
							} else {
								v287 = v274;
								break 'b35;
							}
						}
						'b38: {
							v288 = v287;
							v289 = and_r(v243, v288);
							v290 = any(&v289);
							if v290 {
								v294 = i937274700004d0bb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v289, a0, v124, v162, a4, add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), a2);
								v295 = bsl_r(v289, v294, v287);
								v298 = v295;
								break 'b38;
							} else {
								v298 = v287;
								break 'b38;
							}
						}
						'b41: {
							v299 = v298;
							v300 = and_r(v243, v299);
							v301 = any(&v300);
							if v301 {
								v303 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v300, a0, v124, v162, splat(2u32 as u32), v178, v192, a2, false, v186);
								v304 = bsl_r(v300, v303, v298);
								v307 = v304;
								break 'b41;
							} else {
								v307 = v298;
								break 'b41;
							}
						}
						'b44: {
							v308 = v307;
							v309 = and_r(v243, v308);
							v310 = any(&v309);
							if v310 {
								v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17664)) as *const u32).add(4 * r))));
								v313 = ld64n((cx.fp as u64 + 15616) as u64);
								v314 = clt_r(v312, v271);
								v315 = ceq_r(v312, v271);
								v319 = bsl_r(v309, orr_r(v314, and_r(v315, lt64(v313, v268))), v307);
								v322 = v319;
								break 'b44;
							} else {
								v322 = v307;
								break 'b44;
							}
						}
						v323 = v322;
						v324 = and_r(v243, v323);
						v325 = bsl_r(v324, splat(2u32 as u32), v264);
						v326 = bsl_r(v324, splat(5u32 as u32), v273);
						v327 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v243, a0, v124, v162, v325, v172, v194, a2, true, v180);
						v205 = v326;
						break 'b13;
					} else {
						v205 = splat(v250 as u32);
						break 'b13;
					}
				}
			}
			v208 = add64(a2, cat_w(add_r(v75, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
			v209 = ld64n((cx.fp as u64 + 14848) as u64);
			sta_u64(v208, v121, shr64(v209, (16u64 as u32) % 64));
			v214 = add64(a2, cat_w(add_r(v75, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v215 = ld64n((cx.fp as u64 + 15104) as u64);
			sta_u64(v214, v121, shr64(v215, (16u64 as u32) % 64));
			v220 = add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u32(v220, v121, v205);
			v224 = add64(a2, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
			v225 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 16128)) as *const u32).add(4 * r))));
			sta_u32(v224, v121, v225);
			v229 = add64(a1, cat_w(add_r(v73, splat(44u32 as u32)), R([vdupq_n_u32(0); 2])));
			v230 = lda_u32(v229, v121);
			v231 = add_r(v73, splat(48u32 as u32));
			(v329, v330, v331) = (v121, splat(0u32 as u32), v231);
			'l16: loop {
				'b24: {
					v332 = any(&v329);
					if v332 {
						v350 = lda_u32(add64(a1, cat_w(add_r(v73, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v329);
						v352 = clt_r(v330, v350);
						v353 = and_r(v329, v352);
						v354 = any(&v353);
						if v354 {
							v360 = lda_u32(add64(a1, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v353);
							v365 = bsl_r(v353, add_r(v331, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v360)))), v331);
							v366 = bic_r(v353, v120);
							v367 = any(&v366);
							if v367 {
								v371 = bsl_r(v366, add_r(v330, splat(1u32 as u32)), v330);
								(v329, v330, v331) = (v366, v371, v365);
								continue 'l16;
							} else {
								v334 = v365;
								break 'b24;
							}
						} else {
							v334 = v331;
							break 'b24;
						}
					} else {
						v334 = v331;
						break 'b24;
					}
				}
				'b32: {
					v337 = add64(a1, cat_w(add_r(v334, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
					v338 = lda_u32(v337, v121);
					v339 = and_r(v338, splat(16777216u32 as u32));
					v340 = add_r(v75, splat(24u32 as u32));
					v341 = i3302e50d4259a716(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a1, v87, v91, v73, a2, v340, true);
					v343 = cne_r(v341, splat(0u32 as u32));
					v344 = and_r(v121, v343);
					v345 = any(&v344);
					if v345 {
						v374 = i3302e50d4259a716(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v344, a0, a1, v87, v91, v73, a2, v340, false);
						sta_u32(v220, v344, splat(3u32 as u32));
						break 'b32;
					} else {
						break 'b32;
					}
				}
				sta_u32(v229, v121, v230);
				v379 = lda_u32(v337, v121);
				sta_u32(v337, v121, orr_r(v379, v339));
				return ;
			}
		} else {
			return ;
		}
	} else {
		i669331cbeeaca045(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v41, v45, v50, v55, v60, a5, a6);
		return ;
	}
}

/// `anti_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i9dcc1913f021351f(cx: Cx) {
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
	i38d900184eb5d166(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

