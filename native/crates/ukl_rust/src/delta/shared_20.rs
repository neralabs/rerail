//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `text_byte`, called.
pub(super) unsafe fn i344064bf6dedf0fd(cx: Cx, k: R<2>, a0: u64) -> i32 {
	let mut v0: R<2>;
	let mut v8: i32;
	let mut v9: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v30: R<2>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = 0i32;
			v9 = R([vdupq_n_u32(0); 2]);
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = i5b29967826b605ef(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words2(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v9, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v8);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v8);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

/// `src_written`, called.
pub(super) unsafe fn i348dd44e89e8ae42(cx: Cx, k: R<2>, a0: u64) -> bool {
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn i34c6f9419b809c88(cx: Cx) {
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
	i622a6d0ed8747c45(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe fn i34db420003ca9aa4(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `wave_source_write_inner`, called.
pub(super) unsafe fn i34dcf3efcbaf4b9f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v50: u64;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v90: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: u64;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: R<4>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v208: u64;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	v10 = k;
	v50 = 0u64;
	v55 = (l64(a3)[first(&v10)] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v10, v57);
	v59 = any(&v58);
	if v59 {
		v61 = (cx.fp as u64 + 7936);
		v62 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v64 = (cx.fp as u64 + 41984);
		{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
		{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
		v67 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
		v69 = ceq_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v10, v69);
		v71 = bic_r(v10, v70);
		v72 = any(&v71);
		if v72 {
			'b7: {
				v76 = (words2(v67)[first(&v71)] as u32);
				v77 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v71, a5, a3, v76);
				v79 = lda_u32(add64(a3, splat64(12u64 as u64)), v71);
				v84 = bsl_w(v71, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v79), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v86 = lda_u32(add64(a3, splat64(16u64 as u64)), v71);
				v90 = bsl_w(v71, add64(splat64(a2 as u64), cat_w(mul_r(v67, v86), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v96 = mul64(cat_w(mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v98 = bsl_w(v71, add64(splat64(a4 as u64), v96), splat64(a4 as u64));
				v100 = bsl_w(v71, add64(splat64(a5 as u64), v96), splat64(a5 as u64));
				v103 = add_r(mul_r(sub_r(splat(a27 as u32), v77), splat(8u32 as u32)), a28);
				v104 = lda_u32(a3, v71);
				v109 = lda_u32(add64(v98, mul64(cat_w(add_r(splat(0u32 as u32), v104), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v71);
				v110 = cge_r(v103, v109);
				v111 = v110;
				v112 = bic_r(v71, v111);
				v113 = any(&v112);
				if v113 {
					v117 = lda_u32(add64(v100, splat64(360u64 as u64)), v112);
					v118 = cne_r(v117, splat(0u32 as u32));
					v119 = v118;
					v120 = bic_r(v112, v119);
					v122 = lda_u32(add64(v100, splat64(364u64 as u64)), v120);
					v125 = bsl_r(v112, orr_r(v118, cne_r(v122, splat(0u32 as u32))), v110);
					v128 = v125;
					break 'b7;
				} else {
					v128 = v110;
					break 'b7;
				}
			}
			v129 = v128;
			v130 = and_r(v71, v129);
			v131 = orr_r(v70, v130);
			v132 = bic_r(v71, v131);
			v133 = any(&v132);
			if v133 {
				v136 = lda_u32(add64(v84, splat64(0u64 as u64)), v132);
				v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v136);
				v139 = lda_u32(add64(v84, splat64(4u64 as u64)), v132);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v139);
				v142 = lda_u32(add64(v140, splat64(324u64 as u64)), v132);
				v149 = lda_u32(add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v142, v103), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v132);
				v150 = lda_u32(v90, v132);
				v153 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = add64(v84, splat64(20u64 as u64));
					v161 = lda_u32(v160, v156);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v61, v161);
					v163 = (words2(v150)[first(&v156)] as u32);
					v164 = i3977ec945cbe651d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v137, v162, v140, v103, v163, 1u32);
					v166 = ceq_r(v164, splat(4294967295u32 as u32));
					v167 = and_r(v156, v166);
					v168 = orr_r(v155, v167);
					v169 = bic_r(v156, v168);
					v170 = any(&v169);
					if v170 {
						'b16: {
							v173 = fla(cx.fp as u64 + 21248, 48);
							v174 = add64(v84, splat64(24u64 as u64));
							v175 = lda_u32(v174, v169);
							v176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v175);
							v178 = lda_u32(add64(v84, splat64(64u64 as u64)), v169);
							v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v178);
							v181 = lda_u32(add64(v90, splat64(12u64 as u64)), v169);
							v183 = lda_u32(add64(v90, splat64(8u64 as u64)), v169);
							v184 = fla(cx.fp as u64 + 22784, 48);
							v185 = (l64(v176)[first(&v169)] as u64);
							v187 = eq64(v176, splat64(v185 as u64));
							v188 = bic_r(v169, v187);
							v189 = (l64(v179)[first(&v169)] as u64);
							v191 = eq64(v179, splat64(v189 as u64));
							v192 = bic_r(v169, v191);
							v193 = orr_r(v188, v192);
							v194 = any(&v193);
							if v194 {
								v197 = (l64(v84)[first(&v169)] as u64);
								v198 = (words2(v181)[first(&v169)] as u32);
								v199 = (words2(v183)[first(&v169)] as u32);
								if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v197, v176, v179, 8u32, v198, v199);
								v201 = fla(cx.fp as u64 + 28160, 48);
								cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28160), &v169, 48);
								break 'b16;
							} else {
								v204 = (l64(v84)[first(&v169)] as u64);
								v205 = (words2(v181)[first(&v169)] as u32);
								v206 = (words2(v183)[first(&v169)] as u32);
								i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v204, v185, v189, 8u32, v205, v206);
								v208 = (cx.fp as u64 + 28160);
								cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v208 as u64); 8], &v169, 48);
								break 'b16;
							}
						}
						'b19: {
							cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 22784), &v169, 48);
							v212 = (words2(v150)[first(&v169)] as u32);
							v213 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v137, v140, v103, v212);
							v214 = v213;
							v215 = and_r(v169, v214);
							v216 = bic_r(v169, v214);
							v217 = any(&v215);
							if v217 {
								v220 = lda_u32(add64(v84, splat64(28u64 as u64)), v215);
								v221 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v215, v61, v220);
								v224 = v221;
								break 'b19;
							} else {
								v224 = splat64(v50 as u64);
								break 'b19;
							}
						}
						'b22: {
							v225 = any(&v216);
							if v225 {
								v228 = lda_u32(add64(v84, splat64(16u64 as u64)), v216);
								v229 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v216, v61, v228);
								v230 = bsl_w(v216, v229, v224);
								v233 = v230;
								break 'b22;
							} else {
								v233 = v224;
								break 'b22;
							}
						}
						v235 = lda_u32(add64(v84, splat64(8u64 as u64)), v169);
						v236 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v235);
						v238 = lda_u32(add64(v84, splat64(12u64 as u64)), v169);
						v239 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v238);
						v240 = lda_u32(v160, v169);
						v241 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v240);
						v242 = lda_u32(v174, v169);
						v243 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v242);
						v245 = ief8a76a18577d80f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, splat64(v61 as u64), v137, v236, v239, v241, v243, v173, v140, v103, v164, 1u32, v233, and_r(v149, splat(268435455u32 as u32)));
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
	} else {
		ieb6624667da0bcc5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v55, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `src_get`, called.
pub(super) unsafe fn i34f00f2170fa46b3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v15 = add64(a0, splat64(176u64 as u64));
				v16 = lda_u64(v15, v1);
				v18 = ne64(v16, splat64(0u64 as u64));
				v19 = and_r(v1, v18);
				v20 = any(&v19);
				if v20 {
					v26 = lda_u64(v15, v19);
					v27 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, v26, a1, a2);
					(v30, v31) = (v19, v27);
					break 'b6;
				} else {
					(v30, v31) = (v5, splat64(v7 as u64));
					break 'b6;
				}
			}
			v32 = bic_r(v1, v30);
			v33 = any(&v32);
			if v33 {
				'b11: {
					v35 = fla(cx.fp as u64 + 7680, 80);
					v36 = fla(cx.fp as u64 + 7168, 4);
					v37 = fla(cx.fp as u64 + 7424, 1);
					v38 = fla(cx.fp as u64 + 10240, 80);
					v39 = (l64(a0)[first(&v32)] as u64);
					v41 = eq64(a0, splat64(v39 as u64));
					v42 = bic_r(v32, v41);
					v43 = (l64(v36)[first(&v32)] as u64);
					v45 = eq64(v36, splat64(v43 as u64));
					v46 = bic_r(v32, v45);
					v47 = orr_r(v42, v46);
					v48 = (l64(v37)[first(&v32)] as u64);
					v50 = eq64(v37, splat64(v48 as u64));
					v51 = bic_r(v32, v50);
					v52 = orr_r(v47, v51);
					v53 = any(&v52);
					if v53 {
						i2074724bea486bbf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v36, v37);
						v57 = fla(cx.fp as u64 + 29184, 80);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 29184), &v32, 80);
						break 'b11;
					} else {
						ibab1896d834fb1c5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, v39, a1, v43, v48);
						v61 = fla(cx.fp as u64 + 29184, 80);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 29184), &v32, 80);
						break 'b11;
					}
				}
				'b14: {
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 10240), &v32, 80);
					v65 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
					v66 = v65;
					v67 = and_r(v32, v66);
					v68 = bic_r(v32, v66);
					v69 = any(&v67);
					if v69 {
						v72 = lda_u32(add64(a0, splat64(192u64 as u64)), v67);
						v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
						v74 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v67, a0, v72, v73, a2);
						v77 = v74;
						break 'b14;
					} else {
						v77 = splat64(v7 as u64);
						break 'b14;
					}
				}
				'b17: {
					v78 = any(&v68);
					if v78 {
						v80 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
						v81 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, v35, v80, a2);
						v82 = bsl_w(v68, v81, v77);
						v85 = v82;
						break 'b17;
					} else {
						v85 = v77;
						break 'b17;
					}
				}
				v86 = bsl_w(v32, v85, v31);
				v24 = v86;
				break 'b5;
			} else {
				v24 = v31;
				break 'b5;
			}
		} else {
			v22 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i34f11e61ee891e47(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iafe6f2594a03c04f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = iee5cbac98c578766(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_rule_row`, called.
pub(super) unsafe fn i34f3ae61bb6b8b08(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = add64(a0, splat64(176u64 as u64));
				v12 = lda_u32(v11, v0);
				v13 = ceq_r(v12, splat(4294967295u32 as u32));
				v14 = v13;
				v15 = bic_r(v0, v14);
				v16 = any(&v15);
				if v16 {
					v22 = lda_u32(v11, v15);
					v23 = idb91565953ba9870(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v22);
					v25 = bsl_r(v15, cge_r(a1, v23), v13);
					v28 = v25;
					break 'b6;
				} else {
					v28 = v13;
					break 'b6;
				}
			}
			'b9: {
				v29 = v28;
				v30 = bic_r(v0, v29);
				v31 = any(&v30);
				if v31 {
					v33 = lda_u32(v11, v30);
					v34 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, v33, a1);
					v36 = bsl_r(v30, ceq_r(v34, R([vdupq_n_u32(0); 2])), v28);
					v39 = v36;
					break 'b9;
				} else {
					v39 = v28;
					break 'b9;
				}
			}
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, a1, splat(4294967295u32 as u32));
			v20 = v43;
			break 'b5;
		} else {
			v18 = i2ab09412c9a098ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v20 = v18;
			break 'b5;
		}
	}
	return v20;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i351dca0ead6e6460(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64) -> R<4> {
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
	v8 = eor_r(a2, splat64(a3 as u64));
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

/// `delta_key_col`, called.
pub(super) unsafe fn i358e1b068912476f(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = false;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v13, v14);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v14, v13);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wv_mode`, called.
pub(super) unsafe fn i35c261fc99cd753c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<4>;
	'b5: {
		v6 = k;
		v26 = (l64(a0)[first(&v6)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v6, v28);
		v30 = (l64(a1)[first(&v6)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v6, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v6)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v6, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
				v46 = and_r(v45, splat(255u32 as u32));
				v49 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
				v50 = add_r(a5, splat(32u32 as u32));
				v53 = lda_u32(add64(a0, cat_w(v50, R([vdupq_n_u32(0); 2]))), v6);
				v54 = ceq_r(v53, splat(2u32 as u32));
				v56 = orr_r(v54, ceq_r(v53, splat(4u32 as u32)));
				v58 = orr_r(v56, ceq_r(v53, splat(5u32 as u32)));
				v59 = v58;
				v60 = and_r(v6, v59);
				v61 = any(&v60);
				if v61 {
					v67 = i54fa382dbfad5f57(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v60, a0, a1, a2, a3, a4, v50);
					v69 = bsl_r(v60, ne64(v67, a2), v58);
					v72 = v69;
					break 'b6;
				} else {
					v72 = v58;
					break 'b6;
				}
			}
			v73 = v72;
			v74 = and_r(v6, v73);
			v75 = 0u64.wrapping_shl(32u64 as u32);
			v76 = bic_r(v6, v74);
			v77 = any(&v76);
			if v77 {
				v80 = ceq_r(v46, splat(6u32 as u32));
				v81 = and_r(v76, v80);
				v82 = 1u64.wrapping_shl(32u64 as u32);
				v83 = bsl_w(v81, splat64(v82 as u64), splat64(v75 as u64));
				v84 = orr_r(v74, v81);
				v85 = bic_r(v76, v84);
				v86 = any(&v85);
				if v86 {
					'b13: {
						v89 = ceq_r(v46, splat(2u32 as u32));
						v90 = v89;
						v91 = bic_r(v85, v90);
						v92 = ceq_r(v46, splat(3u32 as u32));
						v93 = v92;
						v94 = bic_r(v91, v93);
						v100 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v91, bsl_r(v94, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
						v101 = add_r(a5, splat(48u32 as u32));
						v104 = lda_u32(add64(a0, cat_w(v100, R([vdupq_n_u32(0); 2]))), v85);
						v105 = ceq_r(v104, splat(2u32 as u32));
						v107 = orr_r(v105, ceq_r(v104, splat(4u32 as u32)));
						v110 = orr_r(v107, ceq_r(v104, splat(5u32 as u32)));
						v111 = and_r(v85, v110);
						v112 = any(&v111);
						if v112 {
							v115 = i54fa382dbfad5f57(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v111, a0, a1, a2, a3, a4, v100);
							v116 = lt64s(v115, splat64((0i64 as i64) as u64));
							v120 = orr_r(v116, ge64s(v115, cat_w(v49, R([vdupq_n_u32(0); 2]))));
							v121 = and_r(v111, v120);
							v122 = bsl_w(v121, splat64(v75 as u64), v83);
							v123 = orr_r(v84, v121);
							v124 = bic_r(v111, v123);
							v127 = bsl_w(v124, orr_r(splat64(v82 as u64), v115), v122);
							v128 = orr_r(v123, v124);
							(v131, v132) = (v128, v127);
							break 'b13;
						} else {
							(v131, v132) = (v84, v83);
							break 'b13;
						}
					}
					v133 = bic_r(v85, v131);
					v134 = any(&v133);
					if v134 {
						'b18: {
							v136 = orr_r(v89, v92);
							v137 = v136;
							v138 = and_r(v133, v137);
							v139 = any(&v138);
							if v139 {
								v144 = lda_u32(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v138);
								v145 = ceq_r(v144, splat(2u32 as u32));
								v147 = orr_r(v145, ceq_r(v144, splat(4u32 as u32)));
								v150 = bsl_r(v138, orr_r(v147, ceq_r(v144, splat(5u32 as u32))), v136);
								v153 = v150;
								break 'b18;
							} else {
								v153 = v136;
								break 'b18;
							}
						}
						'b21: {
							v154 = v153;
							v155 = and_r(v133, v154);
							v156 = any(&v155);
							if v156 {
								v158 = i54fa382dbfad5f57(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v155, a0, a1, a2, a3, a4, v101);
								v159 = lt64s(v158, splat64((0i64 as i64) as u64));
								v163 = orr_r(v159, ge64s(v158, cat_w(v49, R([vdupq_n_u32(0); 2]))));
								v164 = and_r(v155, v163);
								v165 = bsl_w(v164, splat64(v75 as u64), v132);
								v166 = orr_r(v131, v164);
								v167 = bic_r(v155, v166);
								v168 = 2u64.wrapping_shl(32u64 as u32);
								v171 = bsl_w(v167, orr_r(splat64(v168 as u64), v158), v165);
								v172 = orr_r(v166, v167);
								(v175, v176) = (v172, v171);
								break 'b21;
							} else {
								(v175, v176) = (v131, v132);
								break 'b21;
							}
						}
						v177 = bic_r(v133, v175);
						v179 = ceq_r(v49, splat(0u32 as u32));
						v180 = bic_r(v177, v179);
						v184 = bsl_w(v177, shl64(cat_w(bsl_r(v180, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v176);
						v65 = v184;
						break 'b5;
					} else {
						v65 = v132;
						break 'b5;
					}
				} else {
					v65 = v83;
					break 'b5;
				}
			} else {
				v65 = splat64(v75 as u64);
				break 'b5;
			}
		} else {
			v63 = i35de6ce75b5d9e50(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v26, v30, a2, v35, a4, a5);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `house_header_items_inner`, called.
pub(super) unsafe fn i35da85784288214c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `wv_mode`, called.
pub(super) unsafe fn i35de6ce75b5d9e50(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v164: u32;
	let mut v167: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = (((a1.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ie8778a66a45d5746(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = ie8778a66a45d5746(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, splat64(((v33 as i64)) as u64)));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = ie8778a66a45d5746(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, splat64(((v33 as i64)) as u64)));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					'b22: {
						v159 = bic_r(v115, v157);
						if ((v33 == 0u32)) {
							v164 = 0u32;
							break 'b22;
						} else {
							v164 = 3u32;
							break 'b22;
						}
					}
					v167 = bsl_w(v159, splat64((((v164 as u64)).wrapping_shl(32u64 as u32)) as u64), v158);
					v69 = v167;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `probe_of_cols`, called.
pub(super) unsafe fn i36100ee422265608(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v7 = fla(cx.fp as u64 + 6912, 352);
		v8 = fla(cx.fp as u64 + 18176, 352);
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			i07963f1896fde1c1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
			v16 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
			break 'b3;
		} else {
			i8267b0ce0565af18(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, v9, a1);
			v20 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v0, 352);
	v24 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words2(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v26 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words2(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words2(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `consolidate_xpasses_again_inner`, called.
pub(super) unsafe fn i364ac294dbe81dcc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v196: R<2>;
	let mut v173: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 2])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = i3be7ce224cc29611(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 2])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = ib026ac125249c2a8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words2(v191)[first(&v124)] as u32);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		if18a3c3243f27514(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i366eb3fbade68523(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v67: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: bool;
	let mut v126: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v143: bool;
	let mut v146: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v147: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v179: R<2>;
	let mut v161: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v23 = (l64(a0)[first(&v4)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = cat_w(a3, R([vdupq_n_u32(0); 2]));
				v31 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
				v33 = add64(shrv64(v29, and_r(lo::<2, 4>(v31), splat(63))), splat64(1u64 as u64));
				v34 = { let w0 = l64(v33); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				v36 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v34)));
				v42 = sub64(v29, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v36, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v31), splat(63))));
				v43 = add_r(a2, v36);
				v44 = (18446744073709551614u64 as u32);
				v45 = add_r(v43, splat(v44 as u32));
				v46 = and_r(v45, splat(63u32 as u32));
				v49 = lo::<2, 4>(shrv64(v42, and_r(lo::<2, 4>(cat_w(v46, R([vdupq_n_u32(0); 2]))), splat(63))));
				v51 = add_r(R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v49);
				v53 = clt_r(v46, splat(32u32 as u32));
				v54 = bic_r(v4, v53);
				v57 = bsl_r(v54, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v45, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
				v59 = add_r(v57, splat(((18446744073709551615u64 as u32)) as u32));
				v61 = and_r((lo::<2, 4>(v42)), v59);
				v67 = lda_u64(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v72 = cne_r(and_r(ne64(and_r(v67, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v73 = and_r(v4, v72);
				v74 = bic_r(v4, v72);
				v75 = any(&v73);
				if v75 {
					v84 = ie36c7355d874ba1f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v73, a0, add_r(a1, and_r((lo::<2, 4>(v67)), splat(v44 as u32))), v61);
					v85 = bsl_w(v73, v84, splat64(0u64 as u64));
					v88 = v85;
					break 'b6;
				} else {
					v88 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v89 = any(&v74);
			if v89 {
				'b13: {
					v93 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v74);
					v94 = i6d111386b919ba5f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v74, a0, a1, a2, a3);
					v95 = bsl_r(v74, v94, splat(0u32 as u32));
					v99 = cne_r(and_r(ceq_r(v93, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v100 = and_r(v74, v99);
					v101 = bic_r(v74, v99);
					v102 = any(&v100);
					if v102 {
						'b16: {
							v107 = lda_u32(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 2]))), v100);
							v108 = bsl_r(v100, v107, splat(0u32 as u32));
							v110 = bsl_w(v100, cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
							v114 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v100);
							v115 = bsl_r(v100, v114, splat(0u32 as u32));
							v119 = cne_r(and_r(ceq_r(v115, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v120 = and_r(v100, v119);
							v121 = bic_r(v100, v119);
							v122 = bsl_w(v120, v110, splat64(0u64 as u64));
							v123 = any(&v121);
							if v123 {
								'b19: {
									v137 = cne_r(and_r(ceq_r(v115, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
									v138 = and_r(v121, v137);
									v139 = bic_r(v121, v137);
									v142 = bsl_w(v138, sx64(v108), splat64(0u64 as u64));
									v143 = any(&v139);
									if v143 {
										'b21: {
											v153 = bsl_r(v139, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v115.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
											v156 = lda_u32(add64(a0, cat_w(v153, R([vdupq_n_u32(0); 2]))), v139);
											v157 = bsl_r(v139, v156, splat(0u32 as u32));
											if v143 {
												(v163, v164, v165, v166, v167, v168, v169, v170) = (v139, splat(0u32 as u32), v157, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), v9);
												'l20: loop {
													'b26: {
														v174 = cne_r(and_r(clt_r(v164, v165), splat(1)), splat((0i64 as i32) as u32));
														v175 = and_r(v163, v174);
														v176 = bic_r(v163, v174);
														v177 = any(&v175);
														if v177 {
															v185 = add_r(v164, R(core::array::from_fn(|r| vshlq_u32(sub_r(v165, v164).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
															v187 = bsl_r(v175, R(core::array::from_fn(|r| vshlq_u32(v185.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v166);
															v192 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, v187), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
															v194 = and_r(cle_r(v192, a3), splat(1));
															v195 = add_r(v185, splat(1u32 as u32));
															v197 = cne_r(v194, splat((0i64 as i32) as u32));
															v198 = and_r(v175, v197);
															v199 = bic_r(v175, v197);
															v201 = bsl_r(v199, v164, bsl_r(v198, v195, v167));
															v203 = bsl_r(v199, v185, bsl_r(v198, v165, v168));
															v204 = bsl_r(v175, v201, v164);
															v205 = bsl_r(v175, v203, v165);
															(v208, v209, v210, v211, v212) = (v204, v205, v187, v201, v203);
															break 'b26;
														} else {
															(v208, v209, v210, v211, v212) = (v164, v165, v166, v167, v168);
															break 'b26;
														}
													}
													v213 = bsl_r(v176, v208, v169);
													v214 = orr_r(v170, v176);
													v215 = bic_r(v163, v214);
													v216 = any(&v215);
													if v216 {
														(v163, v164, v165, v166, v167, v168, v169, v170) = (v215, v208, v209, v210, v211, v212, v213, v214);
														continue 'l20;
													} else {
														v179 = v213;
														break 'b21;
													}
												}
											} else {
												v179 = splat(0u32 as u32);
												break 'b21;
											}
										}
										if v143 {
											v225 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v139);
											v229 = bsl_w(v139, orr_r(shl64(cat_w(v225, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v110), v142);
											v160 = v229;
											break 'b19;
										} else {
											v160 = v142;
											break 'b19;
										}
									} else {
										v160 = v142;
										break 'b19;
									}
								}
								v161 = bsl_w(v121, v160, v122);
								v146 = v161;
								break 'b16;
							} else {
								v146 = v122;
								break 'b16;
							}
						}
						v147 = bsl_w(v100, v146, splat64(0u64 as u64));
						v126 = v147;
						break 'b13;
					} else {
						v126 = splat64(0u64 as u64);
						break 'b13;
					}
				}
				v129 = lda_u64(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 2]))), v101);
				v131 = bsl_w(v74, bsl_w(v101, v129, v126), v88);
				v79 = v131;
				break 'b5;
			} else {
				v79 = v88;
				break 'b5;
			}
		} else {
			v77 = i9ea3b8bc3a96a8d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v23, a1, a2, a3);
			v79 = v77;
			break 'b5;
		}
	}
	return v79;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn i367b52ef728eb0a8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `merge_enc_items_n`, called.
pub(super) unsafe fn i36a047b5babbf3cf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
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
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		} else {
			ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 25088, 104);
		v39 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v40 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v39);
		v41 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
		v43 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(4u64 as u64)), v2);
		v46 = fla(cx.fp as u64 + 28416, 104);
		v48 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v49 = bic_r(v2, v48);
		v50 = (l64(v8)[first(&v2)] as u64);
		v52 = eq64(v8, splat64(v50 as u64));
		v53 = bic_r(v2, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v40 as u64), v8, v45);
			v58 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		} else {
			i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v40, v50, v45);
			v62 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		}
	}
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v67 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
	v71 = cne_r(v69, splat(0u32 as u32));
	v72 = bic_r(v2, v71);
	v73 = fla(cx.fp as u64 + 25188, 104);
	v74 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v75 = fla(cx.fp as u64 + 25176, 104);
	v76 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
	return bsl_r(v72, mul_r(v74, v76), splat(0u32 as u32));
}

