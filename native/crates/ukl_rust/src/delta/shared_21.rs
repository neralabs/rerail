//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_join_write_items_inner`, called.
pub(super) unsafe fn i30e33613819e2ab0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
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
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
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
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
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
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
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
						v151 = (words2(v150)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i30e70c6890259ad1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: R<4>;
	let mut v80: R<4>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v89: u32;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v107: R<4>;
	let mut v99: R<4>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v121: R<4>;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: R<4>;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v179: R<4>;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = i89f6d1db711224bf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1.wrapping_add(((((v61 as u32)) & v37))) as u32), splat(v55 as u32));
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1 as u32), splat(a2 as u32), splat(a3 as u32));
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
						v85 = cat_w(v84, R([vdupq_n_u32(0); 2]));
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = sx64(v84);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v179 = bsl_w(v4, orr_r(splat64((((v175 as u64)).wrapping_shl(32u64 as u32)) as u64), v85), splat64(0u64 as u64));
											v121 = v179;
											break 'b15;
										} else {
											v121 = splat64(0u64 as u64);
											break 'b15;
										}
									}
								}
							}
							v122 = bsl_w(v4, v121, splat64(0u64 as u64));
							v107 = v122;
							break 'b12;
						}
					}
					v108 = bsl_w(v4, v107, splat64(0u64 as u64));
					v98 = v108;
					break 'b11;
				} else {
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
					v98 = v96;
					break 'b11;
				}
			}
			v99 = bsl_w(v4, v98, splat64(0u64 as u64));
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `text_len`, called.
pub(super) unsafe fn i30e9bbbb00056023(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = fla(cx.fp as u64 + 768, 4);
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
			{ let i = words2(iota(0)); stj_u32(v0, v14, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v21, v22, v23) = (v0, splat(v4 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = fla(cx.fp as u64 + 1024, 4);
					v27 = ifdf8edc913ba02d7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v21, a0, v12, v26);
					v28 = bsl_r(v21, v27, v22);
					v29 = cne_r(v27, splat(0u32 as u32));
					v32 = and_r(v29, cne_r(v28, splat(4294967295u32 as u32)));
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v38 = bsl_r(v33, add_r(v23, v28), v23);
						(v21, v22, v23) = (v33, v28, v38);
						continue 'l3;
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = icb58f30e32b12706(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `wv_held_at`, called.
pub(super) unsafe fn i31bb1c217058a8c2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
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
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v138: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v140: R<2>;
	let mut v156: R<4>;
	let mut v157: u32;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a1)[first(&v2)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a2)[first(&v2)] as u64);
		v29 = eq64(a2, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a3)[first(&v2)] as u64);
		v34 = eq64(a3, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a4)[first(&v2)] as u64);
		v39 = eq64(a4, splat64(v37 as u64));
		v40 = bic_r(v2, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a5)[first(&v2)] as u64);
		v44 = eq64(a5, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a6)[first(&v2)] as u64);
		v49 = eq64(a6, splat64(v47 as u64));
		v50 = bic_r(v2, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			v57 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v59 = ceq_r(a9, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = bic_r(v2, v60);
			v62 = any(&v61);
			if v62 {
				'b8: {
					v68 = fla(cx.fp as u64 + 9472, 352);
					v69 = fla(cx.fp as u64 + 20736, 352);
					v70 = (l64(a0)[first(&v61)] as u64);
					v72 = eq64(a0, splat64(v70 as u64));
					v73 = bic_r(v61, v72);
					v74 = any(&v73);
					if v74 {
						i07963f1896fde1c1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, a0, a9);
						v78 = fla(cx.fp as u64 + 50688, 352);
						cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 50688), &v61, 352);
						break 'b8;
					} else {
						i8267b0ce0565af18(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v70, a9);
						v82 = fla(cx.fp as u64 + 50688, 352);
						cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 50688), &v61, 352);
						break 'b8;
					}
				}
				'b11: {
					cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 20736), &v61, 352);
					v86 = fla(cx.fp as u64 + 9772, 352);
					v88 = clt_r(v57, splat(2u32 as u32));
					v89 = bic_r(v61, v88);
					{ let i = words2(iota(0)); stj_u32(v61, bsl_r(v89, splat(2u32 as u32), v57), |j| (((cx.fp as u64 + 9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v92 = fla(cx.fp as u64 + 9752, 352);
					{ let i = words2(iota(0)); stj_u64(v61, splat64(16u64 as u64), |j| (((cx.fp as u64 + 9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v95 = cgt_r(v57, splat(0u32 as u32));
					v96 = and_r(v61, v95);
					v97 = any(&v96);
					if v97 {
						v99 = fla(cx.fp as u64 + 9736, 352);
						v100 = i7c8fe15339cea2bc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v96, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
						{ let i = words2(iota(0)); stj_u64(v96, v100, |j| (((cx.fp as u64 + 9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b14: {
					v105 = cgt_r(v57, splat(1u32 as u32));
					v106 = and_r(v61, v105);
					v107 = any(&v106);
					if v107 {
						v109 = fla(cx.fp as u64 + 9744, 352);
						v110 = i7c8fe15339cea2bc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
						{ let i = words2(iota(0)); stj_u64(v106, v110, |j| (((cx.fp as u64 + 9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v114 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v68);
				(v116, v117, v118, v119) = (v61, v114, v60, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v120 = any(&v116);
						if v120 {
							v128 = cne_r(v117, splat(4294967295u32 as u32));
							v129 = and_r(v116, v128);
							v130 = any(&v129);
							if v130 {
								(v135, v136, v137) = (v129, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v138 = any(&v135);
										if v138 {
											v151 = and_r(clt_r(v136, v57), v137);
											v152 = and_r(v135, v151);
											v153 = any(&v152);
											if v153 {
												v156 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v152, a0, a9, v117, v136);
												v157 = (words2(v136)[first(&v152)] as u32);
												v158 = i7c8fe15339cea2bc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v152, a0, a1, a2, a3, a4, a5, a6, a7, a8, v157);
												v160 = bsl_r(v152, eq64(v156, v158), v137);
												v161 = bic_r(v152, v118);
												v162 = any(&v161);
												if v162 {
													v166 = bsl_r(v161, add_r(v136, splat(1u32 as u32)), v136);
													(v135, v136, v137) = (v161, v166, v160);
													continue 'l21;
												} else {
													v140 = v160;
													break 'b26;
												}
											} else {
												v140 = v137;
												break 'b26;
											}
										} else {
											v140 = v137;
											break 'b26;
										}
									}
									v141 = bic_r(v129, v118);
									v142 = v140;
									v143 = and_r(v141, v142);
									v144 = bsl_r(v143, v117, v119);
									v145 = orr_r(v118, v143);
									v146 = bic_r(v129, v145);
									v147 = any(&v146);
									if v147 {
										v169 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v146, v68);
										v170 = bsl_r(v146, v169, v117);
										(v116, v117, v118, v119) = (v146, v170, v145, v144);
										continue 'l15;
									} else {
										(v122, v123) = (v145, v144);
										break 'b20;
									}
								}
							} else {
								(v122, v123) = (v118, v119);
								break 'b20;
							}
						} else {
							(v122, v123) = (v118, v119);
							break 'b20;
						}
					}
					v124 = bic_r(v61, v122);
					v125 = bsl_r(v124, splat(4294967295u32 as u32), v123);
					v66 = v125;
					break 'b5;
				}
			} else {
				v66 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v64 = if1bca419833c5100(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, v27, v32, v37, v42, v47, a7, a8, a9);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `packed_get`, called.
pub(super) unsafe fn i31bc9a219c1861c8(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v25: R<4>;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: i64;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v5 = k;
		v10 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i24b007fc2b82db37(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i24b007fc2b82db37(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = if80af411a3233df6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = if80af411a3233df6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `semi_flipped`, called.
pub(super) unsafe fn i324a68f33ba30157(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: bool, a4: R<2>, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: i64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: i64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v11 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v16 = v11;
			break 'b3;
		} else {
			v16 = v12;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v20 = v12;
			break 'b6;
		} else {
			v20 = v11;
			break 'b6;
		}
	}
	'b9: {
		v21 = iebf70e797d837e02(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v16, a4);
		v22 = ceq_r(v21, R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = iebf70e797d837e02(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v24, a0, v20, a4);
			v28 = bsl_r(v24, v27, v22);
			v31 = v28;
			break 'b9;
		} else {
			v31 = v22;
			break 'b9;
		}
	}
	'b14: {
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b15: {
				v37 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, v16, a4, a2);
				(((a5 as u64)) as *mut i64).write_unaligned((l64(v37)[last(&v34)] as i64));
				v39 = (((a5 as u64)) as *const i64).read_unaligned();
				v40 = ida46831276c5922a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v34, a0, v20, a2, v39);
				v42 = ceq_r(cne_r(v40, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 2]));
				v43 = v42;
				v44 = and_r(v34, v43);
				v45 = any(&v44);
				if v45 {
					v50 = (((a5 as u64)) as *const i64).read_unaligned();
					v51 = ida46831276c5922a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v44, a0, v16, a2, v50);
					v53 = bsl_r(v44, ceq_r(v51, a4), v42);
					v56 = v53;
					break 'b15;
				} else {
					v56 = v42;
					break 'b15;
				}
			}
			v57 = bsl_r(v34, v56, splat(if false { u32::MAX } else { 0 }));
			v48 = v57;
			break 'b14;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v48;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i32583c5663ef236b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i75bafa8610294e9a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i6c1f6207d6cb673e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `enc_dict_limit`, called.
pub(super) unsafe fn i32cb66a980da3e0c(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}

/// `kill_place`, called.
pub(super) unsafe fn i331712cd1d2fe3bb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v110: R<2>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v85: R<2>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = mul_r(a4, splat(16u32 as u32));
			v25 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v23); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v23);
			v27 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
			v34 = add_r(v25, sub_r(a5, v27));
			v37 = clt_r(sub_r(a3, v25), v23);
			v38 = bic_r(v0, v37);
			v40 = bsl_r(v38, add_r(v25, v23), a3);
			(v46, v47, v48, v49) = (v0, v25, splat(v8 as u32), v34);
			'l3: loop {
				v50 = any(&v46);
				if v50 {
					v53 = clt_r(v47, v40);
					v54 = and_r(v46, v53);
					v55 = any(&v54);
					if v55 {
						'b12: {
							v59 = ceq_r(v47, v27);
							v60 = and_r(v54, v59);
							v61 = bic_r(v54, v60);
							v62 = any(&v61);
							if v62 {
								v67 = clt_r(sub_r(v40, v47), a4);
								v68 = and_r(v61, v67);
								v69 = bic_r(v61, v67);
								v70 = bsl_r(v68, v40, v48);
								v72 = bsl_r(v69, add_r(v47, a4), v70);
								(v78, v79, v80) = (v61, v47, v72);
								'l11: loop {
									'b19: {
										v81 = any(&v78);
										if v81 {
											v88 = clt_r(v79, v80);
											v89 = and_r(v78, v88);
											v90 = any(&v89);
											if v90 {
												v94 = R(core::array::from_fn(|r| vshlq_u32(add_r(v79, v80).0[r], vdupq_n_s32(-1))));
												v99 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v94)), R([vdupq_n_u32(0); 2]))), v89);
												v100 = ic370314e0f440792(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v89, a0, v99, v32);
												v101 = v100;
												v102 = and_r(v89, v101);
												v103 = bic_r(v89, v101);
												v105 = bsl_r(v102, add_r(v94, splat(1u32 as u32)), v79);
												v106 = bsl_r(v103, v94, v80);
												(v78, v79, v80) = (v89, v105, v106);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v85 = bsl_r(v61, add_r(v49, sub_r(v79, v47)), v49);
									(v75, v76) = (v72, v85);
									break 'b12;
								}
							} else {
								(v75, v76) = (v48, v49);
								break 'b12;
							}
						}
						if v55 {
							v110 = bsl_r(v54, add_r(v47, a4), v47);
							(v46, v47, v48, v49) = (v54, v110, v75, v76);
							continue 'l3;
						} else {
							v44 = v76;
							break 'b4;
						}
					} else {
						v44 = v49;
						break 'b4;
					}
				} else {
					v44 = v49;
					break 'b4;
				}
			}
		} else {
			v42 = i0c1b060b052988c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, v16, a2, a3, a4, a5);
			v44 = v42;
			break 'b4;
		}
	}
	return v44;
}

/// `phase_ixopen`, called.
pub(super) unsafe fn i33184a7fbfd6c087(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v84: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v102: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v271: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v26 = (l64(a1)[first(&v2)] as u64);
	v28 = eq64(a1, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = any(&v29);
	if v30 {
		v32 = fla(cx.fp as u64 + 256, 472);
		cpy(at((cx.fp as u64 + 256), iota(0), 472), l64(a1), &v2, 472);
		(v37, v38, v39, v40, v41, v42) = (v2, splat(0u32 as u32), v6, splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
		'l3: loop {
			v43 = any(&v37);
			if v43 {
				v45 = ld_u32(((cx.fp as u64 + 256)) as *const u8, iota(0), 472);
				v47 = clt_r(v38, v45);
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v52 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v48, splat64(a0 as u64), v32, v38);
					v53 = add64(v32, splat64(16u64 as u64));
					v54 = cat_w(v38, R([vdupq_n_u32(0); 2]));
					v55 = mul64(v54, splat64(4u64 as u64));
					v57 = lda_u32(add64(v53, v55), v48);
					v58 = add_r(v52, splat(0u32 as u32));
					{ let i = words2(v58); stj_u32(v48, v57, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					(v64, v65) = (v48, splat(0u32 as u32));
					'l8: loop {
						'b13: {
							v66 = any(&v64);
							if v66 {
								v77 = clt_r(v65, v57);
								v78 = and_r(v64, v77);
								v79 = any(&v78);
								if v79 {
									v84 = add64(add64(splat64(a0 as u64), cat_w(v52, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
									v87 = add64(v84, cat_w(mul_r(splat(2u32 as u32), v65), R([vdupq_n_u32(0); 2])));
									v88 = add64(v32, splat64(56u64 as u64));
									v90 = add64(v88, mul64(v54, splat64(32u64 as u64)));
									v94 = lda_u32(add64(v90, mul64(cat_w(v65, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v78);
									sta_u16(v87, v78, and_r(v94, splat(0xffff)));
									v97 = bic_r(v78, v39);
									v98 = any(&v97);
									if v98 {
										v102 = bsl_r(v97, add_r(v65, splat(1u32 as u32)), v65);
										(v64, v65) = (v97, v102);
										continue 'l8;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b20: {
							v68 = bic_r(v48, v39);
							v69 = fla(cx.fp as u64 + 260, 472);
							v70 = ld_u32(((cx.fp as u64 + 260)) as *const u8, iota(0), 472);
							v72 = cge_r(v38, v70);
							v73 = and_r(v68, v72);
							v74 = any(&v73);
							if v74 {
								'b21: {
									v107 = lda_u32(add64(add64(v32, splat64(36u64 as u64)), v55), v73);
									v110 = cne_r(and_r(v107, splat(2u32 as u32)), splat(0u32 as u32));
									v111 = and_r(v73, v110);
									v112 = bic_r(v73, v110);
									v113 = any(&v111);
									if v113 {
										v124 = fla(cx.fp as u64 + 476, 472);
										v125 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										v129 = bsl_r(v111, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v125, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), v40);
										v132 = v129;
										break 'b21;
									} else {
										v132 = v40;
										break 'b21;
									}
								}
								v133 = bsl_r(v112, splat(0u32 as u32), v132);
								v136 = cne_r(and_r(v107, splat(4u32 as u32)), splat(0u32 as u32));
								v137 = and_r(v73, v136);
								v138 = bic_r(v73, v136);
								v139 = fla(cx.fp as u64 + 476, 472);
								v140 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
								v142 = bsl_r(v138, splat(0u32 as u32), bsl_r(v137, v140, v41));
								v143 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
								v145 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a2, 1u32, mul_r(splat(4u32 as u32), v143), 8u32);
								v147 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a2, 1u32, mul_r(splat(8u32 as u32), v133), 8u32);
								v148 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a2, 1u32, v142, 8u32);
								v149 = ceq_r(v145, splat(4294967295u32 as u32));
								v151 = orr_r(v149, ceq_r(v147, splat(4294967295u32 as u32)));
								v154 = orr_r(v151, ceq_r(v148, splat(4294967295u32 as u32)));
								v155 = and_r(v73, v154);
								v156 = orr_r(v39, v155);
								v157 = bic_r(v73, v156);
								v158 = any(&v157);
								if v158 {
									v160 = add_r(v52, splat(4u32 as u32));
									{ let i = words2(v160); stj_u32(v157, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v164 = add_r(v52, splat(40u32 as u32));
									v165 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v157, a0, v164, v145, v165, 4u32);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v157, a0, add_r(v52, splat(56u32 as u32)), v147, v133, 8u32);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v157, a0, add_r(v52, splat(72u32 as u32)), v148, v142, 1u32);
									(v116, v117, v118, v119) = (v157, v156, v133, v142);
									break 'b20;
								} else {
									(v116, v117, v118, v119) = (v6, v156, v133, v142);
									break 'b20;
								}
							} else {
								(v116, v117, v118, v119) = (v6, v39, v40, v41);
								break 'b20;
							}
						}
						'b28: {
							v120 = bic_r(v68, v116);
							v121 = bic_r(v120, v117);
							v122 = any(&v121);
							if v122 {
								'b29: {
									v173 = ceq_r(v57, splat(1u32 as u32));
									v174 = v173;
									v175 = and_r(v121, v174);
									v176 = fla(cx.fp as u64 + 472, 472);
									v177 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 472);
									v178 = add_r(v177, splat(32u32 as u32));
									v181 = ld_u32(base_on(&v175, 0u64.wrapping_add((a0 as u64))), ix_on(v175, v178), 1);
									v183 = and_r(v173, ceq_r(v181, splat(1u32 as u32)));
									v184 = v183;
									v185 = and_r(v121, v184);
									v186 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 472);
									v190 = ld_u16(base_on(&v185, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v185, v186), 1);
									v191 = v190;
									v192 = add64(v32, splat64(56u64 as u64));
									v196 = lda_u32(add64(add64(v192, mul64(v54, splat64(32u64 as u64))), splat64(0u64 as u64)), v185);
									v199 = and_r(v183, ceq_r(v191, v196));
									v200 = and_r(v121, v199);
									v201 = any(&v200);
									if v201 {
										v209 = add_r(v52, splat(4u32 as u32));
										{ let i = words2(v209); stj_u32(v200, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v213 = orr_r(v116, v200);
										v216 = v213;
										break 'b29;
									} else {
										v216 = v116;
										break 'b29;
									}
								}
								v217 = bic_r(v121, v216);
								v218 = bic_r(v217, v117);
								v219 = any(&v218);
								if v219 {
									v221 = fla(cx.fp as u64 + 484, 472);
									v222 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 472);
									v225 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v218, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v222, splat(1u32 as u32))), 8u32);
									v226 = fla(cx.fp as u64 + 476, 472);
									v227 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
									v229 = cgt_r(v227, splat(1u32 as u32));
									v230 = and_r(v218, v229);
									v231 = bic_r(v218, v229);
									v232 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
									v234 = bsl_r(v231, splat(1u32 as u32), bsl_r(v230, v232, v42));
									v236 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v218, a2, 1u32, mul_r(splat(8u32 as u32), v234), 8u32);
									v237 = ceq_r(v225, splat(4294967295u32 as u32));
									v240 = orr_r(v237, ceq_r(v236, splat(4294967295u32 as u32)));
									v241 = and_r(v218, v240);
									v242 = orr_r(v117, v241);
									v243 = bic_r(v218, v216);
									v244 = bic_r(v243, v242);
									v245 = any(&v244);
									if v245 {
										v248 = add_r(v52, splat(24u32 as u32));
										v250 = add64(splat64(a0 as u64), cat_w(v248, R([vdupq_n_u32(0); 2])));
										v251 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 472);
										{ let i = words2(v248); stj_u64(v244, cat_w(sub_r(v251, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v255 = add_r(v52, splat(32u32 as u32));
										v256 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 472);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v244, a0, v255, v225, add_r(v256, splat(1u32 as u32)), 4u32);
										v259 = add_r(v52, splat(40u32 as u32));
										v260 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v244, a0, v259, v236, v260, 4u32);
										v262 = add_r(v52, splat(48u32 as u32));
										v263 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										v265 = add_r(v236, mul_r(splat(4u32 as u32), v263));
										v266 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v244, a0, v262, v265, v266, 4u32);
										(v204, v205) = (v242, v234);
										break 'b28;
									} else {
										(v204, v205) = (v242, v234);
										break 'b28;
									}
								} else {
									(v204, v205) = (v117, v42);
									break 'b28;
								}
							} else {
								(v204, v205) = (v117, v42);
								break 'b28;
							}
						}
						v206 = bic_r(v48, v204);
						v207 = any(&v206);
						if v207 {
							v271 = bsl_r(v206, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39, v40, v41, v42) = (v206, v271, v204, v118, v119, v205);
							continue 'l3;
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
	} else {
		i39b3666f666d5bfa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, v26, a2);
		return ;
	}
}

