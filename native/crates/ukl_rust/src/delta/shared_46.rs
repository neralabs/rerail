//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn i673cf6dc52a4f7d8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i8aa1f48a6c21c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn i67a5eb6a13692b27(cx: Cx) {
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
	ie5f25a0983c4772b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i67b4eb5f18b84580(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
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
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v91: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: bool;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v119: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v135: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v167: R<2>;
	let mut v149: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v217: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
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
		v58 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i89f6d1db711224bf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(splat(a1 as u32), and_r((lo::<2, 4>(v61)), splat(v38 as u32))), v55);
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
				v83 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, splat(a1 as u32), splat(a2 as u32), a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				if ((((((v83 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v95 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
						v96 = bsl_r(v68, v95, splat(0u32 as u32));
						v98 = bsl_w(v68, cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v102 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v68, splat(v102 as u32), splat(0u32 as u32));
						v107 = cne_r(and_r(ceq_r(v103, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v108 = and_r(v68, v107);
						v109 = bic_r(v68, v107);
						v110 = bsl_w(v108, v98, splat64(0u64 as u64));
						v111 = any(&v109);
						if v111 {
							'b17: {
								v125 = cne_r(and_r(ceq_r(v103, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v126 = and_r(v109, v125);
								v127 = bic_r(v109, v125);
								v130 = bsl_w(v126, sx64(v96), splat64(0u64 as u64));
								v131 = any(&v127);
								if v131 {
									'b19: {
										v141 = bsl_r(v127, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v144 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v141), 1);
										v145 = bsl_r(v127, v144, splat(0u32 as u32));
										if v131 {
											(v151, v152, v153, v154, v155, v156, v157, v158) = (v127, splat(0u32 as u32), v145, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v152, v153), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v151, v162);
													v164 = bic_r(v151, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v152, R(core::array::from_fn(|r| vshlq_u32(sub_r(v153, v152).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v175 = bsl_r(v163, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v154);
														v177 = add_r(add_r(v141, v175), splat(8u32 as u32));
														v180 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v177), 1);
														v182 = and_r(cle_r(v180, a3), splat(1));
														v183 = add_r(v173, splat(1u32 as u32));
														v185 = cne_r(v182, splat((0i64 as i32) as u32));
														v186 = and_r(v163, v185);
														v187 = bic_r(v163, v185);
														v189 = bsl_r(v187, v152, bsl_r(v186, v183, v155));
														v191 = bsl_r(v187, v173, bsl_r(v186, v153, v156));
														v192 = bsl_r(v163, v189, v152);
														v193 = bsl_r(v163, v191, v153);
														(v196, v197, v198, v199, v200) = (v192, v193, v175, v189, v191);
														break 'b24;
													} else {
														(v196, v197, v198, v199, v200) = (v152, v153, v154, v155, v156);
														break 'b24;
													}
												}
												v201 = bsl_r(v164, v196, v157);
												v202 = orr_r(v158, v164);
												v203 = bic_r(v151, v202);
												v204 = any(&v203);
												if v204 {
													(v151, v152, v153, v154, v155, v156, v157, v158) = (v203, v196, v197, v198, v199, v200, v201, v202);
													continue 'l18;
												} else {
													v167 = v201;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v131 {
										v210 = add_r(add_r(v141, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v213 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v210), 1);
										v217 = bsl_w(v127, orr_r(shl64(cat_w(v213, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v98), v130);
										v148 = v217;
										break 'b17;
									} else {
										v148 = v130;
										break 'b17;
									}
								} else {
									v148 = v130;
									break 'b17;
								}
							}
							v149 = bsl_w(v109, v148, v110);
							v134 = v149;
							break 'b14;
						} else {
							v134 = v110;
							break 'b14;
						}
					}
					v135 = bsl_w(v68, v134, splat64(0u64 as u64));
					v118 = v135;
					break 'b11;
				} else {
					v115 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
					v116 = bsl_w(v68, v115, splat64(0u64 as u64));
					v118 = v116;
					break 'b11;
				}
			}
			v119 = bsl_w(v68, v118, v78);
			v91 = v119;
			break 'b8;
		} else {
			v91 = v78;
			break 'b8;
		}
	}
	return v91;
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i67e510b0ed12e685(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<2>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v149: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v169: R<4>;
	let mut v173: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v182: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v265: bool;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v250: u32;
	let mut v251: bool;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v238: R<2>;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v326: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v300: u32;
	let mut v301: bool;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v383: bool;
	let mut v311: R<2>;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v426: bool;
	let mut v320: R<2>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v404: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v378: R<2>;
	let mut v414: R<2>;
	let mut v461: u32;
	let mut v462: u32;
	let mut v463: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v485: bool;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v633: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v606: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: bool;
	let mut v528: R<2>;
	let mut v531: R<2>;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v672: R<4>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<4>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v700: u32;
	let mut v701: u32;
	let mut v702: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v1100: u64;
	let mut v1102: u32;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: bool;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v585: R<2>;
	let mut v567: R<2>;
	let mut v568: bool;
	let mut v730: bool;
	let mut v715: R<2>;
	let mut v716: bool;
	let mut v1110: u64;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: bool;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v589: R<2>;
	let mut v602: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: bool;
	let mut v1058: R<2>;
	let mut v599: R<2>;
	let mut v738: R<2>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v788: R<2>;
	let mut v790: R<4>;
	let mut v791: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v808: bool;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v836: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v810: R<2>;
	let mut v1054: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v849: R<2>;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v811: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<4>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v863: R<2>;
	let mut v867: R<2>;
	let mut v869: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v891: R<2>;
	let mut v893: R<2>;
	let mut v899: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v900: bool;
	let mut v977: bool;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: bool;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v919: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1009: R<2>;
	let mut v1012: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1017: bool;
	let mut v925: u32;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v929: R<2>;
	let mut v932: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v1021: R<2>;
	let mut v1022: u32;
	let mut v1023: u32;
	let mut v1024: bool;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1045: R<2>;
	let mut v1047: R<4>;
	let mut v1048: R<2>;
	let mut v933: R<2>;
	let mut v936: R<2>;
	let mut v938: R<2>;
	let mut v944: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v945: bool;
	let mut v1042: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v953: R<2>;
	let mut v955: R<2>;
	let mut v961: R<2>;
	let mut v962: bool;
	let mut v965: R<2>;
	let mut v967: R<2>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			v153 = cne_r(v121, splat(0u32 as u32));
			v154 = and_r(v140, v153);
			v155 = orr_r(v139, v154);
			v156 = bic_r(v140, v155);
			v157 = any(&v156);
			if v157 {
				'b15: {
					v160 = fla(cx.fp as u64 + 19968, 208);
					v161 = fla(cx.fp as u64 + 26624, 208);
					v163 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
					v164 = bic_r(v156, v163);
					v165 = any(&v164);
					if v165 {
						idd5bdbc1e25d0a65(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, splat64(v93 as u64), splat64(v110 as u64));
						v169 = fla(cx.fp as u64 + 59904, 208);
						cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 59904), &v156, 208);
						break 'b15;
					} else {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v173 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v173 as u64); 8], &v156, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v156, 208);
				v178 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v178);
				v180 = i214590a63c154d55(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, splat64(v93 as u64), splat64(v110 as u64));
				v182 = (((v179.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v184 = (((v179.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v186 = (((v179.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v187 = v179.wrapping_add(504u64);
				v188 = (((v187 as u64)) as *const u32).read_unaligned();
				(v190, v191, v192) = (v156, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, v180);
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b28: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v202), 1);
									v206 = add_r(v202, splat(4u32 as u32));
									v209 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v206), 1);
									v210 = add_r(v202, splat(12u32 as u32));
									v213 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v210), 1);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b32: {
											v223 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v205));
											v226 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v223), 1);
											v227 = add_r(v226, splat(20u32 as u32));
											v230 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v227), 1);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (words2(v226)[first(&v233)] as u32);
												v251 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v233, v179, v250);
												v252 = bsl_r(v233, splat(if v251 { u32::MAX } else { 0 }), v231);
												v255 = v252;
												break 'b32;
											} else {
												v255 = v231;
												break 'b32;
											}
										}
										v256 = bsl_r(v218, v255, splat(if false { u32::MAX } else { 0 }));
										v237 = v256;
										break 'b28;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v238 = add_r(v202, splat(8u32 as u32));
								v240 = add64(splat64(v179 as u64), cat_w(v238, R([vdupq_n_u32(0); 2])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								{ let i = words2(v238); stj_u32(v197, v245, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v247 = bic_r(v197, v155);
								v248 = any(&v247);
								if v248 {
									v259 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v259, v245);
									continue 'l16;
								} else {
									(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v265 = any(&v262);
							if v265 {
								v268 = clt_r(v263, v180);
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									'b39: {
										v274 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v263));
										v275 = add_r(v274, splat(8u32 as u32));
										v277 = add64(splat64(v179 as u64), cat_w(v275, R([vdupq_n_u32(0); 2])));
										v278 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v269, v275), 1);
										v280 = cne_r(and_r(v278, splat(1u32 as u32)), splat(0u32 as u32));
										v281 = v280;
										v282 = and_r(v269, v281);
										v283 = any(&v282);
										if v283 {
											v288 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v274), 1);
											v290 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v288));
											v293 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v290), 1);
											v294 = add_r(v293, splat(8u32 as u32));
											v297 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v294), 1);
											v298 = bsl_r(v282, v297, v264);
											v299 = (words2(v180)[first(&v282)] as u32);
											v300 = (words2(v298)[first(&v282)] as u32);
											v301 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v282, v179, v299, v186, v300, v300);
											v302 = bsl_r(v282, splat(if v301 { u32::MAX } else { 0 }), v280);
											(v305, v306) = (v302, v298);
											break 'b39;
										} else {
											(v305, v306) = (v280, v264);
											break 'b39;
										}
									}
									'b49: {
										v307 = v305;
										v308 = and_r(v269, v307);
										v309 = any(&v308);
										if v309 {
											v311 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v308, v275), 1);
											{ let i = words2(v275); stj_u32(v308, orr_r(v311, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v316 = bic_r(v269, v155);
									v317 = any(&v316);
									if v317 {
										v320 = bsl_r(v316, add_r(v263, splat(1u32 as u32)), v263);
										(v262, v263, v264) = (v316, v320, v306);
										continue 'l21;
									} else {
										(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v326 = any(&v323);
								if v326 {
									v329 = clt_r(v324, v180);
									v330 = and_r(v323, v329);
									v331 = any(&v330);
									if v331 {
										'b50: {
											v335 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v324));
											v336 = add_r(v335, splat(12u32 as u32));
											v339 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v330, v336), 1);
											v340 = ceq_r(v339, splat(0u32 as u32));
											v341 = v340;
											v342 = and_r(v330, v341);
											v343 = add_r(v335, splat(4u32 as u32));
											v346 = ld_u32(base_on(&v342, 0u64.wrapping_add((v179 as u64))), ix_on(v342, v343), 1);
											v349 = bsl_r(v330, and_r(v340, cgt_r(v346, splat(0u32 as u32))), v325);
											v350 = v349;
											v351 = and_r(v330, v350);
											v352 = any(&v351);
											if v352 {
												v355 = (words2(v180)[first(&v351)] as u32);
												v356 = (words2(v324)[first(&v351)] as u32);
												v357 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v351, v179, v355, v186, v356);
												v358 = bsl_r(v351, splat(if v357 { u32::MAX } else { 0 }), v349);
												v361 = v358;
												break 'b50;
											} else {
												v361 = v349;
												break 'b50;
											}
										}
										'b62: {
											v362 = v361;
											v363 = and_r(v330, v362);
											v364 = any(&v363);
											if v364 {
												v366 = add_r(v335, splat(8u32 as u32));
												v368 = add64(splat64(v179 as u64), cat_w(v366, R([vdupq_n_u32(0); 2])));
												v369 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v363, v366), 1);
												{ let i = words2(v366); stj_u32(v363, orr_r(v369, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v374 = bic_r(v330, v155);
										v375 = any(&v374);
										if v375 {
											v378 = bsl_r(v374, add_r(v324, splat(1u32 as u32)), v324);
											(v323, v324, v325) = (v374, v378, v349);
											continue 'l31;
										} else {
											(v381, v382) = (v156, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v381, v382) = (v156, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v381, v382) = (v156, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v383 = any(&v381);
									if v383 {
										v386 = clt_r(v382, v180);
										v387 = and_r(v381, v386);
										v388 = any(&v387);
										if v388 {
											'b63: {
												v392 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v382));
												v393 = add_r(v392, splat(8u32 as u32));
												v396 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v387, v393), 1);
												v399 = cne_r(and_r(v396, splat(8u32 as u32)), splat(0u32 as u32));
												v400 = and_r(v387, v399);
												v401 = any(&v400);
												if v401 {
													v404 = add_r(v392, splat(12u32 as u32));
													{ let i = words2(v404); stj_u32(v400, splat(9u32 as u32), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v410 = bic_r(v387, v155);
											v411 = any(&v410);
											if v411 {
												v414 = bsl_r(v410, add_r(v382, splat(1u32 as u32)), v382);
												(v381, v382) = (v410, v414);
												continue 'l42;
											} else {
												(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v426 = any(&v417);
										if v426 {
											v435 = clt_r(v418, v180);
											v436 = and_r(v417, v435);
											v437 = any(&v436);
											if v437 {
												'b76: {
													v441 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v418));
													v444 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v441), 1);
													v445 = add_r(v441, splat(4u32 as u32));
													v448 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v445), 1);
													v449 = add_r(v441, splat(12u32 as u32));
													v452 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v449), 1);
													v454 = cne_r(v452, splat(0u32 as u32));
													v455 = and_r(v436, v454);
													v456 = bic_r(v436, v455);
													v457 = bic_r(v456, v155);
													v458 = any(&v457);
													if v458 {
														v461 = (words2(v180)[first(&v457)] as u32);
														v462 = (words2(v418)[first(&v457)] as u32);
														v463 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v457, v179, v461, v186, v462);
														(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v457, splat(0u32 as u32), v419, v420, v421, v422, v423, v424, v425);
														'l75: loop {
															v485 = any(&v476);
															if v485 {
																v488 = clt_r(v477, v448);
																v489 = and_r(v476, v488);
																v490 = any(&v489);
																if v490 {
																	'b95: {
																		v495 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(v444, v477)));
																		v498 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v489, v495), 1);
																		v499 = add_r(v498, splat(20u32 as u32));
																		v502 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v489, v499), 1);
																		v504 = ceq_r(v502, splat(0u32 as u32));
																		v505 = and_r(v489, v504);
																		v506 = bsl_r(v505, splat(0u32 as u32), v478);
																		v507 = bic_r(v489, v505);
																		v509 = ceq_r(v502, splat(2u32 as u32));
																		v510 = and_r(v507, v509);
																		v511 = bsl_r(v510, splat(3u32 as u32), v506);
																		v512 = orr_r(v505, v510);
																		v513 = bic_r(v507, v512);
																		v514 = add_r(v498, splat(16u32 as u32));
																		v517 = ld_u32(base_on(&v513, 0u64.wrapping_add((v179 as u64))), ix_on(v513, v514), 1);
																		v519 = ceq_r(v517, splat(4294967295u32 as u32));
																		v520 = and_r(v513, v519);
																		v521 = bic_r(v513, v519);
																		v523 = bsl_r(v521, splat(2u32 as u32), bsl_r(v520, splat(1u32 as u32), v479));
																		v524 = bsl_r(v513, v523, v511);
																		if v463 {
																			v528 = bsl_r(v489, ceq_r(v524, splat(3u32 as u32)), splat(if v463 { u32::MAX } else { 0 }));
																			v531 = v528;
																			break 'b95;
																		} else {
																			v531 = splat(if v463 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v532 = v531;
																		v533 = and_r(v489, v532);
																		v534 = bic_r(v489, v533);
																		v535 = bic_r(v534, v155);
																		v536 = any(&v535);
																		if v536 {
																			'b113: {
																				v539 = ceq_r(v524, splat(0u32 as u32));
																				v540 = and_r(v535, v539);
																				v541 = bic_r(v535, v539);
																				v543 = bsl_r(v540, add_r(v480, splat(1u32 as u32)), v480);
																				v545 = ceq_r(v524, splat(1u32 as u32));
																				v546 = and_r(v541, v545);
																				v547 = bic_r(v541, v545);
																				v549 = bsl_r(v546, add_r(v481, splat(1u32 as u32)), v481);
																				v550 = ceq_r(v524, splat(2u32 as u32));
																				v551 = v550;
																				v552 = and_r(v547, v551);
																				v553 = bic_r(v547, v551);
																				v555 = bsl_r(v552, add_r(v482, splat(1u32 as u32)), v482);
																				v557 = bsl_r(v553, add_r(v483, splat(1u32 as u32)), v483);
																				v558 = and_r(v535, v551);
																				v559 = any(&v558);
																				if v559 {
																					'b120: {
																						v571 = add_r(add_r(v498, splat(48u32 as u32)), splat(4u32 as u32));
																						v574 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v558, v571), 1);
																						v575 = add_r(v498, splat(8u32 as u32));
																						v578 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v558, v575), 1);
																						v579 = ceq_r(v574, v578);
																						v580 = v579;
																						v581 = bic_r(v558, v580);
																						v582 = any(&v581);
																						if v582 {
																							v591 = (words2(v180)[first(&v581)] as u32);
																							v592 = (words2(v574)[first(&v581)] as u32);
																							v593 = (words2(v578)[first(&v581)] as u32);
																							v594 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v581, v179, v591, v186, v592, v593);
																							v595 = bsl_r(v581, splat(if v594 { u32::MAX } else { 0 }), v579);
																							v598 = v595;
																							break 'b120;
																						} else {
																							v598 = v579;
																							break 'b120;
																						}
																					}
																					v599 = bsl_r(v558, v598, v550);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v550;
																					break 'b113;
																				}
																			}
																			v586 = v585;
																			v587 = and_r(v535, v586);
																			v589 = bsl_r(v587, add_r(v484, splat(1u32 as u32)), v484);
																			(v562, v563, v564, v565, v566) = (v543, v549, v555, v557, v589);
																			break 'b106;
																		} else {
																			(v562, v563, v564, v565, v566) = (v480, v481, v482, v483, v484);
																			break 'b106;
																		}
																	}
																	v567 = bic_r(v489, v155);
																	v568 = any(&v567);
																	if v568 {
																		v602 = bsl_r(v567, add_r(v477, splat(1u32 as u32)), v477);
																		(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v567, v602, v524, v523, v562, v563, v564, v565, v566);
																		continue 'l75;
																	} else {
																		(v466, v467, v468, v469, v470, v471, v472) = (v524, v523, v562, v563, v564, v565, v566);
																		break 'b76;
																	}
																} else {
																	(v466, v467, v468, v469, v470, v471, v472) = (v478, v479, v480, v481, v482, v483, v484);
																	break 'b76;
																}
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v478, v479, v480, v481, v482, v483, v484);
																break 'b76;
															}
														}
													} else {
														(v466, v467, v468, v469, v470, v471, v472) = (v419, v420, v421, v422, v423, v424, v425);
														break 'b76;
													}
												}
												v473 = bic_r(v436, v155);
												v474 = any(&v473);
												if v474 {
													v606 = bsl_r(v473, add_r(v418, splat(1u32 as u32)), v418);
													(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v473, v606, v466, v467, v468, v469, v470, v471, v472);
													continue 'l53;
												} else {
													(v428, v429, v430, v431, v432) = (v468, v469, v470, v472, v471);
													break 'b66;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v421, v422, v423, v425, v424);
												break 'b66;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v421, v422, v423, v425, v424);
											break 'b66;
										}
									}
									if v157 {
										v610 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v428));
										v612 = add_r(v610, mul_r(splat(4u32 as u32), v429));
										v614 = add_r(v612, mul_r(splat(4u32 as u32), v430));
										(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v156, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v431, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v633 = any(&v617);
												if v633 {
													v644 = clt_r(v618, v180);
													v645 = and_r(v617, v644);
													v646 = any(&v645);
													if v646 {
														'b96: {
															v650 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v618));
															v653 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v650), 1);
															v654 = add_r(v650, splat(4u32 as u32));
															v657 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v654), 1);
															v658 = add_r(v650, splat(12u32 as u32));
															v661 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v658), 1);
															v663 = cne_r(v661, splat(0u32 as u32));
															v664 = and_r(v645, v663);
															v665 = any(&v664);
															if v665 {
																v669 = bsl_r(v664, add_r(v619, splat(1u32 as u32)), v619);
																v670 = fla(cx.fp as u64 + 20144, 208);
																v671 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v672 = id14eea7e26701062(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v664, v93, v671, v618, 0u32);
																v673 = lo::<2, 4>(v672);
																v674 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v675 = id14eea7e26701062(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v664, v93, v674, v618, 1u32);
																v676 = lo::<2, 4>(v675);
																v677 = ceq_r(v620, splat(0u32 as u32));
																v679 = orr_r(v677, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v673.0[r]), vreinterpretq_s32_u32(v621.0[r])))));
																v680 = ceq_r(v673, v621);
																v684 = orr_r(v679, and_r(v680, clt_r(v676, v622)));
																v685 = and_r(v664, v684);
																v686 = bsl_r(v685, v673, v621);
																v687 = bsl_r(v685, v676, v622);
																v688 = bsl_r(v685, v661, v620);
																(v691, v692, v693, v694, v695) = (v664, v669, v688, v686, v687);
																break 'b96;
															} else {
																(v691, v692, v693, v694, v695) = (v60, v619, v620, v621, v622);
																break 'b96;
															}
														}
														'b108: {
															v696 = bic_r(v645, v691);
															v697 = bic_r(v696, v155);
															v698 = any(&v697);
															if v698 {
																v700 = (words2(v180)[first(&v697)] as u32);
																v701 = (words2(v618)[first(&v697)] as u32);
																v702 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v697, v179, v700, v186, v701);
																(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v697, splat(0u32 as u32), v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
																'l107: loop {
																	v730 = any(&v718);
																	if v730 {
																		v733 = clt_r(v719, v657);
																		v734 = and_r(v718, v733);
																		v735 = any(&v734);
																		if v735 {
																			'b125: {
																				v738 = add_r(v653, v719);
																				v740 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v738));
																				v743 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v740), 1);
																				v744 = add_r(v743, splat(24u32 as u32));
																				v747 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v744), 1);
																				v748 = add_r(v743, splat(48u32 as u32));
																				v749 = add_r(v743, splat(20u32 as u32));
																				v752 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v749), 1);
																				v754 = ceq_r(v752, splat(0u32 as u32));
																				v755 = and_r(v734, v754);
																				v756 = bsl_r(v755, splat(0u32 as u32), v720);
																				v757 = bic_r(v734, v755);
																				v759 = ceq_r(v752, splat(2u32 as u32));
																				v760 = and_r(v757, v759);
																				v761 = bsl_r(v760, splat(3u32 as u32), v756);
																				v762 = orr_r(v755, v760);
																				v763 = bic_r(v757, v762);
																				v764 = add_r(v743, splat(16u32 as u32));
																				v767 = ld_u32(base_on(&v763, 0u64.wrapping_add((v179 as u64))), ix_on(v763, v764), 1);
																				v769 = ceq_r(v767, splat(4294967295u32 as u32));
																				v770 = and_r(v763, v769);
																				v771 = bic_r(v763, v769);
																				v773 = bsl_r(v771, splat(2u32 as u32), bsl_r(v770, splat(1u32 as u32), v721));
																				v774 = bsl_r(v763, v773, v761);
																				if v702 {
																					v778 = bsl_r(v734, ceq_r(v774, splat(3u32 as u32)), splat(if v702 { u32::MAX } else { 0 }));
																					v781 = v778;
																					break 'b125;
																				} else {
																					v781 = splat(if v702 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v782 = v781;
																				v783 = and_r(v734, v782);
																				v784 = bic_r(v734, v783);
																				v785 = bic_r(v784, v155);
																				v786 = any(&v785);
																				if v786 {
																					v788 = add_r(v743, splat(8u32 as u32));
																					v790 = add64(splat64(v179 as u64), cat_w(v788, R([vdupq_n_u32(0); 2])));
																					v791 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v788), 1);
																					(v805, v806, v807) = (v785, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v808 = any(&v805);
																							if v808 {
																								v836 = clt_r(v806, splat(8u32 as u32));
																								v839 = and_r(v836, ceq_r(v807, splat(4294967295u32 as u32)));
																								v840 = and_r(v805, v839);
																								v841 = any(&v840);
																								if v841 {
																									v844 = cne_r(v791, splat(0u32 as u32));
																									v845 = v844;
																									v846 = and_r(v840, v845);
																									v849 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v806)));
																									v852 = ld_u32(base_on(&v846, 0u64.wrapping_add((v179 as u64))), ix_on(v846, v849), 1);
																									v855 = and_r(v844, ceq_r(v852, v791));
																									v856 = and_r(v840, v855);
																									v857 = bsl_r(v856, v806, v807);
																									v858 = bic_r(v840, v155);
																									v859 = any(&v858);
																									if v859 {
																										v863 = bsl_r(v858, add_r(v806, splat(1u32 as u32)), v806);
																										(v805, v806, v807) = (v858, v863, v857);
																										continue 'l128;
																									} else {
																										v810 = v857;
																										break 'b136;
																									}
																								} else {
																									v810 = v807;
																									break 'b136;
																								}
																							} else {
																								v810 = v807;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v811 = add_r(v743, splat(44u32 as u32));
																							{ let i = words2(v811); stj_u32(v785, v810, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v815 = ceq_r(v810, splat(4294967295u32 as u32));
																							v816 = ceq_r(v774, splat(0u32 as u32));
																							v818 = and_r(v815, v816);
																							v819 = and_r(v785, v818);
																							v821 = bsl_r(v819, add_r(v722, splat(1u32 as u32)), v722);
																							v822 = add_r(v743, splat(28u32 as u32));
																							v824 = add64(splat64(v179 as u64), cat_w(v822, R([vdupq_n_u32(0); 2])));
																							v825 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v822), 1);
																							v827 = cgt_r(v825, v723);
																							v828 = and_r(v785, v827);
																							v829 = ld_u32(base_on(&v828, 0u64.wrapping_add((v179 as u64))), ix_on(v828, v822), 1);
																							v830 = bsl_r(v828, v829, v723);
																							v831 = v816;
																							v832 = and_r(v785, v831);
																							v833 = bic_r(v785, v831);
																							v834 = any(&v832);
																							if v834 {
																								v867 = bsl_r(v832, add_r(v724, splat(1u32 as u32)), v724);
																								v869 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v724));
																								{ let i = words2(v869); stj_u32(v832, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v875 = v867;
																								break 'b141;
																							} else {
																								v875 = v724;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v876 = any(&v833);
																							if v876 {
																								'b147: {
																									v879 = ceq_r(v774, splat(1u32 as u32));
																									v880 = and_r(v833, v879);
																									v881 = bic_r(v833, v879);
																									v882 = any(&v880);
																									if v882 {
																										v891 = bsl_r(v880, add_r(v725, splat(1u32 as u32)), v725);
																										v893 = add_r(v610, mul_r(splat(4u32 as u32), v725));
																										{ let i = words2(v893); stj_u32(v880, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v899 = v891;
																										break 'b147;
																									} else {
																										v899 = v725;
																										break 'b147;
																									}
																								}
																								v900 = any(&v881);
																								if v900 {
																									'b160: {
																										v902 = ceq_r(v774, splat(2u32 as u32));
																										v903 = v902;
																										v904 = and_r(v881, v903);
																										v905 = any(&v904);
																										if v905 {
																											'b165: {
																												v908 = add_r(v748, splat(4u32 as u32));
																												v911 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v904, v908), 1);
																												v912 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v904, v788), 1);
																												v913 = ceq_r(v911, v912);
																												v914 = v913;
																												v915 = bic_r(v904, v914);
																												v916 = any(&v915);
																												if v916 {
																													v925 = (words2(v180)[first(&v915)] as u32);
																													v926 = (words2(v911)[first(&v915)] as u32);
																													v927 = (words2(v912)[first(&v915)] as u32);
																													v928 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v915, v179, v925, v186, v926, v927);
																													v929 = bsl_r(v915, splat(if v928 { u32::MAX } else { 0 }), v913);
																													v932 = v929;
																													break 'b165;
																												} else {
																													v932 = v913;
																													break 'b165;
																												}
																											}
																											v933 = bsl_r(v904, v932, v902);
																											v919 = v933;
																											break 'b160;
																										} else {
																											v919 = v902;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v920 = v919;
																										v921 = and_r(v881, v920);
																										v922 = bic_r(v881, v920);
																										v923 = any(&v921);
																										if v923 {
																											v936 = bsl_r(v921, add_r(v726, splat(1u32 as u32)), v726);
																											v938 = add_r(v612, mul_r(splat(4u32 as u32), v726));
																											{ let i = words2(v938); stj_u32(v921, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v944 = v936;
																											break 'b169;
																										} else {
																											v944 = v726;
																											break 'b169;
																										}
																									}
																									v945 = any(&v922);
																									if v945 {
																										'b176: {
																											v947 = and_r(v922, v903);
																											v948 = bic_r(v922, v903);
																											v949 = any(&v947);
																											if v949 {
																												v953 = bsl_r(v947, add_r(v727, splat(1u32 as u32)), v727);
																												v955 = add_r(v612, mul_r(splat(4u32 as u32), v727));
																												{ let i = words2(v955); stj_u32(v947, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v961 = v953;
																												break 'b176;
																											} else {
																												v961 = v727;
																												break 'b176;
																											}
																										}
																										v962 = any(&v948);
																										if v962 {
																											v965 = bsl_r(v948, add_r(v728, splat(1u32 as u32)), v728);
																											v967 = add_r(v614, mul_r(splat(4u32 as u32), v728));
																											{ let i = words2(v967); stj_u32(v948, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v885, v886, v887, v888) = (v899, v944, v961, v965);
																											break 'b146;
																										} else {
																											(v885, v886, v887, v888) = (v899, v944, v961, v728);
																											break 'b146;
																										}
																									} else {
																										(v885, v886, v887, v888) = (v899, v944, v727, v728);
																										break 'b146;
																									}
																								} else {
																									(v885, v886, v887, v888) = (v899, v726, v727, v728);
																									break 'b146;
																								}
																							} else {
																								(v885, v886, v887, v888) = (v725, v726, v727, v728);
																								break 'b146;
																							}
																						}
																						(v973, v974, v975, v976) = (v785, splat(0u32 as u32), v748, v729);
																						'l148: loop {
																							'b157: {
																								v977 = any(&v973);
																								if v977 {
																									v983 = clt_r(v974, v747);
																									v984 = and_r(v973, v983);
																									v985 = any(&v984);
																									if v985 {
																										'b168: {
																											v990 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v975), 1);
																											v991 = add_r(v975, splat(4u32 as u32));
																											v994 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v991), 1);
																											v995 = add_r(v975, splat(8u32 as u32));
																											v998 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v995), 1);
																											v999 = add_r(v975, splat(12u32 as u32));
																											v1002 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v999), 1);
																											v1003 = add_r(v975, splat(28u32 as u32));
																											v1006 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v1003), 1);
																											v1007 = cne_r(v990, splat(5u32 as u32));
																											v1009 = and_r(v1007, cne_r(v990, splat(7u32 as u32)));
																											v1012 = and_r(v1009, ceq_r(and_r(v1002, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1014 = and_r(v1012, cne_r(v1006, splat(0u32 as u32)));
																											v1015 = v1014;
																											v1016 = and_r(v984, v1015);
																											v1017 = any(&v1016);
																											if v1017 {
																												v1021 = orr_r(v998, R(core::array::from_fn(|r| vshlq_u32(v1006.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1022 = (words2(v994)[first(&v1016)] as u32);
																												v1023 = (words2(v1021)[first(&v1016)] as u32);
																												v1024 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1016, v179, v182, v184, v1022, v1023);
																												v1025 = bsl_r(v1016, splat(if v1024 { u32::MAX } else { 0 }), v1014);
																												v1028 = v1025;
																												break 'b168;
																											} else {
																												v1028 = v1014;
																												break 'b168;
																											}
																										}
																										v1029 = v1028;
																										v1030 = and_r(v984, v1029);
																										v1032 = bsl_r(v1030, add_r(v976, splat(1u32 as u32)), v976);
																										v1037 = bsl_r(v984, add_r(v975, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v998)))), v975);
																										v1038 = bic_r(v984, v155);
																										v1039 = any(&v1038);
																										if v1039 {
																											v1042 = bsl_r(v1038, add_r(v974, splat(1u32 as u32)), v974);
																											(v973, v974, v975, v976) = (v1038, v1042, v1037, v1032);
																											continue 'l148;
																										} else {
																											(v979, v980) = (v1037, v1032);
																											break 'b157;
																										}
																									} else {
																										(v979, v980) = (v975, v976);
																										break 'b157;
																									}
																								} else {
																									(v979, v980) = (v975, v976);
																									break 'b157;
																								}
																							}
																							if v702 {
																								v1045 = add_r(v979, splat(12u32 as u32));
																								v1047 = add64(splat64(v179 as u64), cat_w(v1045, R([vdupq_n_u32(0); 2])));
																								v1048 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v1045), 1);
																								{ let i = words2(v1045); stj_u32(v785, orr_r(v1048, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v794, v795, v796, v797, v798, v799, v800, v801) = (v821, v830, v875, v885, v886, v887, v888, v980);
																								break 'b129;
																							} else {
																								(v794, v795, v796, v797, v798, v799, v800, v801) = (v821, v830, v875, v885, v886, v887, v888, v980);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v794, v795, v796, v797, v798, v799, v800, v801) = (v722, v723, v724, v725, v726, v727, v728, v729);
																					break 'b129;
																				}
																			}
																			v802 = bic_r(v734, v155);
																			v803 = any(&v802);
																			if v803 {
																				v1054 = bsl_r(v802, add_r(v719, splat(1u32 as u32)), v719);
																				(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v802, v1054, v774, v773, v794, v795, v796, v797, v798, v799, v800, v801);
																				continue 'l107;
																			} else {
																				(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v774, v773, v794, v795, v796, v797, v798, v799, v800, v801);
																				break 'b108;
																			}
																		} else {
																			(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																			break 'b108;
																		}
																	} else {
																		(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																		break 'b108;
																	}
																}
															} else {
																(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
																break 'b108;
															}
														}
														v715 = bic_r(v645, v155);
														v716 = any(&v715);
														if v716 {
															v1058 = bsl_r(v715, add_r(v618, splat(1u32 as u32)), v618);
															(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v715, v1058, v692, v693, v694, v695, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714);
															continue 'l77;
														} else {
															(v635, v636, v637, v638, v639, v640, v641) = (v714, v692, v708, v707, v693, v694, v695);
															break 'b88;
														}
													} else {
														(v635, v636, v637, v638, v639, v640, v641) = (v632, v619, v626, v625, v620, v621, v622);
														break 'b88;
													}
												} else {
													(v635, v636, v637, v638, v639, v640, v641) = (v632, v619, v626, v625, v620, v621, v622);
													break 'b88;
												}
											}
											if v157 {
												'b103: {
													(((v179.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v635)[last(&v156)] as u32));
													(((v179.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v636)[last(&v156)] as u32));
													(((v179.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v637)[last(&v156)] as u32));
													(((v179.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v428)[last(&v156)] as u32));
													(((v187 as u64)) as *mut u32).write_unaligned(v188);
													(((v179.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v156)] as u32));
													(((v179.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v156)] as u32));
													(((v179.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v156)] as u32));
													(((v179.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v612)[last(&v156)] as u32));
													(((v179.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v432)[last(&v156)] as u32));
													(((v179.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v614)[last(&v156)] as u32));
													(((v179.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v638)[last(&v156)] as u32));
													(((v179.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v431)[last(&v156)] as u32));
													v1087 = cne_r(v639, splat(0u32 as u32));
													v1088 = and_r(v156, v1087);
													v1089 = any(&v1088);
													if v1089 {
														(((v179.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v639)[last(&v1088)] as u32));
														(((v179.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v640)[last(&v1088)] as i32));
														(((v179.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v641)[last(&v1088)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1100 = v118.wrapping_add(408u64);
												v1102 = (((v179.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1100 as u64)) as *mut u32).write_unaligned(v1102.wrapping_sub(320u32));
												v1106 = cne_r(v636, splat(0u32 as u32));
												v1107 = and_r(v156, v1106);
												v1108 = any(&v1107);
												if v1108 {
													v1110 = v118.wrapping_add(360u64);
													(((v1110 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v639))[last(&v1107)] as u32));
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
						}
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

/// `wave_retract_clear_inner`, called.
pub(super) unsafe fn i6821ff6c15ccb8f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v42: u32;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v258: R<2>;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v308: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v319: R<4>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v336: R<4>;
	let mut v337: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v342: R<2>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<4>;
	let mut v384: R<2>;
	let mut v392: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v402: R<2>;
	let mut v403: R<4>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v420: R<4>;
	let mut v421: R<2>;
	let mut v422: R<4>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v426: R<2>;
	let mut v434: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v444: R<2>;
	let mut v445: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: R<4>;
	let mut v468: R<2>;
	v12 = k;
	v42 = 0u32;
	v58 = (l64(a3)[first(&v12)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v12, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 37376);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v12, v72);
		v74 = bic_r(v12, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words2(v70)[first(&v74)] as u32);
				v80 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				'b12: {
					v138 = add64(v93, splat64(20u64 as u64));
					v139 = lda_u32(v138, v135);
					v143 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v144 = and_r(v135, v143);
					v145 = bic_r(v135, v143);
					v146 = any(&v144);
					if v146 {
						v150 = lda_u32(add64(v87, splat64(8u64 as u64)), v144);
						v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v64, v150);
						v153 = lda_u32(add64(v151, splat64(320u64 as u64)), v144);
						v154 = add_r(splat(320u32 as u32), v153);
						v156 = lda_u32(add64(v151, splat64(616u64 as u64)), v144);
						v158 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v154, v156).0[r], vdupq_n_s32(-2))));
						v161 = v158;
						break 'b12;
					} else {
						v161 = splat(v42 as u32);
						break 'b12;
					}
				}
				'b15: {
					v164 = clt_r(v106, bsl_r(v145, splat(0u32 as u32), v161));
					v165 = and_r(v135, v164);
					v166 = any(&v165);
					if v166 {
						v168 = add64(v87, splat64(8u64 as u64));
						v169 = lda_u32(v168, v165);
						v170 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v165, v64, v169);
						v171 = lda_u32(v168, v165);
						v172 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v165, v64, v171);
						v174 = lda_u32(add64(v172, splat64(616u64 as u64)), v165);
						sta_u32(add64(v170, cat_w(add_r(v174, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v165, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v182 = lda_u32(v138, v135);
					v186 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v187 = and_r(v135, v186);
					v188 = bic_r(v135, v186);
					v189 = any(&v187);
					if v189 {
						v192 = lda_u32(add64(v87, splat64(12u64 as u64)), v187);
						v193 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v187, v64, v192);
						v195 = lda_u32(add64(v193, splat64(320u64 as u64)), v187);
						v196 = add_r(splat(320u32 as u32), v195);
						v198 = lda_u32(add64(v193, splat64(616u64 as u64)), v187);
						v200 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v196, v198).0[r], vdupq_n_s32(-2))));
						v203 = v200;
						break 'b18;
					} else {
						v203 = splat(v42 as u32);
						break 'b18;
					}
				}
				'b21: {
					v206 = clt_r(v106, bsl_r(v188, splat(0u32 as u32), v203));
					v207 = and_r(v135, v206);
					v208 = any(&v207);
					if v208 {
						v210 = add64(v87, splat64(12u64 as u64));
						v211 = lda_u32(v210, v207);
						v212 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, v64, v211);
						v213 = lda_u32(v210, v207);
						v214 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, v64, v213);
						v216 = lda_u32(add64(v214, splat64(616u64 as u64)), v207);
						sta_u32(add64(v212, cat_w(add_r(v216, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v207, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v224 = lda_u32(v138, v135);
					v228 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v224.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v229 = and_r(v135, v228);
					v230 = bic_r(v135, v228);
					v231 = any(&v229);
					if v231 {
						v234 = lda_u32(add64(v87, splat64(16u64 as u64)), v229);
						v235 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v229, v64, v234);
						v237 = lda_u32(add64(v235, splat64(320u64 as u64)), v229);
						v238 = add_r(splat(320u32 as u32), v237);
						v240 = lda_u32(add64(v235, splat64(616u64 as u64)), v229);
						v242 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v238, v240).0[r], vdupq_n_s32(-2))));
						v245 = v242;
						break 'b24;
					} else {
						v245 = splat(v42 as u32);
						break 'b24;
					}
				}
				'b27: {
					v248 = clt_r(v106, bsl_r(v230, splat(0u32 as u32), v245));
					v249 = and_r(v135, v248);
					v250 = any(&v249);
					if v250 {
						v252 = add64(v87, splat64(16u64 as u64));
						v253 = lda_u32(v252, v249);
						v254 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v249, v64, v253);
						v255 = lda_u32(v252, v249);
						v256 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v249, v64, v255);
						v258 = lda_u32(add64(v256, splat64(616u64 as u64)), v249);
						sta_u32(add64(v254, cat_w(add_r(v258, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v249, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v266 = lda_u32(v138, v135);
					v270 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v266.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v271 = and_r(v135, v270);
					v272 = bic_r(v135, v270);
					v273 = any(&v271);
					if v273 {
						v276 = lda_u32(add64(v87, splat64(20u64 as u64)), v271);
						v277 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v271, v64, v276);
						v279 = lda_u32(add64(v277, splat64(320u64 as u64)), v271);
						v280 = add_r(splat(320u32 as u32), v279);
						v282 = lda_u32(add64(v277, splat64(616u64 as u64)), v271);
						v284 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v280, v282).0[r], vdupq_n_s32(-2))));
						v287 = v284;
						break 'b30;
					} else {
						v287 = splat(v42 as u32);
						break 'b30;
					}
				}
				'b33: {
					v290 = clt_r(v106, bsl_r(v272, splat(0u32 as u32), v287));
					v291 = and_r(v135, v290);
					v292 = any(&v291);
					if v292 {
						v294 = add64(v87, splat64(20u64 as u64));
						v295 = lda_u32(v294, v291);
						v296 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v64, v295);
						v297 = lda_u32(v294, v291);
						v298 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v64, v297);
						v300 = lda_u32(add64(v298, splat64(616u64 as u64)), v291);
						sta_u32(add64(v296, cat_w(add_r(v300, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v291, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v308 = lda_u32(v138, v135);
					v312 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v308.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v313 = and_r(v135, v312);
					v314 = bic_r(v135, v312);
					v315 = any(&v313);
					if v315 {
						v318 = lda_u32(add64(v87, splat64(24u64 as u64)), v313);
						v319 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v313, v64, v318);
						v321 = lda_u32(add64(v319, splat64(320u64 as u64)), v313);
						v322 = add_r(splat(320u32 as u32), v321);
						v324 = lda_u32(add64(v319, splat64(616u64 as u64)), v313);
						v326 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v322, v324).0[r], vdupq_n_s32(-2))));
						v329 = v326;
						break 'b36;
					} else {
						v329 = splat(v42 as u32);
						break 'b36;
					}
				}
				'b39: {
					v332 = clt_r(v106, bsl_r(v314, splat(0u32 as u32), v329));
					v333 = and_r(v135, v332);
					v334 = any(&v333);
					if v334 {
						v336 = add64(v87, splat64(24u64 as u64));
						v337 = lda_u32(v336, v333);
						v338 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v333, v64, v337);
						v339 = lda_u32(v336, v333);
						v340 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v333, v64, v339);
						v342 = lda_u32(add64(v340, splat64(616u64 as u64)), v333);
						sta_u32(add64(v338, cat_w(add_r(v342, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v333, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v350 = lda_u32(v138, v135);
					v354 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v350.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v355 = and_r(v135, v354);
					v356 = bic_r(v135, v354);
					v357 = any(&v355);
					if v357 {
						v360 = lda_u32(add64(v87, splat64(28u64 as u64)), v355);
						v361 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v355, v64, v360);
						v363 = lda_u32(add64(v361, splat64(320u64 as u64)), v355);
						v364 = add_r(splat(320u32 as u32), v363);
						v366 = lda_u32(add64(v361, splat64(616u64 as u64)), v355);
						v368 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v364, v366).0[r], vdupq_n_s32(-2))));
						v371 = v368;
						break 'b42;
					} else {
						v371 = splat(v42 as u32);
						break 'b42;
					}
				}
				'b45: {
					v374 = clt_r(v106, bsl_r(v356, splat(0u32 as u32), v371));
					v375 = and_r(v135, v374);
					v376 = any(&v375);
					if v376 {
						v378 = add64(v87, splat64(28u64 as u64));
						v379 = lda_u32(v378, v375);
						v380 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v375, v64, v379);
						v381 = lda_u32(v378, v375);
						v382 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v375, v64, v381);
						v384 = lda_u32(add64(v382, splat64(616u64 as u64)), v375);
						sta_u32(add64(v380, cat_w(add_r(v384, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v375, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v392 = lda_u32(v138, v135);
					v396 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v392.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v397 = and_r(v135, v396);
					v398 = bic_r(v135, v396);
					v399 = any(&v397);
					if v399 {
						v402 = lda_u32(add64(v87, splat64(32u64 as u64)), v397);
						v403 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v397, v64, v402);
						v405 = lda_u32(add64(v403, splat64(320u64 as u64)), v397);
						v406 = add_r(splat(320u32 as u32), v405);
						v408 = lda_u32(add64(v403, splat64(616u64 as u64)), v397);
						v410 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v406, v408).0[r], vdupq_n_s32(-2))));
						v413 = v410;
						break 'b48;
					} else {
						v413 = splat(v42 as u32);
						break 'b48;
					}
				}
				'b51: {
					v416 = clt_r(v106, bsl_r(v398, splat(0u32 as u32), v413));
					v417 = and_r(v135, v416);
					v418 = any(&v417);
					if v418 {
						v420 = add64(v87, splat64(32u64 as u64));
						v421 = lda_u32(v420, v417);
						v422 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v417, v64, v421);
						v423 = lda_u32(v420, v417);
						v424 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v417, v64, v423);
						v426 = lda_u32(add64(v424, splat64(616u64 as u64)), v417);
						sta_u32(add64(v422, cat_w(add_r(v426, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v417, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v434 = lda_u32(v138, v135);
					v438 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v439 = and_r(v135, v438);
					v440 = bic_r(v135, v438);
					v441 = any(&v439);
					if v441 {
						v444 = lda_u32(add64(v87, splat64(36u64 as u64)), v439);
						v445 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v439, v64, v444);
						v447 = lda_u32(add64(v445, splat64(320u64 as u64)), v439);
						v448 = add_r(splat(320u32 as u32), v447);
						v450 = lda_u32(add64(v445, splat64(616u64 as u64)), v439);
						v452 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v448, v450).0[r], vdupq_n_s32(-2))));
						v455 = v452;
						break 'b54;
					} else {
						v455 = splat(v42 as u32);
						break 'b54;
					}
				}
				v458 = clt_r(v106, bsl_r(v440, splat(0u32 as u32), v455));
				v459 = and_r(v135, v458);
				v460 = any(&v459);
				if v460 {
					v462 = add64(v87, splat64(36u64 as u64));
					v463 = lda_u32(v462, v459);
					v464 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v459, v64, v463);
					v465 = lda_u32(v462, v459);
					v466 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v459, v64, v465);
					v468 = lda_u32(add64(v466, splat64(616u64 as u64)), v459);
					sta_u32(add64(v464, cat_w(add_r(v468, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v459, splat(0u32 as u32));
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
		i94b2e89cb0ca4238(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_passes_more`, called.
pub(super) unsafe fn i68ff8cbde2c23491(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		} else {
			ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v37);
		v39 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
		v40 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v41 = add64(v39, splat64(12u64 as u64));
		v42 = lda_u32(v41, v3);
		v44 = cge_r(v42, v40);
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = mul_r(splat(16u32 as u32), v42);
			sta_u32(v41, v46, v49);
			v51 = add64(v39, splat64(16u64 as u64));
			v52 = lda_u32(v51, v46);
			sta_u32(v51, v46, eor_r(v52, splat(1u32 as u32)));
			v56 = bsl_r(v46, clt_r(v49, v40), splat(if false { u32::MAX } else { 0 }));
			v59 = v56;
			break 'b6;
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v59;
}

/// `phase_ixmarks`, called.
pub(super) unsafe fn i69260cc553d031f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v23: u64;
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
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v143: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v181: R<2>;
	let mut v183: R<4>;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v201: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v202: R<2>;
	let mut v205: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = (l64(a1)[first(&v3)] as u64);
	v29 = eq64(a1, splat64(v27 as u64));
	v30 = bic_r(v3, v29);
	v31 = orr_r(v26, v30);
	v32 = (l64(a2)[first(&v3)] as u64);
	v34 = eq64(a2, splat64(v32 as u64));
	v35 = bic_r(v3, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		v39 = fla(cx.fp as u64 + 3584, 472);
		cpy(at((cx.fp as u64 + 3584), iota(0), 472), l64(a2), &v3, 472);
		v41 = fla(cx.fp as u64 + 3804, 472);
		v42 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v43 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v42); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v44 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v45 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v44); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v46 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 472);
		v48 = cge_r(v43, v46);
		v49 = and_r(v3, v48);
		v50 = bic_r(v3, v49);
		v51 = any(&v50);
		if v51 {
			v55 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v50, a0, v39, v43);
			v56 = fla(cx.fp as u64 + 22272, 472);
			cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 3584), &v50, 472);
			v58 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v50, a0, v56, v43);
			v62 = lda_u32(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
			v64 = cne_r(v62, splat(0u32 as u32));
			v65 = and_r(v50, v64);
			v66 = orr_r(v49, v65);
			v67 = bic_r(v50, v66);
			v68 = any(&v67);
			if v68 {
				v71 = lda_u64(a1, v67);
				v76 = lda_u32(add64(v71, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v67);
				v77 = lda_u64(a1, v67);
				v78 = add64(a1, splat64(20u64 as u64));
				v79 = lda_u32(v78, v67);
				v84 = lda_u64(add64(v77, cat_w(add_r(v79, mul_r(splat(8u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v67);
				v85 = add_r(v55, splat(32u32 as u32));
				v86 = (!3u32);
				v88 = cat_w(and_r(v85, splat(v86 as u32)), R([vdupq_n_u32(0); 2]));
				v91 = lda_u32(add64(a0, cat_w(v85, R([vdupq_n_u32(0); 2]))), v67);
				v95 = lo::<2, 4>(add64(v88, mul64(sx64(v91), splat64((4i64 as i64) as u64))));
				v96 = lo::<2, 4>(v84);
				v97 = fla(cx.fp as u64 + 3812, 472);
				v98 = ld_u32(((cx.fp as u64 + 3812)) as *const u8, iota(0), 472);
				v105 = lda_u32(add64(a0, cat_w(add_r(v95, mul_r(splat(4u32 as u32), and_r(v96, sub_r(v98, splat(1u32 as u32))))), R([vdupq_n_u32(0); 2]))), v67);
				v107 = lo::<2, 4>(shr64(v84, (32u64 as u32) % 64));
				v108 = (!1u32);
				v109 = and_r(v107, splat(v108 as u32));
				(v112, v113, v114, v115) = (v67, v45, v9, splat(v10 as u32));
				'l7: loop {
					v116 = any(&v112);
					if v116 {
						v118 = cgt_r(v113, v105);
						v122 = and_r(v118, cgt_r(add_r(v113, splat(8u32 as u32)), v45));
						v123 = and_r(v112, v122);
						v124 = any(&v123);
						if v124 {
							'b16: {
								v127 = lda_u64(a1, v123);
								v128 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
								v136 = lda_u32(add64(v127, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v43, v128), v113), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v123);
								v137 = lda_u64(a1, v123);
								v138 = lda_u32(v78, v123);
								v143 = lda_u64(add64(v137, cat_w(add_r(v138, mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 2]))), v123);
								v148 = cne_r(and_r((lo::<2, 4>(shr64(v143, (32u64 as u32) % 64))), splat(v108 as u32)), v109);
								v149 = and_r(v123, v148);
								v150 = bic_r(v123, v114);
								v151 = bic_r(v150, v149);
								v152 = bic_r(v151, v66);
								v153 = any(&v152);
								if v153 {
									'b17: {
										v156 = add64(v39, splat64(232u64 as u64));
										v157 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v158 = bsl_r(v152, { let w0 = words2(v136); let w1 = words2(v157); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
										v159 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v160 = bsl_r(v152, { let w0 = words2(v76); let w1 = words2(v159); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
										v161 = add64(v39, splat64(56u64 as u64));
										v162 = cat_w(v43, R([vdupq_n_u32(0); 2]));
										v164 = add64(v161, mul64(v162, splat64(32u64 as u64)));
										v165 = add64(v39, splat64(16u64 as u64));
										v168 = lda_u32(add64(v165, mul64(v162, splat64(4u64 as u64))), v152);
										v169 = i54a1e2cf883a563a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v152, v156, v158, v160, v164, v168);
										v170 = v169;
										v171 = and_r(v152, v170);
										v172 = any(&v171);
										if v172 {
											v181 = add_r(v55, splat(48u32 as u32));
											v183 = cat_w(and_r(v181, splat(v86 as u32)), R([vdupq_n_u32(0); 2]));
											v186 = lda_u32(add64(a0, cat_w(v181, R([vdupq_n_u32(0); 2]))), v171);
											v191 = bsl_r(v171, (lo::<2, 4>(add64(v183, mul64(sx64(v186), splat64((4i64 as i64) as u64))))), v115);
											v195 = add64(a0, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 2])));
											v196 = lda_u32(v195, v171);
											sta_u32(v195, v171, orr_r(v196, splat(1u32 as u32)));
											v201 = v191;
											break 'b17;
										} else {
											v201 = v115;
											break 'b17;
										}
									}
									v202 = orr_r(v114, v152);
									(v175, v176) = (v202, v201);
									break 'b16;
								} else {
									(v175, v176) = (v114, v115);
									break 'b16;
								}
							}
							v177 = bic_r(v123, v175);
							v178 = bic_r(v177, v66);
							v179 = any(&v178);
							if v179 {
								v205 = bsl_r(v178, sub_r(v113, splat(1u32 as u32)), v113);
								(v112, v113, v114, v115) = (v178, v205, v175, v176);
								continue 'l7;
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
	} else {
		i905744087f37237b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, v27, v32, a3, a4);
		return ;
	}
}

/// `order_passes_again_inner`, called.
pub(super) unsafe fn i6933b71ead963111(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v88: u64;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v173: R<2>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 2])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i59100548089a0189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words2(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words2(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = i844fcb98eb031045(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words2(v168)[first(&v120)] as u32);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
							continue 'l3;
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
			if v61 {
				i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