/// `ukl_stc_window`, called.
pub(super) unsafe fn i36ce96488765b98f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v31: u64;
	let mut v37: u64;
	let mut v35: u64;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	v3 = k;
	v12 = (l64(a0)[first(&v3)] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v3, v14);
	v16 = any(&v15);
	if v16 {
		'b5: {
			v19 = add64(a0, a1);
			v23 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
			v25 = sub64(v19, cat_w(v23, R([vdupq_n_u32(0); 2])));
			v26 = mul_r(v23, splat(8u32 as u32));
			if ((a3 >= 64u32)) {
				v31 = (!0u64);
				v37 = v31;
				break 'b5;
			} else {
				v35 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
				v37 = v35;
				break 'b5;
			}
		}
		v38 = and_r(a2, splat64(v37 as u64));
		v39 = lda_u64(v25, v3);
		v40 = cat_w(v26, R([vdupq_n_u32(0); 2]));
		v43 = and_r(v39, mvn_r(shlv64(splat64(v37 as u64), and_r(lo::<2, 4>(v40), splat(63)))));
		sta_u64(v25, v3, orr_r(v43, shlv64(v38, and_r(lo::<2, 4>(v40), splat(63)))));
		v47 = cne_r(v26, splat(0u32 as u32));
		v51 = and_r(v47, cgt_r(add_r(v26, splat(a3 as u32)), splat(64u32 as u32)));
		v52 = and_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = sub_r(splat(64u32 as u32), v26);
			v56 = add64(v25, splat64(8u64 as u64));
			v57 = lda_u64(v56, v52);
			v58 = cat_w(v55, R([vdupq_n_u32(0); 2]));
			v61 = and_r(v57, mvn_r(shrv64(splat64(v37 as u64), and_r(lo::<2, 4>(v58), splat(63)))));
			sta_u64(v56, v52, orr_r(v61, shrv64(v38, and_r(lo::<2, 4>(v58), splat(63)))));
			return ;
		} else {
			return ;
		}
	} else {
		ic3092915afdacaf5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
		return ;
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn i36dc0a4056ada563(cx: Cx) {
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
	i01360a85fe78f6f1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe fn i36e66592074a9474(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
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
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `enc_open`, called.
pub(super) unsafe fn i373421e5c12c7e0f(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v67: u32;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v204: R<4>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v213: R<4>;
	let mut v217: u64;
	let mut v83: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v91: R<2>;
	let mut v103: bool;
	let mut v247: bool;
	let mut v98: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v120: R<2>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v255: R<2>;
	let mut v267: bool;
	let mut v127: R<2>;
	let mut v134: bool;
	let mut v262: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v275: R<2>;
	let mut v287: bool;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v282: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v312: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v297: R<2>;
	let mut v301: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v165: bool;
	let mut v319: R<2>;
	let mut v324: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v195: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v184: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v334: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v355: bool;
	let mut v191: R<2>;
	let mut v350: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v375: R<2>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v357: R<2>;
	let mut v365: R<2>;
	let mut v386: R<2>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v28 = (l64(a0)[first(&v3)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = add64(a0, splat64(184u64 as u64));
				v35 = lda_u64(v34, v3);
				v37 = lda_u32(add64(v35, splat64(0u64 as u64)), v3);
				v39 = cgt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v3, v39);
				v41 = bsl_r(v40, splat(1u32 as u32), v37);
				v42 = lda_u64(v34, v3);
				v44 = lda_u32(add64(v42, splat64(12u64 as u64)), v3);
				v46 = ceq_r(v44, splat(2u32 as u32));
				v47 = and_r(v3, v46);
				v48 = any(&v47);
				if v48 {
					'b9: {
						v56 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
						if ((v56 > 1u32)) {
							v67 = v56;
							break 'b9;
						} else {
							v67 = 1u32;
							break 'b9;
						}
					}
					v68 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 16u32, 4u32);
					v69 = mul_r(splat(24u32 as u32), v41);
					v70 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v69, 4u32);
					v71 = ceq_r(v68, splat(4294967295u32 as u32));
					v74 = orr_r(v71, ceq_r(v70, splat(4294967295u32 as u32)));
					v75 = and_r(v47, v74);
					v76 = bic_r(v47, v75);
					v77 = any(&v76);
					if v77 {
						(v81, v82) = (v76, splat(0u32 as u32));
						'l16: loop {
							'b24: {
								v83 = any(&v81);
								if v83 {
									v86 = clt_r(v82, splat(16u32 as u32));
									v87 = and_r(v81, v86);
									v88 = any(&v87);
									if v88 {
										v91 = add_r(v68, v82);
										{ let i = words2(v91); stj_u32(v87, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v88 {
											v98 = bsl_r(v87, add_r(v82, splat(4u32 as u32)), v82);
											(v81, v82) = (v87, v98);
											continue 'l16;
										} else {
											(v101, v102) = (v76, splat(0u32 as u32));
											break 'b24;
										}
									} else {
										(v101, v102) = (v76, splat(0u32 as u32));
										break 'b24;
									}
								} else {
									(v101, v102) = (v76, splat(0u32 as u32));
									break 'b24;
								}
							}
							'l24: loop {
								'b34: {
									v103 = any(&v101);
									if v103 {
										v115 = clt_r(v102, v69);
										v116 = and_r(v101, v115);
										v117 = any(&v116);
										if v117 {
											v120 = add_r(v70, v102);
											{ let i = words2(v120); stj_u32(v116, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v117 {
												v127 = bsl_r(v116, add_r(v102, splat(4u32 as u32)), v102);
												(v101, v102) = (v116, v127);
												continue 'l24;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
								v105 = add_r(v68, splat(0u32 as u32));
								{ let i = words2(v105); stj_u32(v76, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v109 = add_r(v68, splat(4u32 as u32));
								{ let i = words2(v109); stj_u32(v76, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v130, v131, v132, v133) = (v76, splat(0u32 as u32), splat(4294967295u32 as u32), v75);
								'l40: loop {
									'b52: {
										v134 = any(&v130);
										if v134 {
											v142 = clt_r(v131, v37);
											v143 = and_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												'b65: {
													v148 = add_r(v70, mul_r(v131, splat(24u32 as u32)));
													v149 = 64u32.wrapping_mul(v67);
													v150 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a3, 1u32, v149, 8u32);
													v152 = ceq_r(v150, splat(4294967295u32 as u32));
													v153 = and_r(v143, v152);
													v154 = bsl_r(v153, splat(4294967295u32 as u32), v132);
													v155 = orr_r(v133, v153);
													v156 = bic_r(v143, v155);
													v157 = any(&v156);
													if v157 {
														(v163, v164) = (v156, splat(0u32 as u32));
														'l64: loop {
															'b77: {
																v165 = any(&v163);
																if v165 {
																	v179 = clt_r(v164, splat(v149 as u32));
																	v180 = and_r(v163, v179);
																	v181 = any(&v180);
																	if v181 {
																		v184 = add_r(v150, v164);
																		{ let i = words2(v184); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if v181 {
																			v191 = bsl_r(v180, add_r(v164, splat(4u32 as u32)), v164);
																			(v163, v164) = (v180, v191);
																			continue 'l64;
																		} else {
																			break 'b77;
																		}
																	} else {
																		break 'b77;
																	}
																} else {
																	break 'b77;
																}
															}
															v167 = add_r(v148, splat(0u32 as u32));
															{ let i = words2(v167); stj_u32(v156, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v171 = add_r(v148, splat(8u32 as u32));
															{ let i = words2(v171); stj_u32(v156, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v156, a1, add_r(v148, splat(16u32 as u32)), v150, v56, 8u32);
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												if v157 {
													v195 = bsl_r(v156, add_r(v131, splat(1u32 as u32)), v131);
													(v130, v131, v132, v133) = (v156, v195, v154, v155);
													continue 'l40;
												} else {
													(v136, v137) = (v155, v154);
													break 'b52;
												}
											} else {
												(v136, v137) = (v133, v132);
												break 'b52;
											}
										} else {
											(v136, v137) = (v133, v132);
											break 'b52;
										}
									}
									v138 = bic_r(v76, v136);
									v139 = any(&v138);
									if v139 {
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v138, a1, add_r(v68, splat(8u32 as u32)), v70, v37, 4u32);
										v200 = bsl_r(v138, v68, v137);
										v201 = orr_r(v136, v138);
										(v60, v61) = (v201, v200);
										break 'b8;
									} else {
										(v60, v61) = (v136, v137);
										break 'b8;
									}
								}
							}
						}
					} else {
						(v60, v61) = (v75, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v60, v61) = (v8, splat(v11 as u32));
					break 'b8;
				}
			}
			v62 = bic_r(v3, v60);
			v63 = any(&v62);
			if v63 {
				'b17: {
					v204 = fla(cx.fp as u64 + 8192, 216);
					v205 = (l64(a0)[first(&v62)] as u64);
					v207 = eq64(a0, splat64(v205 as u64));
					v208 = bic_r(v62, v207);
					v209 = any(&v208);
					if v209 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a0);
						v213 = fla(cx.fp as u64 + 32768, 216);
						cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 32768), &v62, 216);
						break 'b17;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, v205);
						v217 = (cx.fp as u64 + 32768);
						cpy(at((cx.fp as u64 + 8192), iota(0), 216), [(v217 as u64); 8], &v62, 216);
						break 'b17;
					}
				}
				v221 = ld_u32(((cx.fp as u64 + 8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
				v223 = cgt_r(v221, splat(1u32 as u32));
				v224 = bic_r(v62, v223);
				v225 = bsl_r(v224, splat(1u32 as u32), v221);
				v226 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, 112u32, 8u32);
				v227 = mul_r(splat(136u32 as u32), v41);
				v228 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v227, 8u32);
				v229 = mul_r(splat(200u32 as u32), v225);
				v230 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v229, 8u32);
				v231 = ceq_r(v226, splat(4294967295u32 as u32));
				v233 = orr_r(v231, ceq_r(v228, splat(4294967295u32 as u32)));
				v236 = orr_r(v233, ceq_r(v230, splat(4294967295u32 as u32)));
				v237 = and_r(v62, v236);
				v238 = bsl_r(v237, splat(4294967295u32 as u32), v61);
				v239 = orr_r(v60, v237);
				v240 = bic_r(v62, v239);
				v241 = any(&v240);
				if v241 {
					(v245, v246) = (v240, splat(0u32 as u32));
					'l25: loop {
						'b37: {
							v247 = any(&v245);
							if v247 {
								v250 = clt_r(v246, splat(112u32 as u32));
								v251 = and_r(v245, v250);
								v252 = any(&v251);
								if v252 {
									v255 = add_r(v226, v246);
									{ let i = words2(v255); stj_u32(v251, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v252 {
										v262 = bsl_r(v251, add_r(v246, splat(4u32 as u32)), v246);
										(v245, v246) = (v251, v262);
										continue 'l25;
									} else {
										(v265, v266) = (v240, splat(0u32 as u32));
										break 'b37;
									}
								} else {
									(v265, v266) = (v240, splat(0u32 as u32));
									break 'b37;
								}
							} else {
								(v265, v266) = (v240, splat(0u32 as u32));
								break 'b37;
							}
						}
						'l37: loop {
							'b49: {
								v267 = any(&v265);
								if v267 {
									v270 = clt_r(v266, v227);
									v271 = and_r(v265, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v228, v266);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v266, splat(4u32 as u32)), v266);
											(v265, v266) = (v271, v282);
											continue 'l37;
										} else {
											(v285, v286) = (v240, splat(0u32 as u32));
											break 'b49;
										}
									} else {
										(v285, v286) = (v240, splat(0u32 as u32));
										break 'b49;
									}
								} else {
									(v285, v286) = (v240, splat(0u32 as u32));
									break 'b49;
								}
							}
							'l49: loop {
								'b63: {
									v287 = any(&v285);
									if v287 {
										v307 = clt_r(v286, v229);
										v308 = and_r(v285, v307);
										v309 = any(&v308);
										if v309 {
											v312 = add_r(v230, v286);
											{ let i = words2(v312); stj_u32(v308, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v309 {
												v319 = bsl_r(v308, add_r(v286, splat(4u32 as u32)), v286);
												(v285, v286) = (v308, v319);
												continue 'l49;
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									} else {
										break 'b63;
									}
								}
								v290 = clt_r(v37, splat(8u32 as u32));
								v291 = bic_r(v240, v290);
								v292 = bsl_r(v291, splat(8u32 as u32), v37);
								v293 = add_r(v226, splat(0u32 as u32));
								{ let i = words2(v293); stj_u32(v240, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v297 = add_r(v226, splat(4u32 as u32));
								{ let i = words2(v297); stj_u32(v240, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v301 = add_r(v226, splat(8u32 as u32));
								{ let i = words2(v301); stj_u32(v240, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v322, v323) = (v240, splat(0u32 as u32));
								'l68: loop {
									'b80: {
										v324 = any(&v322);
										if v324 {
											v327 = clt_r(v323, v292);
											v328 = and_r(v322, v327);
											v329 = any(&v328);
											if v329 {
												v334 = add64(add64(splat64(a1 as u64), cat_w(v226, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
												v337 = add64(v334, cat_w(mul_r(splat(2u32 as u32), v323), R([vdupq_n_u32(0); 2])));
												v338 = lda_u64(v34, v328);
												v342 = lda_u8(add64(v338, cat_w(add_r(splat(48u32 as u32), v323), R([vdupq_n_u32(0); 2]))), v328);
												sta_u16(v337, v328, v342);
												v345 = bic_r(v328, v239);
												v346 = any(&v345);
												if v346 {
													v350 = bsl_r(v345, add_r(v323, splat(1u32 as u32)), v323);
													(v322, v323) = (v345, v350);
													continue 'l68;
												} else {
													(v353, v354) = (v240, splat(0u32 as u32));
													break 'b80;
												}
											} else {
												(v353, v354) = (v240, splat(0u32 as u32));
												break 'b80;
											}
										} else {
											(v353, v354) = (v240, splat(0u32 as u32));
											break 'b80;
										}
									}
									'l80: loop {
										'b89: {
											v355 = any(&v353);
											if v355 {
												v368 = clt_r(v354, v221);
												v369 = and_r(v353, v368);
												v370 = any(&v369);
												if v370 {
													v375 = add_r(add_r(v230, mul_r(v354, splat(200u32 as u32))), splat(0u32 as u32));
													v377 = add64(splat64(a1 as u64), cat_w(v375, R([vdupq_n_u32(0); 2])));
													v378 = lda_u64(v34, v369);
													v379 = i110ea30c6984e83b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v369, v378, v354);
													{ let i = words2(v375); stj_u32(v369, v379, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = bic_r(v369, v239);
													v382 = any(&v381);
													if v382 {
														v386 = bsl_r(v381, add_r(v354, splat(1u32 as u32)), v354);
														(v353, v354) = (v381, v386);
														continue 'l80;
													} else {
														break 'b89;
													}
												} else {
													break 'b89;
												}
											} else {
												break 'b89;
											}
										}
										v357 = add_r(v226, splat(12u32 as u32));
										{ let i = words2(v357); stj_u32(v240, v221, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(32u32 as u32)), v228, v37, 8u32);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(40u32 as u32)), v230, v221, 8u32);
										v365 = bsl_r(v240, v226, v238);
										v52 = v365;
										break 'b5;
									}
								}
							}
						}
					}
				} else {
					v52 = v238;
					break 'b5;
				}
			} else {
				v52 = v61;
				break 'b5;
			}
		} else {
			v50 = i7efe95c3947635db(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v28, a1, a2, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `layer_part_rows`, called.
pub(super) unsafe fn i37982f443cc4ee3d(cx: Cx, k: R<2>, a0: u64, a1: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla(cx.fp as u64 + 2816, 8);
		zrob((cx.fp as u64 + 2816), &v1, 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 2820, 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = ic2bd5be335be9a57(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla(cx.fp as u64 + 3584, 8);
						cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words2(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<2, 4>(v53))), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
					v59 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words2(iota(0)); stj_u32(v50, add_r(v58, (lo::<2, 4>(v59))), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla(cx.fp as u64 + 3584, 8);
					cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla(cx.fp as u64 + 3584, 8);
	cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 2816), &v1, 8);
	return ;
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i37fe3bb7b703ff8c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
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
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v45: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `rl_head`, called.
pub(super) unsafe fn i3808afbac743e7f1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