/// `wave_join_count_items_inner`, called.
pub(super) unsafe fn i331e4b57e2a3405f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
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
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words2(v169)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
		i654cb21b3ebf0914(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_scan_items_inner`, called.
pub(super) unsafe fn i331ec163ec341d55(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
		icd11f1b394f7825c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_doc`, called.
pub(super) unsafe fn i3328569b48f6311b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v41: u64;
	let mut v47: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v75: R<4>;
	let mut v78: R<4>;
	'b3: {
		v0 = k;
		v13 = 8u32.wrapping_mul(a3);
		v19 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v19 as u32)));
		v27 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v35 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v33 as u32)));
		v41 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v47 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v53 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v55 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v53 as u32)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v58 = splat(if ((v21 == v21)) { u32::MAX } else { 0 });
		v59 = bic_r(v0, v58);
		v61 = splat(if ((v35 == v35)) { u32::MAX } else { 0 });
		v62 = bic_r(v0, v61);
		v63 = orr_r(v59, v62);
		v65 = splat(if ((v55 == v55)) { u32::MAX } else { 0 });
		v66 = bic_r(v0, v65);
		v67 = orr_r(v63, v66);
		v68 = any(&v67);
		if v68 {
			i77c65b1ce4842f08(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, splat64(v21 as u64), splat64(v27 as u64), splat64(v35 as u64), splat64(v41 as u64), splat64(v47 as u64), splat64(v55 as u64), splat64(a2 as u64));
			v71 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		} else {
			if116c98df0709ced(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a2);
			v75 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		}
	}
	v78 = fla(cx.fp as u64 + 11776, 168);
	cpyb((cx.fp as u64 + 11776), (cx.fp as u64 + 6400), &v0, 168);
	return ;
}

