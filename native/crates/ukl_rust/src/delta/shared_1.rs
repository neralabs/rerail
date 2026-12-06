//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encsum`, called.
pub(super) unsafe fn i0015feff45d11858(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	v0 = k;
	v8 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v13); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i1b87272c6df557d1(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v26 = (l64(v15)[first(&v22) & 7] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				i35104cf23de65895(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v22, v15, v14, v8, v12);
				v34 = fla((cx.fp as u64).wrapping_add(19456), 32);
				cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			} else {
				ie359d4a8b574b9b8(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v22, v26, v14, v8, v12);
				v38 = fla((cx.fp as u64).wrapping_add(19456), 32);
				cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla((cx.fp as u64).wrapping_add(14336), 104);
		cpy(at((cx.fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla((cx.fp as u64).wrapping_add(14376), 104);
		v44 = ld_u32(((cx.fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v45 = fla((cx.fp as u64).wrapping_add(14432), 104);
		v46 = ld_u32(((cx.fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		id4239e8418eab6ae(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v22, a0, v25, add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_end`, called.
pub(super) unsafe fn i002cd1be0b40ac93(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = i24ca26025a4d5650(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
		v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v9 < v14)) {
			v19 = v9;
			break 'b3;
		} else {
			v19 = v14;
			break 'b3;
		}
	}
	'b6: {
		v20 = i24ca26025a4d5650(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
		v21 = i7578ca042beff589(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a1, a2, 2u32, a3);
		v23 = v20.wrapping_add(((v21 as u32)));
		if ((v23 < v19)) {
			v28 = v19;
			break 'b6;
		} else {
			v28 = v23;
			break 'b6;
		}
	}
	'b9: {
		v29 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v28 < v29)) {
			v34 = v28;
			break 'b9;
		} else {
			v34 = v29;
			break 'b9;
		}
	}
	return v34;
}

/// `chg_counted`, called.
pub(super) unsafe fn i0042019939b27807(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v37: bool;
	let mut v61: bool;
	let mut v41: u32;
	let mut v49: u32;
	let mut v57: u32;
	let mut v59: bool;
	let mut v64: bool;
	'b3: {
		v2 = k;
		v15 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v23 = 2784u32.wrapping_add(16u32.wrapping_mul(a1));
		v27 = (((v15.wrapping_add(((v23.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (v27 == 0u32);
		if v28 {
			v33 = (((v15.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (v33 > 0u32);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v28;
			break 'b3;
		}
	}
	'b6: {
		if ((!v37)) {
			v61 = false;
			break 'b6;
		} else {
			v41 = 2u32.wrapping_mul(v17);
			v49 = (((v15.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v41.wrapping_add(v19.wrapping_mul(0u32)).wrapping_add(a1))) as u64))) as u64)) as *const u32).read_unaligned();
			v57 = (((v15.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v41.wrapping_add(v19.wrapping_mul(6u32)).wrapping_add(v49))) as u64))) as u64)) as *const u32).read_unaligned();
			v59 = (((v57 & 8u32)) == 0u32);
			if v59 {
				v64 = (((v57 & 16u32)) != 0u32);
				v61 = v64;
				break 'b6;
			} else {
				v61 = v59;
				break 'b6;
			}
		}
	}
	return v61;
}

/// `px_hash_row`, called.
pub(super) unsafe fn i008d8d012ac38928(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, splat(v18 as u32));
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<2, 4>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<2, 4>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `merge_count_items_inner`, called.
pub(super) unsafe fn i00a5c55c4c89a95b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<4>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v152: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<4>;
	let mut v163: u64;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: u32;
	let mut v180: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 7] as u64);
				v71 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v62, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v62, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v62, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v62, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v116, 176);
								v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v150 = (l64(v147)[first(&v116) & 7] as u64);
								i75ef08ba90d77e6a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v143, v146, false);
								v152 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v152 as u64); 8], &v116, 216);
								v155 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v156 = bsl_r(v116, v155, v85);
								v157 = v143.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v158);
								v160 = (words2(v156)[first(&v116) & 7] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 8], &v116, 64);
								v166 = ld_u32(((cx.fp as u64).wrapping_add(43776).wrapping_add(12u64)) as *const u8, iota(0), 64);
								v167 = bsl_r(v116, v166, v86);
								v168 = (((v157 as u64)) as *const u32).read_unaligned();
								v169 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v168);
								v170 = (words2(v167)[first(&v116) & 7] as u32);
								(v173, v174, v175) = (v170, v156, v167);
								break 'b25;
							} else {
								(v173, v174, v175) = (v45, v85, v86);
								break 'b25;
							}
						}
						v177 = (words2(bsl_r(v138, splat(0u32 as u32), splat(v173 as u32)))[first(&v62) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v93, a3, v177);
						if v63 {
							v180 = v84.wrapping_add(1u32);
							if v63 {
								if ((v180 < v48)) {
									(v84, v85, v86) = (v180, v174, v175);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `scan_item`, called.
pub(super) unsafe fn i00ba93297d80fef4(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v206: R<4>;
	let mut v210: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla((cx.fp as u64).wrapping_add(1304), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(1305), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1308), 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(1280), 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla((cx.fp as u64).wrapping_add(2304), 24);
			v37 = (l64(v35)[first(&v30) & 7] as u64);
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla((cx.fp as u64).wrapping_add(11264), 24);
			cpyb((cx.fp as u64).wrapping_add(2304), (cx.fp as u64).wrapping_add(11264), &v30, 24);
			cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v30, 24);
			v42 = fla((cx.fp as u64).wrapping_add(7680), 32);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v50 = sub_r(a4, a3);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla((cx.fp as u64).wrapping_add(1280), 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla((cx.fp as u64).wrapping_add(9472), 24);
				zrob((cx.fp as u64).wrapping_add(9472), &v57, 24);
				{ let i = words2(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla((cx.fp as u64).wrapping_add(9480), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla((cx.fp as u64).wrapping_add(9484), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla((cx.fp as u64).wrapping_add(9488), 24);
				{ let i = words2(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla((cx.fp as u64).wrapping_add(10240), 24);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v57, 24);
				v74 = fla((cx.fp as u64).wrapping_add(2816), 24);
				cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v57, 24);
				cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v57, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla((cx.fp as u64).wrapping_add(7680), 32);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v57, 32);
				v80 = orr_r(v46, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v46;
				break 'b8;
			}
		}
		v84 = bic_r(v47, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla((cx.fp as u64).wrapping_add(1280), 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla((cx.fp as u64).wrapping_add(9472), 24);
					zrob((cx.fp as u64).wrapping_add(9472), &v89, 24);
					{ let i = words2(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla((cx.fp as u64).wrapping_add(9480), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla((cx.fp as u64).wrapping_add(9484), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla((cx.fp as u64).wrapping_add(9488), 24);
					{ let i = words2(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla((cx.fp as u64).wrapping_add(10240), 24);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v89, 24);
					v107 = fla((cx.fp as u64).wrapping_add(2816), 24);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v89, 24);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v89, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words2(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words2(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla((cx.fp as u64).wrapping_add(1280), 32);
						v152 = fla((cx.fp as u64).wrapping_add(9472), 24);
						zrob((cx.fp as u64).wrapping_add(9472), &v147, 24);
						{ let i = words2(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla((cx.fp as u64).wrapping_add(9480), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla((cx.fp as u64).wrapping_add(9484), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla((cx.fp as u64).wrapping_add(9488), 24);
						{ let i = words2(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla((cx.fp as u64).wrapping_add(10240), 24);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v147, 24);
						v163 = fla((cx.fp as u64).wrapping_add(3840), 24);
						cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(10240), &v147, 24);
						cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(3840), iota(0), 24), &v147, 24);
						v166 = fla((cx.fp as u64).wrapping_add(7680), 32);
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					'b23: {
						v175 = fla((cx.fp as u64).wrapping_add(3840), 56);
						v176 = fla((cx.fp as u64).wrapping_add(5632), 56);
						v177 = (l64(a0)[first(&v172) & 7] as u64);
						v179 = eq64(a0, splat64(v177 as u64));
						v180 = bic_r(v172, v179);
						v181 = any(&v180);
						if v181 {
							id8551a92bee3e496(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
							v185 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						} else {
							iee5f879c5de2ac29(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, v177, v121);
							v189 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(5632), &v172, 56);
					v193 = and_r(v172, v131);
					v194 = bic_r(v172, v131);
					v195 = fla((cx.fp as u64).wrapping_add(3890), 56);
					v196 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v197 = and_r(v196, splat(1));
					v198 = fla((cx.fp as u64).wrapping_add(3888), 56);
					v199 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v194, and_r(v199, splat(1)), v197), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v206 = fla((cx.fp as u64).wrapping_add(1280), 32);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v194, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v210 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v172, 32);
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

/// `po_walk`, called.
#[inline(never)]
pub(super) unsafe fn i00c71e61ac9786d8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<4>, a7: bool, a8: R<4>) -> R<2> {
	let mut v7: R<2>;
	let mut v21: R<2>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<4>;
	let mut v58: u32;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v64: R<2>;
	let mut v70: bool;
	let mut v103: bool;
	let mut v72: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v128: bool;
	let mut v701: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v150: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v708: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v712: u64;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v309: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v307: R<2>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v732: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v277: u32;
	let mut v333: bool;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v335: R<2>;
	let mut v734: u32;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v346: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v380: R<2>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v251: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<4>;
	let mut v639: R<4>;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v375: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<4>;
	let mut v656: R<4>;
	let mut v658: R<4>;
	let mut v659: R<4>;
	let mut v662: R<4>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v663: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v615: u32;
	let mut v668: R<4>;
	let mut v671: R<2>;
	let mut v675: R<4>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v685: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v505: R<4>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v691: R<4>;
	let mut v693: R<4>;
	let mut v695: R<4>;
	let mut v697: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v558: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v568: R<2>;
	let mut v559: R<2>;
	let mut v599: R<2>;
	let mut v602: R<4>;
	let mut v604: R<4>;
	let mut v606: R<4>;
	let mut v608: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v572: R<4>;
	let mut v574: R<4>;
	let mut v575: R<4>;
	let mut v576: R<4>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<4>;
	let mut v584: R<4>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v570: R<2>;
	let mut v597: R<2>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 2]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v44 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v45 = add64(a1, splat64(52u64 as u64));
		v46 = lda_u32(v45, v7);
		v48 = ceq_r(v46, splat(64u32 as u32));
		v49 = bic_r(v7, v48);
		v50 = lda_u32(v45, v49);
		v54 = bsl_w(v49, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v50, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v58 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v58 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v64 = add_r(v44, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v64, splat(4u32.wrapping_mul(v58) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v70 = any(&v7);
				if v70 {
					v72 = v58.wrapping_add(1u32);
					if v70 {
						if ((v72 < 64u32)) {
							v58 = v72;
							continue 'l3;
						} else {
							(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v103 = any(&v80);
			if v103 {
				v109 = ne64(v81, v54);
				v110 = and_r(v80, v109);
				v111 = any(&v110);
				if v111 {
					(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v110, 0u32, v81, v82, v83, v84, v85, v86, v87, v88, v89, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v128 = any(&v116);
							if v128 {
								v143 = lda_u32(v45, v116);
								v145 = clt_r(splat(v117 as u32), v143);
								v146 = and_r(v116, v145);
								v147 = any(&v146);
								if v147 {
									'b37: {
										v150 = (v117 as u64);
										v154 = ne64(and_r(shr64(v118, (v150 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v155 = and_r(v146, v154);
										v156 = bic_r(v146, v155);
										v157 = bic_r(v156, v119);
										v158 = any(&v157);
										if v158 {
											'b43: {
												v161 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v162 = i907514ec1bc7ae68(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v157, a0, a1, splat(v117 as u32), v118, v161);
												v163 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(4 * r))));
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = i53f83ac337f9aa0d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v166, a0, a1, splat(v117 as u32), v118);
													v185 = bsl_r(v166, ceq_r(v183, R([vdupq_n_u32(0); 2])), v164);
													v188 = v185;
													break 'b43;
												} else {
													v188 = v164;
													break 'b43;
												}
											}
											v189 = v188;
											v190 = and_r(v157, v189);
											v191 = orr_r(v155, v190);
											v192 = bic_r(v157, v191);
											v193 = bic_r(v192, v119);
											v194 = any(&v193);
											if v194 {
												v196 = fla((cx.fp as u64).wrapping_add(13312), 48);
												v197 = fla((cx.fp as u64).wrapping_add(29440), 48);
												ie96c6b1657f627f0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v193, a0, a1, splat(v117 as u32), v118, v197);
												v199 = fla((cx.fp as u64).wrapping_add(31232), 48);
												cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(29440), &v193, 48);
												v201 = fla((cx.fp as u64).wrapping_add(14848), 48);
												cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(31232), &v193, 48);
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v193, 48);
												v205 = ld_u64(((cx.fp as u64).wrapping_add(14848).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v207 = ld_u64(((cx.fp as u64).wrapping_add(14848).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v209 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v211 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v212 = bsl_w(v193, v205, v120);
												v213 = bsl_w(v193, v207, v121);
												v214 = bsl_r(v193, v209, v122);
												v215 = bsl_r(v193, v211, v123);
												v217 = ceq_r(v215, splat(0u32 as u32));
												v218 = and_r(v193, v217);
												v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v124);
												v220 = orr_r(v119, v218);
												v221 = bic_r(v193, v191);
												v222 = bic_r(v221, v220);
												v223 = any(&v222);
												if v223 {
													'b69: {
														v226 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v222, v196, v125, v126);
														v227 = bsl_w(v222, v226, v125);
														v228 = ge64(splat64(4294967295u64 as u64), v126);
														v231 = and_r(v228, ge64(splat64(4294967295u64 as u64), v212));
														v232 = and_r(v222, v231);
														v234 = shr64(mul64(v126, v212), (16u64 as u32) % 64);
														v235 = bic_r(v222, v191);
														v236 = bic_r(v235, v232);
														v237 = any(&v236);
														if v237 {
															v241 = ge64(v126, v212);
															v242 = bic_r(v236, v241);
															v243 = bsl_w(v242, v212, v126);
															v244 = bsl_w(v242, v126, v212);
															v246 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v236, shr64(v243, (16u64 as u32) % 64), v244);
															v247 = bsl_w(v236, v246, v234);
															v250 = v247;
															break 'b69;
														} else {
															v250 = v234;
															break 'b69;
														}
													}
													'b81: {
														v251 = bsl_w(v222, v250, v126);
														if a7 {
															v256 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v256, v222, and_r(v214, splat(0xff)));
															v259 = add_r(v44, splat(152u32 as u32));
															v263 = add64(a6, cat_w(add_r(v259, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 2])));
															v265 = lt64(splat64(4294967295u64 as u64), v213);
															v266 = bic_r(v222, v265);
															sta_u32(v263, v222, bsl_r(v266, (lo::<2, 4>(v213)), splat(4294967295u32 as u32)));
															break 'b81;
														} else {
															break 'b81;
														}
													}
													v274 = bsl_w(v222, orr_r(v118, splat64(1u64.wrapping_shl(v150 as u32) as u64)), v118);
													v275 = bsl_r(v222, splat(if true { u32::MAX } else { 0 }), v127);
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v274, v212, v213, v214, v215, v219, v227, v251, v275);
													break 'b37;
												} else {
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v118, v212, v213, v214, v215, v219, v125, v126, v127);
													break 'b37;
												}
											} else {
												(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
												break 'b37;
											}
										} else {
											(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
											break 'b37;
										}
									}
									v180 = bic_r(v146, v170);
									v181 = any(&v180);
									if v181 {
										v277 = v117.wrapping_add(1u32);
										(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v180, v277, v171, v170, v172, v173, v174, v175, v176, v177, v178, v179);
										continue 'l16;
									} else {
										(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v170, v179, v172, v173, v171, v176, v177, v178, v174, v175);
										break 'b26;
									}
								} else {
									(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
									break 'b26;
								}
							} else {
								(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
								break 'b26;
							}
						}
						'b40: {
							v140 = bic_r(v110, v130);
							v141 = any(&v140);
							if v141 {
								v280 = v131;
								v281 = and_r(v140, v280);
								v282 = bic_r(v140, v281);
								v283 = bic_r(v282, v130);
								v284 = any(&v283);
								if v284 {
									v309 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words2(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v311 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words2(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v313 = bsl_w(v283, splat64(0u64 as u64), v90);
									v314 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words2(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v316 = bsl_w(v283, splat64(0u64 as u64), v132);
									v317 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words2(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v319 = bsl_w(v283, splat64(0u64 as u64), v91);
									v320 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words2(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v322 = bsl_w(v283, splat64(0u64 as u64), v133);
									v323 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words2(iota(0)); stj_u32(v283, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v325 = bsl_r(v283, splat(0u32 as u32), v92);
									v326 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words2(iota(0)); stj_u32(v283, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v330, v331, v332) = (v283, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v333 = any(&v330);
											if v333 {
												v337 = lda_u32(v45, v330);
												v338 = clt_r(splat(v331 as u32), v337);
												v341 = and_r(v338, ceq_r(v332, R([vdupq_n_u32(0); 2])));
												v342 = and_r(v330, v341);
												v343 = any(&v342);
												if v343 {
													'b70: {
														v346 = (v331 as u64);
														v349 = eq64(and_r(shr64(v134, (v346 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v350 = v349;
														v351 = and_r(v342, v350);
														v352 = any(&v351);
														if v352 {
															v355 = i551a41cb2c412394(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v351, a0, a1, splat(v331 as u32));
															v356 = bsl_r(v351, v355, v349);
															v359 = v356;
															break 'b70;
														} else {
															v359 = v349;
															break 'b70;
														}
													}
													'b82: {
														v360 = v359;
														v361 = and_r(v342, v360);
														v362 = any(&v361);
														if v362 {
															v364 = i53f83ac337f9aa0d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v361, a0, a1, splat(v331 as u32), v134);
															v365 = bsl_r(v361, v364, v359);
															v368 = v365;
															break 'b82;
														} else {
															v368 = v359;
															break 'b82;
														}
													}
													v369 = v368;
													v370 = and_r(v342, v369);
													v371 = bsl_r(v370, splat(if true { u32::MAX } else { 0 }), v332);
													v372 = bic_r(v342, v130);
													v373 = any(&v372);
													if v373 {
														v375 = v331.wrapping_add(1u32);
														(v330, v331, v332) = (v372, v375, v371);
														continue 'l46;
													} else {
														v335 = v371;
														break 'b58;
													}
												} else {
													v335 = v332;
													break 'b58;
												}
											} else {
												v335 = v332;
												break 'b58;
											}
										}
										'b72: {
											if v284 {
												(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v283, 0u32, v130, v93, v94, v95, v96, v97, v98, v99, v135, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v313, v316, v319, v322, v325);
												'l71: loop {
													'b83: {
														v397 = ceq_r(a3, splat(2u32 as u32));
														v398 = and_r(v378, v397);
														v399 = bic_r(v378, v397);
														v401 = lda_u64(add64(a1, splat64(16u64 as u64)), v398);
														v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v379 as u32)), R([vdupq_n_u32(0); 2]))), v398);
														v408 = bsl_r(v399, splat(v379 as u32), v406);
														v409 = lda_u32(v45, v378);
														v410 = cge_r(v408, v409);
														v415 = orr_r(v410, ne64(and_r(shrv64(v134, and_r(lo::<2, 4>(cat_w(v408, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v416 = v415;
														v417 = bic_r(v378, v416);
														v418 = any(&v417);
														if v418 {
															v441 = i551a41cb2c412394(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v417, a0, a1, v408);
															v443 = bsl_r(v417, ceq_r(v441, R([vdupq_n_u32(0); 2])), v415);
															v446 = v443;
															break 'b83;
														} else {
															v446 = v415;
															break 'b83;
														}
													}
													'b94: {
														v447 = v446;
														v448 = and_r(v378, v447);
														v449 = bic_r(v378, v448);
														v450 = bic_r(v449, v380);
														v451 = any(&v450);
														if v451 {
															'b96: {
																v453 = v335;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = i53f83ac337f9aa0d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v408, v134);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 2])), v335);
																	v482 = v479;
																	break 'b96;
																} else {
																	v482 = v335;
																	break 'b96;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v380);
															v488 = any(&v487);
															if v488 {
																v490 = fla((cx.fp as u64).wrapping_add(15616), 48);
																v491 = fla((cx.fp as u64).wrapping_add(29440), 48);
																ie96c6b1657f627f0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, a0, a1, v408, v134, v491);
																v493 = fla((cx.fp as u64).wrapping_add(31232), 48);
																cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(29440), &v487, 48);
																v495 = fla((cx.fp as u64).wrapping_add(17152), 48);
																cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(31232), &v487, 48);
																cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v487, 48);
																v499 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v501 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v503 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v505 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v507 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v509 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v511 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v512 = bsl_w(v487, v499, v381);
																v513 = bsl_w(v487, v501, v382);
																v514 = bsl_w(v487, v503, v383);
																v515 = bsl_w(v487, v505, v384);
																v516 = bsl_w(v487, v507, v385);
																v517 = bsl_r(v487, v509, v386);
																v518 = bsl_r(v487, v511, v387);
																v520 = ceq_r(v518, splat(0u32 as u32));
																v521 = and_r(v487, v520);
																v522 = bsl_r(v521, splat(if false { u32::MAX } else { 0 }), v388);
																v523 = orr_r(v380, v521);
																v524 = bic_r(v487, v485);
																v525 = bic_r(v524, v523);
																v526 = any(&v525);
																if v526 {
																	'b114: {
																		v529 = fla((cx.fp as u64).wrapping_add(18688), 4);
																		v530 = i907514ec1bc7ae68(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v525, a0, a1, v408, v134, v529);
																		v531 = cne_r(v530, splat(0u32 as u32));
																		v532 = and_r(v531, splat(1));
																		v534 = ceq_r(v389, splat(4294967295u32 as u32));
																		v535 = bic_r(v525, v534);
																		v536 = any(&v535);
																		if v536 {
																			'b117: {
																				v540 = cne_r(a3, splat(1u32 as u32));
																				v541 = bic_r(v535, v540);
																				v542 = any(&v541);
																				if v542 {
																					'b122: {
																						v552 = and_r(v531, ceq_r(v390, R([vdupq_n_u32(0); 2])));
																						v553 = v552;
																						v554 = bic_r(v541, v553);
																						v555 = any(&v554);
																						if v555 {
																							'b123: {
																								v562 = ceq_r(v532, and_r(v390, splat(1)));
																								v563 = v562;
																								v564 = and_r(v554, v563);
																								v565 = any(&v564);
																								if v565 {
																									v572 = fla((cx.fp as u64).wrapping_add(19968), 48);
																									cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v564, 48);
																									v574 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v575 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v564, v574, 65536u64);
																									v576 = fla((cx.fp as u64).wrapping_add(19976), 48);
																									v577 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v578 = add64(v575, v577);
																									v580 = lt64(v578, v575);
																									v581 = bic_r(v564, v580);
																									v582 = bsl_w(v581, v578, splat64(18446744073709551615u64 as u64));
																									cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v564, 48);
																									v584 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v585 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v564, v584, 65536u64);
																									v586 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v587 = add64(v585, v586);
																									v589 = lt64(v587, v585);
																									v590 = bic_r(v564, v589);
																									v593 = bsl_r(v564, lt64(v582, bsl_w(v590, v587, splat64(18446744073709551615u64 as u64))), v562);
																									v596 = v593;
																									break 'b123;
																								} else {
																									v596 = v562;
																									break 'b123;
																								}
																							}
																							v597 = bsl_r(v554, v596, v552);
																							v568 = v597;
																							break 'b122;
																						} else {
																							v568 = v552;
																							break 'b122;
																						}
																					}
																					v570 = bsl_r(v541, and_r(v568, splat(1)), splat((0i64 as i32) as u32));
																					v558 = v570;
																					break 'b117;
																				} else {
																					v558 = splat((0i64 as i32) as u32);
																					break 'b117;
																				}
																			}
																			v559 = bsl_r(v535, v558, splat((1i64 as i32) as u32));
																			v545 = v559;
																			break 'b114;
																		} else {
																			v545 = splat((1i64 as i32) as u32);
																			break 'b114;
																		}
																	}
																	v547 = cne_r(v545, R([vdupq_n_u32(0); 2]));
																	v548 = and_r(v525, v547);
																	v549 = any(&v548);
																	if v549 {
																		v599 = bsl_r(v548, v408, v389);
																		{ let i = words2(iota(0)); stj_u64(v548, v512, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		{ let i = words2(iota(0)); stj_u64(v548, v513, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v602 = bsl_w(v548, v513, v391);
																		{ let i = words2(iota(0)); stj_u64(v548, v514, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v604 = bsl_w(v548, v514, v392);
																		{ let i = words2(iota(0)); stj_u64(v548, v515, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v606 = bsl_w(v548, v515, v393);
																		{ let i = words2(iota(0)); stj_u64(v548, v516, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v608 = bsl_w(v548, v516, v394);
																		{ let i = words2(iota(0)); stj_u32(v548, v517, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v610 = bsl_r(v548, v517, v395);
																		{ let i = words2(iota(0)); stj_u32(v548, v518, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v612 = bsl_r(v548, v531, v390);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v599, v612, v602, v604, v606, v608, v610);
																		break 'b94;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																		break 'b94;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																	break 'b94;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
																break 'b94;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
															break 'b94;
														}
													}
													v474 = bic_r(v378, v458);
													v475 = any(&v474);
													if v475 {
														v615 = v379.wrapping_add(1u32);
														if v475 {
															if ((v615 < 64u32)) {
																(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v474, v615, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l71;
															} else {
																(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b72;
															}
														} else {
															(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b72;
														}
													} else {
														(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b72;
													}
												}
											} else {
												(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v313, v325, v319, v316, v322, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v436 = bic_r(v283, v420);
										v437 = any(&v436);
										if v437 {
											v624 = ceq_r(v421, splat(4294967295u32 as u32));
											v625 = and_r(v436, v624);
											v626 = bsl_r(v625, splat(if false { u32::MAX } else { 0 }), v422);
											v627 = orr_r(v420, v625);
											v628 = bic_r(v436, v281);
											v629 = bic_r(v628, v627);
											v630 = any(&v629);
											if v630 {
												'b95: {
													v634 = ceq_r(v423, R([vdupq_n_u32(0); 2]));
													v635 = and_r(v629, v634);
													v637 = bsl_r(v635, add_r(v100, splat(1u32 as u32)), v100);
													v638 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v629, v309, v136, v137);
													v639 = bsl_w(v629, v638, v136);
													v640 = ge64(splat64(4294967295u64 as u64), v137);
													v643 = and_r(v640, ge64(splat64(4294967295u64 as u64), v424));
													v644 = and_r(v629, v643);
													v646 = shr64(mul64(v137, v424), (16u64 as u32) % 64);
													v647 = bic_r(v629, v281);
													v648 = bic_r(v647, v644);
													v649 = any(&v648);
													if v649 {
														v653 = ge64(v137, v424);
														v654 = bic_r(v648, v653);
														v655 = bsl_w(v654, v424, v137);
														v656 = bsl_w(v654, v137, v424);
														v658 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v648, shr64(v655, (16u64 as u32) % 64), v656);
														v659 = bsl_w(v648, v658, v646);
														v662 = v659;
														break 'b95;
													} else {
														v662 = v646;
														break 'b95;
													}
												}
												'b105: {
													v663 = bsl_w(v629, v662, v137);
													if a7 {
														v668 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v421), R([vdupq_n_u32(0); 2])));
														sta_u8(v668, v629, and_r(v425, splat(0xff)));
														v671 = add_r(v44, splat(152u32 as u32));
														v675 = add64(a6, cat_w(add_r(v671, mul_r(splat(4u32 as u32), v421)), R([vdupq_n_u32(0); 2])));
														v677 = lt64(splat64(4294967295u64 as u64), v426);
														v678 = bic_r(v629, v677);
														sta_u32(v675, v629, bsl_r(v678, (lo::<2, 4>(v426)), splat(4294967295u32 as u32)));
														v685 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 2])));
														sta_u8(v685, v629, and_r(v421, splat(0xff)));
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v691 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v421, R([vdupq_n_u32(0); 2]))), splat(63)));
												v693 = bsl_w(v629, orr_r(v102, v691), v102);
												v695 = bsl_w(v629, orr_r(v134, v691), v134);
												v697 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v695, v427, v428, v626, v639, v663, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v637, v697, v693);
												break 'b40;
											} else {
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v134, v427, v428, v626, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v420, v134, v427, v428, v422, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
											break 'b40;
										}
									}
								} else {
									(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b40;
								}
							} else {
								(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b40;
							}
						}
						v307 = bic_r(v110, v287);
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v307, v288, v287, v289, v290, v138, v139, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v105 = bic_r(v7, v82);
			v106 = any(&v105);
			if v106 {
				'b29: {
					if a7 {
						if v106 {
							(v710, v711) = (0u32, v101);
							'l34: loop {
								'b47: {
									v712 = (v710 as u64);
									v716 = eq64(and_r(shr64(v102, (v712 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v717 = and_r(v105, v716);
									v718 = any(&v717);
									if v718 {
										v725 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v711), R([vdupq_n_u32(0); 2])));
										sta_u8(v725, v717, splat(((v710 as u8)) as u32));
										v729 = bsl_r(v717, add_r(v711, splat(1u32 as u32)), v711);
										v732 = v729;
										break 'b47;
									} else {
										v732 = v711;
										break 'b47;
									}
								}
								if v106 {
									v734 = v710.wrapping_add(1u32);
									if v106 {
										if ((v734 < 64u32)) {
											(v710, v711) = (v734, v732);
											continue 'l34;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				sta_u64(a4, v105, v88);
				sta_u32(a5, v105, v100);
				sta_u32(a8, v105, v101);
				v708 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v701 = v708;
				break 'b23;
			} else {
				v701 = v87;
				break 'b23;
			}
		}
		return v701;
	}
}

/// `k0_doc`, called.
pub(super) unsafe fn i00c9136af9ffc071(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v55 as u32)));
	v58 = (cx.fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (cx.fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (cx.fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (cx.fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (cx.fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	ib18ae2316e1de6f3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (cx.fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `consolidate_seal_items_inner`, called.
pub(super) unsafe fn i00df87ff329735b0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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

/// `clif_f16_number`, called.
pub(super) unsafe fn i011e4a544179c644(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = idb8223f19ff052f7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i512c1b1dd2ead0f1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `clif_tape_end`, called.
pub(super) unsafe fn i013cb8ea47f9f1d4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7c5bd8add27da636(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i002cd1be0b40ac93(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i015438a6f8ded142(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v19 = ceq_r(v17, splat(17u32 as u32));
		v20 = and_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ib40bd8d9b1f7f1de(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v20, a0, a1, a2, a3);
			(v26, v27) = (v20, v23);
			break 'b3;
		} else {
			(v26, v27) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v28 = bic_r(v0, v26);
		v29 = any(&v28);
		if v29 {
			v31 = i3464a546d5404b74(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, a0, a1, a2, a3);
			v33 = cgt_r(v31, splat(1u32 as u32));
			v34 = bic_r(v28, v33);
			v37 = bsl_r(v28, bsl_r(v34, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32))), v27);
			v40 = v37;
			break 'b6;
		} else {
			v40 = v27;
			break 'b6;
		}
	}
	return v40;
}

/// `ch_kderived`, called.
pub(super) unsafe fn i01606ba1eba6c2f0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = cne_r(a2, splat(4294967295u32 as u32));
				v24 = and_r(v21, clt_r(a3, splat(64u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = bic_r(v0, v24);
				v31 = lda_u8(add64(a1, cat_w(add_r(add_r(a2, splat(2712u32 as u32)), a3), R([vdupq_n_u32(0); 2]))), v25);
				v34 = and_r(cne_r(v31, splat(0u32 as u32)), splat(1));
				v35 = any(&v26);
				if v35 {
					v41 = ifcbdc6c7cd943401(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v26, a0, a4);
					v43 = bsl_r(v26, and_r(v41, splat(1)), v34);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v34;
					break 'b6;
				}
			}
			v47 = cne_r(v46, R([vdupq_n_u32(0); 2]));
			v39 = v47;
			break 'b5;
		} else {
			v37 = ib7b860528d0c003a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `phase_ixplace`, called.
pub(super) unsafe fn i016cf3d202152f17(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v7: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v168: R<4>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v150: R<2>;
	v7 = k;
	v27 = add64(a2, splat64(24u64 as u64));
	v28 = lda_u32(v27, v7);
	v29 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v28); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v30 = lda_u32(v27, v7);
	v31 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v30); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v32 = lda_u32(a2, v7);
	v34 = cge_r(v29, v32);
	v35 = and_r(v7, v34);
	v36 = bic_r(v7, v35);
	v37 = any(&v36);
	if v37 {
		'b7: {
			v39 = ic6515204291ee420(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v36, a0, a2, v29);
			v40 = lda_u64(a1, v36);
			v45 = lda_u32(add64(v40, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v36);
			v47 = lda_u32(add64(a2, splat64(4u64 as u64)), v36);
			v49 = cge_r(v29, v47);
			v50 = and_r(v36, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v54 = lda_u32(v27, v50);
					v55 = bsl_r(v50, { let w0 = words2(v45); let w1 = words2(v54); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v56 = add_r(v39, splat(40u32 as u32));
					v59 = cat_w(and_r(v56, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v62 = lda_u32(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 2]))), v50);
					v66 = lo::<2, 4>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))));
					v70 = add64(a0, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2])));
					v72 = lda_u32(add64(a2, splat64(28u64 as u64)), v50);
					sta_u32(v70, v50, add_r(v72, v55));
					v75 = add_r(v39, splat(72u32 as u32));
					v79 = lda_u32(add64(a0, cat_w(add_r(v75, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v81 = cne_r(v79, splat(0u32 as u32));
					v82 = and_r(v50, v81);
					v83 = any(&v82);
					if v83 {
						v92 = cat_w(and_r(v75, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v95 = lda_u32(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v82);
						v101 = add64(a0, cat_w((lo::<2, 4>(add64(v92, mul64(sx64(v95), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v103 = add64(v101, cat_w(v31, R([vdupq_n_u32(0); 2])));
						v105 = ib63af825a8e321fe(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v82, add64(a2, splat64(40u64 as u64)), v55, a0, v39);
						sta_u8(v103, v82, and_r(v105, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v110 = add_r(v39, splat(56u32 as u32));
					v114 = lda_u32(add64(a0, cat_w(add_r(v110, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = and_r(v50, v116);
					v121 = and_r(v115, ceq_r(and_r(v31, splat(63)), splat(0u32 as u32)));
					v122 = and_r(v50, v121);
					v123 = any(&v122);
					if v123 {
						v127 = cat_w(and_r(v110, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v130 = lda_u32(add64(a0, cat_w(v110, R([vdupq_n_u32(0); 2]))), v122);
						v134 = lo::<2, 4>(add64(v127, mul64(sx64(v130), splat64((8i64 as i64) as u64))));
						v139 = add64(a0, cat_w(add_r(v134, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2])));
						v140 = add64(a2, splat64(40u64 as u64));
						v144 = lda_u16(add64(add64(a0, cat_w(v39, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64)), v122);
						v146 = ib5121188055ae7b1(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v122, v140, v55, v144);
						sta_u64(v139, v122, v146);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v150 = orr_r(v35, v50);
				v86 = v150;
				break 'b7;
			} else {
				v86 = v35;
				break 'b7;
			}
		}
		v87 = bic_r(v36, v86);
		v88 = any(&v87);
		if v88 {
			v152 = ic6515204291ee420(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v87, a0, a2, v29);
			v156 = lda_u32(add64(a0, cat_w(add_r(v152, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v87);
			v158 = cne_r(v156, splat(0u32 as u32));
			v159 = and_r(v87, v158);
			v160 = orr_r(v86, v159);
			v161 = bic_r(v87, v160);
			v162 = any(&v161);
			if v162 {
				v165 = add_r(v39, splat(40u32 as u32));
				v166 = (!3u32);
				v168 = cat_w(and_r(v165, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v171 = lda_u32(add64(a0, cat_w(v165, R([vdupq_n_u32(0); 2]))), v161);
				v175 = lo::<2, 4>(add64(v168, mul64(sx64(v171), splat64((4i64 as i64) as u64))));
				v176 = mul_r(splat(4u32 as u32), v31);
				v179 = add64(a0, cat_w(add_r(v175, v176), R([vdupq_n_u32(0); 2])));
				v181 = lda_u32(add64(a2, splat64(28u64 as u64)), v161);
				v182 = lda_u32(v27, v161);
				sta_u32(v179, v161, add_r(v181, bsl_r(v161, { let w0 = words2(v45); let w1 = words2(v182); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
				v186 = add_r(v39, splat(48u32 as u32));
				v188 = cat_w(and_r(v186, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v191 = lda_u32(add64(a0, cat_w(v186, R([vdupq_n_u32(0); 2]))), v161);
				v198 = add64(a0, cat_w(add_r((lo::<2, 4>(add64(v188, mul64(sx64(v191), splat64((4i64 as i64) as u64))))), v176), R([vdupq_n_u32(0); 2])));
				v199 = lda_u64(a1, v161);
				v201 = lda_u32(add64(a1, splat64(20u64 as u64)), v161);
				v206 = lda_u64(add64(v199, cat_w(add_r(v201, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 2]))), v161);
				v208 = lo::<2, 4>(shr64(v206, (32u64 as u32) % 64));
				sta_u32(v198, v161, and_r(v208, splat(((!1u32)) as u32)));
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
}