/// `atoms_find`, called.
pub(super) unsafe fn i3367aee10595cbf2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<2, 4>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v10 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = ic8409d7afd3256a3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v77, a0, sub_r(v66, splat(v24 as u32)), a1);
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v99 = bsl_r(v83, and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32)), v50);
			if v84 {
				(v49, v50, v51, v52) = (v83, v99, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `wave_source_scan_items_inner`, called.
pub(super) unsafe fn i337a7fb678341cbf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `wave_semi_scan_inner`, called.
pub(super) unsafe fn i342a96c9064adb7a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v42: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v206: u32;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v217: u32;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v202: R<2>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v241: u64;
	let mut v242: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v282: u64;
	let mut v283: u32;
	let mut v284: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v367: u64;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v318: u32;
	let mut v319: R<2>;
	let mut v324: R<2>;
	let mut v326: R<4>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v337: bool;
	let mut v356: R<2>;
	let mut v339: u32;
	let mut v340: R<2>;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v352: R<2>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 41984);
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147, v148, v149) = (v125, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v150 = any(&v143);
						if v150 {
							v157 = clt_r(v144, splat(v136 as u32));
							v158 = and_r(v143, v157);
							v159 = any(&v158);
							if v159 {
								'b23: {
									v163 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v158, splat(v163 as u32), v145);
									v169 = bsl_r(v158, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v164, v144), splat(3u32 as u32)))), v146);
									v172 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v158, v169), 1);
									v175 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v176 = and_r(v158, v175);
									v177 = bic_r(v158, v176);
									v178 = bic_r(v177, v124);
									v179 = any(&v178);
									if v179 {
										v182 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v178, splat64(v131 as u64), splat64(v134 as u64), v144, v140);
										v183 = v182;
										v184 = and_r(v178, v183);
										v185 = bic_r(v178, v183);
										v186 = and_r(v172, splat(268435455u32 as u32));
										v188 = bsl_r(v184, add_r(v147, v186), v147);
										v190 = bsl_r(v185, add_r(v148, v186), v148);
										v192 = bsl_r(v185, add_r(v149, splat(1u32 as u32)), v149);
										(v195, v196, v197) = (v188, v190, v192);
										break 'b23;
									} else {
										(v195, v196, v197) = (v147, v148, v149);
										break 'b23;
									}
								}
								v198 = bic_r(v158, v124);
								v199 = any(&v198);
								if v199 {
									v202 = bsl_r(v198, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147, v148, v149) = (v198, v202, v164, v169, v195, v196, v197);
									continue 'l13;
								} else {
									(v152, v153, v154) = (v196, v195, v197);
									break 'b18;
								}
							} else {
								(v152, v153, v154) = (v148, v147, v149);
								break 'b18;
							}
						} else {
							(v152, v153, v154) = (v148, v147, v149);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v206 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v206 != 0u32)) {
								v217 = 0u32;
								break 'b28;
							} else {
								v212 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v212);
								v215 = (((v213.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v217 = v215;
								break 'b28;
							}
						}
						v218 = v76.wrapping_add(28u64);
						v219 = (((v218 as u64)) as *const u32).read_unaligned();
						v220 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v219);
						v222 = (((v220.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v223 = 4u32.wrapping_mul(v139);
						v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v217 as u32), v152))), R([vdupq_n_u32(0); 2])))[first(&v125)] as u64);
						v229 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v228);
						v231 = splat(if ((!v229)) { u32::MAX } else { 0 });
						v232 = and_r(v125, v231);
						v233 = orr_r(v124, v232);
						v234 = bic_r(v125, v233);
						v235 = any(&v234);
						if v235 {
							v241 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v222 as u32), v153))), R([vdupq_n_u32(0); 2])))[first(&v234)] as u64);
							v242 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v234, v87, 7u32, v241);
							v244 = splat(if ((!v242)) { u32::MAX } else { 0 });
							v245 = and_r(v234, v244);
							v246 = orr_r(v233, v245);
							v247 = bic_r(v234, v246);
							v248 = any(&v247);
							if v248 {
								v252 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v253 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v62, v252);
								v254 = (((v218 as u64)) as *const u32).read_unaligned();
								v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v62, v254);
								v257 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v258 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v62, v257);
								(v261, v262, v263, v264, v265, v266, v267, v268, v269, v270) = (v247, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v222 as u32), splat(v42 as u32), splat(v42 as u32), splat(v217 as u32));
								'l33: loop {
									'b38: {
										v271 = any(&v261);
										if v271 {
											v277 = clt_r(v262, splat(v136 as u32));
											v278 = and_r(v261, v277);
											v279 = any(&v278);
											if v279 {
												'b45: {
													v282 = v134.wrapping_add(324u64);
													v283 = (((v282 as u64)) as *const u32).read_unaligned();
													v284 = bsl_r(v278, splat(v283 as u32), v263);
													v289 = bsl_r(v278, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v284, v262), splat(3u32 as u32)))), v264);
													v292 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v278, v289), 1);
													v295 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v292.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
													v296 = and_r(v278, v295);
													v297 = bic_r(v278, v296);
													v298 = bic_r(v297, v246);
													v299 = any(&v298);
													if v299 {
														'b46: {
															v302 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v298, splat64(v131 as u64), splat64(v134 as u64), v262, v140);
															v303 = v302;
															v304 = and_r(v298, v303);
															v305 = bic_r(v298, v303);
															v306 = any(&v304);
															if v306 {
																v318 = (((v282 as u64)) as *const u32).read_unaligned();
																v319 = bsl_r(v304, splat(v318 as u32), v265);
																v324 = bsl_r(v304, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v319, v262), splat(3u32 as u32)))), v266);
																v326 = add64(splat64(v134 as u64), cat_w(v324, R([vdupq_n_u32(0); 2])));
																{ let i = words2(v324); stj_u32(v304, orr_r(splat(805306368u32 as u32), v267), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v331 = bsl_r(v304, add_r(v267, and_r(v292, splat(268435455u32 as u32))), v267);
																(v334, v335, v336) = (v319, v324, v331);
																break 'b46;
															} else {
																(v334, v335, v336) = (v265, v266, v267);
																break 'b46;
															}
														}
														v337 = any(&v305);
														if v337 {
															v339 = (((v282 as u64)) as *const u32).read_unaligned();
															v340 = bsl_r(v305, splat(v339 as u32), v268);
															v345 = bsl_r(v305, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v340, v262), splat(3u32 as u32)))), v269);
															v347 = add64(splat64(v134 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v345); stj_u32(v305, orr_r(splat(805306368u32 as u32), v270), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v352 = bsl_r(v305, add_r(v270, and_r(v292, splat(268435455u32 as u32))), v270);
															(v309, v310, v311, v312, v313, v314) = (v334, v335, v336, v340, v345, v352);
															break 'b45;
														} else {
															(v309, v310, v311, v312, v313, v314) = (v334, v335, v336, v268, v269, v270);
															break 'b45;
														}
													} else {
														(v309, v310, v311, v312, v313, v314) = (v265, v266, v267, v268, v269, v270);
														break 'b45;
													}
												}
												v315 = bic_r(v278, v246);
												v316 = any(&v315);
												if v316 {
													v356 = bsl_r(v315, add_r(v262, splat(1u32 as u32)), v262);
													(v261, v262, v263, v264, v265, v266, v267, v268, v269, v270) = (v315, v356, v284, v289, v309, v310, v311, v312, v313, v314);
													continue 'l33;
												} else {
													(v273, v274) = (v314, v311);
													break 'b38;
												}
											} else {
												(v273, v274) = (v270, v267);
												break 'b38;
											}
										} else {
											(v273, v274) = (v270, v267);
											break 'b38;
										}
									}
									if v248 {
										(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v273)[last(&v247)] as u32));
										(((v253.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										(((v255.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v274)[last(&v247)] as u32));
										(((v255.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										v367 = v258.wrapping_add(336u64);
										v368 = cat_w(v154, R([vdupq_n_u32(0); 2]));
										v369 = (((v367 as u64)) as *const u64).read_unaligned();
										(((v367 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v369 as u64), v368))[last(&v247)] as u64));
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
	}
}

