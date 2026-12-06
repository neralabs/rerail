//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `runs_get`, called.
pub(super) unsafe fn if338e60b710b9b91(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `sk_add_shared`, called.
pub(super) unsafe fn if345c9e908fe28dd(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			icb4a413ca2f6c61a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `order_open_items_inner`, called.
pub(super) unsafe fn if364e41469d77050(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v41: bool;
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
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: bool;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v165: u32;
	let mut v170: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v6, v60);
	v62 = bic_r(v6, v61);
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
					(v84, v85) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(32512), 144);
								v149 = (l64(v146)[first(&v115) & 7] as u64);
								if337dcddb53ff2a8(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v142, v145);
								v151 = (cx.fp as u64).wrapping_add(52224);
								cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 144), [(v151 as u64); 8], &v115, 144);
								v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32512).wrapping_add(136u64)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
								v155 = bsl_r(v115, v154, v85);
								v157 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v158 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v157);
								v159 = (words2(v155)[first(&v115) & 7] != 0);
								if v159 {
									(v162, v163) = (0u32, v155);
									break 'b27;
								} else {
									(v162, v163) = (1u32, v155);
									break 'b27;
								}
							} else {
								(v162, v163) = (v45, v85);
								break 'b27;
							}
						}
						v165 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v162 as u32)))[first(&v62) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v165);
						if v63 {
							v170 = v84.wrapping_add(1u32);
							if v63 {
								if ((v170 < v48)) {
									(v84, v85) = (v170, v163);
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

/// `drop_parts_clear_items_inner`, called.
pub(super) unsafe fn if3827904627ac099(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i4010bc9f10a0917b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `runs_set`, called.
pub(super) unsafe fn if3928362ccaefdd4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encplan`'s chunk of every lane.
pub(super) unsafe fn if398a13710cbe631(cx: Cx) {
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
	i10aad34077b1b698(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `reach`, called.
pub(super) unsafe fn if3c3f1fec38a7e9d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `text_same`, called.
pub(super) unsafe fn if474db75ffc7253d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i55d9ff74be4fd881(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = i55d9ff74be4fd881(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn if4b323701051786c(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v53: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v43 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `k0_doc`, called.
pub(super) unsafe fn if4d7ff0e7f6b27db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
	v21 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v18), 1);
	v23 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v21)));
	v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
	v29 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v26), 1);
	v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
	v35 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v32), 1);
	v37 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v35)));
	v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
	v43 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v40), 1);
	v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
	v49 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v46), 1);
	v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
	v55 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v52), 1);
	v57 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words2(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i37e543553c048249(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn if501d498e7fd9892(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v25)) as u32), v20);
		v29 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (words2(v38)[first(&v67) & 7] as u32);
					v69 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, a0, a1, a2, 4u32, v68);
					v70 = bsl_r(v67, splat(v69 as u32), v60);
					v71 = bic_r(v58, v67);
					(v58, v59, v60) = (v71, v67, v70);
					continue 'l3;
				} else {
					v73 = bsl_r(v44, v60, v41);
					v49 = v73;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `probe_of_words`, called.
pub(super) unsafe fn if52e5eb115b3df2c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v41: R<4>;
	let mut v60: u32;
	'b3: {
		v0 = k;
		v10 = fla((cx.fp as u64).wrapping_add(6656), 368);
		v11 = fla((cx.fp as u64).wrapping_add(18432), 368);
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v19 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v12, a1);
			v23 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v29 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v36, v37, v38) = (v0, 0u32, v28);
	'l4: loop {
		'b9: {
			v39 = any(&v36);
			if v39 {
				v45 = clt_r(splat(v37 as u32), a4);
				v46 = and_r(v36, v45);
				v47 = any(&v46);
				if v47 {
					v50 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v51 = (v37 as u64);
					v55 = orr_r(v38, splat64(v51.wrapping_shl(((4u32.wrapping_mul(v37) as u64)) as u32) as u64));
					{ let i = words2(iota(0)); stj_u64(v46, v55, |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v57 = bsl_w(v46, v55, v38);
					if v47 {
						v60 = v37.wrapping_add(1u32);
						(v36, v37, v38) = (v46, v60, v57);
						continue 'l4;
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
		v41 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `runs_same`, called.
pub(super) unsafe fn if531ae44144dd979(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v52: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, splat(v25 as u32));
							v42 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, splat(v25 as u32));
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v52 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v48, v52, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = iebd1136bc6127476(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `ch_insert_patterns`, called.
pub(super) unsafe fn if55e88e683dd812e(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v4: R<2>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v51: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v59: bool;
	let mut v56: bool;
	let mut v61: bool;
	let mut v64: bool;
	let mut v326: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v89: u32;
	let mut v96: u32;
	let mut v103: u32;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v83: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v130: u32;
	let mut v134: u32;
	let mut v84: bool;
	let mut v154: u32;
	let mut v318: u32;
	let mut v146: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v155: bool;
	let mut v160: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v175: u32;
	let mut v242: u32;
	let mut v183: u32;
	let mut v187: u32;
	let mut v190: bool;
	let mut v310: u32;
	let mut v193: u32;
	let mut v200: u32;
	let mut v204: u32;
	let mut v205: bool;
	let mut v255: u32;
	let mut v207: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v236: bool;
	let mut v252: u32;
	let mut v304: u32;
	let mut v239: u32;
	let mut v308: u32;
	let mut v264: u32;
	let mut v274: u32;
	let mut v298: bool;
	let mut v276: u32;
	let mut v301: u32;
	'b4: {
		v4 = k;
		v27 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v34, v35) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v37 = 2784u32.wrapping_add(16u32.wrapping_mul(v34));
					v40 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 != 0u32)) {
						v55 = v35;
						break 'b7;
					} else {
						'b12: {
							v59 = (v44 > 0u32);
							if v59 {
								v61 = ic429ce5ed97b273b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v31, v34);
								v64 = v61;
								break 'b12;
							} else {
								v64 = v59;
								break 'b12;
							}
						}
						if ((0u32 < v44)) {
							(v67, v68) = (0u32, v35);
							'l19: loop {
								'b35: {
									'b24: {
										v74 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v40.wrapping_add(v67))) as u64))) as u64)) as *const u32).read_unaligned();
										v78 = (((a0.wrapping_add(((v74.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
										v79 = v74.wrapping_add(48u32);
										if v64 {
											'b25: {
												v89 = (((a0.wrapping_add(((v74.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v89 == 0u32)) {
													v96 = 0u32;
													break 'b25;
												} else {
													if ((v89 == 2u32)) {
														v96 = 3u32;
														break 'b25;
													} else {
														v103 = (((a0.wrapping_add(((v74.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v103 == 4294967295u32)) {
															v96 = 1u32;
															break 'b25;
														} else {
															v96 = 2u32;
															break 'b25;
														}
													}
												}
											}
											if ((v96 == 3u32)) {
												v83 = v68;
												break 'b35;
											} else {
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									idaf6e3de0fc5831b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v74);
									if ((0u32 < v78)) {
										(v113, v114, v115) = (v79, v68, 0u32);
										'l34: loop {
											'b42: {
												v118 = (((a0.wrapping_add(((v113 as u64))) as u64)) as *const u32).read_unaligned();
												v122 = (((a0.wrapping_add(((v113.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v125 = a0.wrapping_add(((v113.wrapping_add(8u32) as u64)));
												v126 = (((v125 as u64)) as *const u32).read_unaligned();
												v130 = (((a0.wrapping_add(((v113.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v134 = (((a0.wrapping_add(((v113.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v118 == 2u32)) {
													if ((((v130 & 33423360u32)) != 0u32)) {
														v146 = (((a0.wrapping_add(((v113.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
														v147 = (((v125 as u64)) as *const u32).read_unaligned();
														v151 = v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v147))));
														(v157, v158, v159) = (0u32, v151, v114);
														'l45: loop {
															'b57: {
																v160 = 17u32.wrapping_add(v157);
																if ((((v130.wrapping_shr(v160 as u32) & 1u32)) != 0u32)) {
																	v168 = (((a0.wrapping_add(((v158.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v169 = i4809e0cb19bd3ce1(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v158, v146, 1u32);
																	v171 = (v168 & ((!v169)));
																	if ((v171 != 0u32)) {
																		v183 = (((a0.wrapping_add(((v158.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v187 = (((a0.wrapping_add(((v158.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v190 = i0da1c33545a799dd(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v27, v29, v183, ((v187 | v171.wrapping_shl(16u32 as u32))));
																		if v190 {
																			v193 = v159.wrapping_add(1u32);
																			v175 = v193;
																			break 'b57;
																		} else {
																			v175 = v159;
																			break 'b57;
																		}
																	} else {
																		v175 = v159;
																		break 'b57;
																	}
																} else {
																	v175 = v159;
																	break 'b57;
																}
															}
															if ((v130.wrapping_shr(v160.wrapping_add(1u32) as u32) == 0u32)) {
																v154 = v175;
																break 'b42;
															} else {
																v200 = (((a0.wrapping_add(((v158.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v204 = v158.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v200))));
																v205 = any(&v4);
																if v205 {
																	v207 = v157.wrapping_add(1u32);
																	if v205 {
																		if ((v207 < 8u32)) {
																			(v157, v158, v159) = (v207, v204, v175);
																			continue 'l45;
																		} else {
																			v154 = v175;
																			break 'b42;
																		}
																	} else {
																		v154 = v175;
																		break 'b42;
																	}
																} else {
																	v154 = v175;
																	break 'b42;
																}
															}
														}
													} else {
														v154 = v114;
														break 'b42;
													}
												} else {
													v154 = v114;
													break 'b42;
												}
											}
											'b54: {
												v155 = any(&v4);
												if v155 {
													'b60: {
														if ((v118 != 5u32)) {
															if ((v118 != 7u32)) {
																if ((v118 != 9u32)) {
																	if ((((v130 & 255u32)) == 255u32)) {
																		if ((v134 != 0u32)) {
																			v236 = i0da1c33545a799dd(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v27, v29, v122, ((v126 | v134.wrapping_shl(16u32 as u32))));
																			if v236 {
																				v239 = v154.wrapping_add(1u32);
																				v242 = v239;
																				break 'b60;
																			} else {
																				v242 = v154;
																				break 'b60;
																			}
																		} else {
																			v242 = v154;
																			break 'b60;
																		}
																	} else {
																		v242 = v154;
																		break 'b60;
																	}
																} else {
																	v242 = v154;
																	break 'b60;
																}
															} else {
																v242 = v154;
																break 'b60;
															}
														} else {
															v242 = v154;
															break 'b60;
														}
													}
													'b79: {
														if v155 {
															if ((0u32 < v126)) {
																(v244, v245) = (0u32, 0u32);
																'l86: loop {
																	'b103: {
																		'b98: {
																			v252 = (((a0.wrapping_add(((v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v244)))) as u64))) as u64)) as *const u32).read_unaligned();
																			if ((v252 == 1u32)) {
																				break 'b98;
																			} else {
																				if ((v252 == 4u32)) {
																					break 'b98;
																				} else {
																					if ((v252 == 5u32)) {
																						break 'b98;
																					} else {
																						v274 = v245;
																						break 'b103;
																					}
																				}
																			}
																		}
																		v264 = (v245 | 1u32.wrapping_shl(v244 as u32));
																		v274 = v264;
																		break 'b103;
																	}
																	if v155 {
																		v276 = v244.wrapping_add(1u32);
																		if v155 {
																			if ((v276 < v126)) {
																				(v244, v245) = (v276, v274);
																				continue 'l86;
																			} else {
																				v255 = v274;
																				break 'b79;
																			}
																		} else {
																			v255 = v274;
																			break 'b79;
																		}
																	} else {
																		v255 = v274;
																		break 'b79;
																	}
																}
															} else {
																v255 = 0u32;
																break 'b79;
															}
														} else {
															v255 = 0u32;
															break 'b79;
														}
													}
													'b97: {
														if ((v118 == 1u32)) {
															if ((((v130.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																if ((((v130 & 255u32)) == 255u32)) {
																	if ((v255 != 0u32)) {
																		v298 = i0da1c33545a799dd(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v27, v29, v122, ((v126 | v255.wrapping_shl(16u32 as u32))));
																		if v298 {
																			v301 = v242.wrapping_add(1u32);
																			v304 = v301;
																			break 'b97;
																		} else {
																			v304 = v242;
																			break 'b97;
																		}
																	} else {
																		v304 = v242;
																		break 'b97;
																	}
																} else {
																	v304 = v242;
																	break 'b97;
																}
															} else {
																v304 = v242;
																break 'b97;
															}
														} else {
															v304 = v242;
															break 'b97;
														}
													}
													v308 = v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v126))));
													(v218, v219) = (v308, v304);
													break 'b54;
												} else {
													(v218, v219) = (v113, v154);
													break 'b54;
												}
											}
											if v155 {
												v310 = v115.wrapping_add(1u32);
												if v155 {
													if ((v310 < v78)) {
														(v113, v114, v115) = (v218, v219, v310);
														continue 'l34;
													} else {
														v83 = v219;
														break 'b35;
													}
												} else {
													v83 = v219;
													break 'b35;
												}
											} else {
												v83 = v219;
												break 'b35;
											}
										}
									} else {
										v83 = v68;
										break 'b35;
									}
								}
								v84 = any(&v4);
								if v84 {
									v318 = v67.wrapping_add(1u32);
									if v84 {
										if ((v318 < v44)) {
											(v67, v68) = (v318, v83);
											continue 'l19;
										} else {
											v55 = v83;
											break 'b7;
										}
									} else {
										v55 = v83;
										break 'b7;
									}
								} else {
									v55 = v83;
									break 'b7;
								}
							}
						} else {
							v55 = v35;
							break 'b7;
						}
					}
				}
				v56 = any(&v4);
				if v56 {
					v326 = v34.wrapping_add(1u32);
					if v56 {
						if ((v326 < a1)) {
							(v34, v35) = (v326, v55);
							continue 'l3;
						} else {
							v51 = v55;
							break 'b4;
						}
					} else {
						v51 = v55;
						break 'b4;
					}
				} else {
					v51 = v55;
					break 'b4;
				}
			}
		} else {
			v51 = 0u32;
			break 'b4;
		}
	}
	return v51;
}

/// `k0_walk`, called.
#[inline(never)]
pub(super) unsafe fn if563db079ce6cbe0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v133: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v346: bool;
	let mut v766: R<4>;
	let mut v767: R<4>;
	let mut v768: R<2>;
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v373: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v441: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v483: R<4>;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v695: i64;
	let mut v697: R<4>;
	let mut v699: R<4>;
	let mut v704: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v709: R<2>;
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v542: bool;
	let mut v719: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v720: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v557: i64;
	let mut v559: R<4>;
	let mut v561: R<4>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v678: i64;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v608: R<4>;
	let mut v609: R<4>;
	let mut v610: i64;
	let mut v612: R<4>;
	let mut v614: R<4>;
	let mut v619: R<2>;
	let mut v736: R<4>;
	let mut v737: i64;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v624: R<2>;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v753: u32;
	let mut v634: u32;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v651: R<4>;
	let mut v652: i64;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v668: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v57 = ib15d60d8351f002f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v58 = v57;
		v59 = and_r(v1, v58);
		v60 = any(&v59);
		if v60 {
			v62 = ia35127f053dd8f45(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v59, a0, a1, a2, a3);
			(v65, v66) = (v59, v62);
			break 'b3;
		} else {
			(v65, v66) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v67 = bic_r(v1, v65);
		v68 = any(&v67);
		if v68 {
			'b9: {
				v70 = add64(a0, splat64(24u64 as u64));
				v71 = lda_u64(v70, v67);
				v72 = add64(a0, splat64(8u64 as u64));
				v73 = lda_u64(v72, v67);
				v74 = add64(a0, splat64(40u64 as u64));
				v75 = lda_u64(v72, v67);
				v76 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, v73, v74, v75, a2);
				v81 = lda_u32(add64(v71, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v67);
				v84 = cne_r(and_r(v81, splat(65535u32 as u32)), splat(21u32 as u32));
				v85 = and_r(v67, v84);
				v86 = any(&v85);
				if v86 {
					sta_u32(a3, v85, a2);
					v92 = bsl_r(v85, splat(4u32 as u32), v66);
					v93 = orr_r(v65, v85);
					(v96, v97) = (v93, v92);
					break 'b9;
				} else {
					(v96, v97) = (v65, v66);
					break 'b9;
				}
			}
			v98 = bic_r(v67, v96);
			v99 = any(&v98);
			if v99 {
				v101 = lda_u64(v72, v98);
				v102 = lda_u64(v72, v98);
				v103 = i015438a6f8ded142(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v98, v101, v74, v102, a2);
				(v106, v107, v108, v109) = (v98, v103, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v110 = any(&v106);
						if v110 {
							v120 = cne_r(v107, splat(4294967295u32 as u32));
							v121 = and_r(v106, v120);
							v122 = any(&v121);
							if v122 {
								v125 = lda_u64(v70, v121);
								v126 = lda_u64(v72, v121);
								v127 = lda_u64(v72, v121);
								v128 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v121, v126, v74, v127, v107);
								v133 = lda_u32(add64(v125, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v128)), R([vdupq_n_u32(0); 2]))), v121);
								v138 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v133, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v139 = and_r(v121, v138);
								v141 = ceq_r(v108, splat(0u32 as u32));
								v142 = bic_r(v139, v141);
								v144 = bsl_r(v139, bsl_r(v142, v109, v107), v109);
								v146 = bsl_r(v139, add_r(v108, splat(1u32 as u32)), v108);
								v147 = bic_r(v121, v96);
								v148 = any(&v147);
								if v148 {
									v151 = lda_u64(v72, v147);
									v152 = lda_u64(v72, v147);
									v153 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v151, v74, v152, v107);
									v154 = lda_u64(v72, v147);
									v155 = lda_u64(v72, v147);
									v156 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v154, v74, v155, a2);
									v158 = clt_r(v153, v156);
									v159 = bic_r(v147, v158);
									v160 = bsl_r(v159, splat(4294967295u32 as u32), v153);
									(v106, v107, v108, v109) = (v147, v160, v146, v144);
									continue 'l12;
								} else {
									(v112, v113) = (v146, v144);
									break 'b17;
								}
							} else {
								(v112, v113) = (v108, v109);
								break 'b17;
							}
						} else {
							(v112, v113) = (v108, v109);
							break 'b17;
						}
					}
					'b22: {
						v115 = cne_r(v112, splat(1u32 as u32));
						v116 = and_r(v98, v115);
						v117 = any(&v116);
						if v117 {
							sta_u32(a3, v116, a2);
							v164 = bsl_r(v116, splat(5u32 as u32), v97);
							v165 = orr_r(v96, v116);
							(v168, v169) = (v165, v164);
							break 'b22;
						} else {
							(v168, v169) = (v96, v97);
							break 'b22;
						}
					}
					v170 = bic_r(v98, v168);
					v171 = any(&v170);
					if v171 {
						'b27: {
							v173 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v170, a0, v113, 29u32);
							v175 = cne_r(v173, splat(4294967295u32 as u32));
							v176 = and_r(v170, v175);
							v177 = any(&v176);
							if v177 {
								sta_u32(a3, v176, v113);
								v181 = bsl_r(v176, splat(6u32 as u32), v169);
								v182 = orr_r(v168, v176);
								(v185, v186) = (v182, v181);
								break 'b27;
							} else {
								(v185, v186) = (v168, v169);
								break 'b27;
							}
						}
						v187 = bic_r(v170, v185);
						v188 = any(&v187);
						if v188 {
							'b32: {
								v190 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v187, a0, a2, 28u32);
								v192 = cne_r(v190, splat(4294967295u32 as u32));
								v193 = and_r(v187, v192);
								v194 = any(&v193);
								if v194 {
									sta_u32(a3, v193, a2);
									v198 = bsl_r(v193, splat(7u32 as u32), v186);
									v199 = orr_r(v185, v193);
									(v202, v203) = (v199, v198);
									break 'b32;
								} else {
									(v202, v203) = (v185, v186);
									break 'b32;
								}
							}
							v204 = bic_r(v187, v202);
							v205 = any(&v204);
							if v205 {
								v207 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v208 = i1f9708a8fe4b0241(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v204, a0, v113, v207, a3);
								v210 = cne_r(v208, splat(4294967295u32 as u32));
								v211 = and_r(v204, v210);
								v212 = bsl_r(v211, v208, v203);
								v213 = orr_r(v202, v211);
								v214 = bic_r(v204, v213);
								v215 = any(&v214);
								if v215 {
									'b39: {
										v218 = add64(a0, splat64(176u64 as u64));
										v219 = lda_u64(v218, v214);
										v220 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v221 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a1, 0u32, v219, v220, v221, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v223 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a0, v113, 30u32);
										v225 = cne_r(v223, splat(4294967295u32 as u32));
										v226 = and_r(v214, v225);
										v227 = any(&v226);
										if v227 {
											v230 = idc06288e052b0644(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a1, a2, splat((-1i64 as i32) as u32), v223, a3);
											v232 = cne_r(v230, splat(4294967295u32 as u32));
											v233 = and_r(v226, v232);
											v234 = bsl_r(v233, v230, v212);
											v235 = orr_r(v213, v233);
											(v238, v239) = (v235, v234);
											break 'b39;
										} else {
											(v238, v239) = (v213, v212);
											break 'b39;
										}
									}
									v240 = bic_r(v214, v238);
									v241 = any(&v240);
									if v241 {
										v243 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v240, a0, a2, 27u32);
										v245 = ceq_r(v243, splat(4294967295u32 as u32));
										v246 = and_r(v240, v245);
										v247 = bsl_r(v246, splat(4294967295u32 as u32), v239);
										v248 = orr_r(v238, v246);
										v249 = bic_r(v240, v248);
										v250 = any(&v249);
										if v250 {
											'b46: {
												v253 = lda_u64(v70, v249);
												v254 = lda_u64(v72, v249);
												v255 = lda_u64(v72, v249);
												v256 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v249, v254, v74, v255, v243);
												v261 = lda_u32(add64(v253, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v256)), R([vdupq_n_u32(0); 2]))), v249);
												v264 = cne_r(and_r(v261, splat(65535u32 as u32)), splat(23u32 as u32));
												v265 = and_r(v249, v264);
												v266 = any(&v265);
												if v266 {
													sta_u32(a3, v265, v243);
													v270 = bsl_r(v265, splat(8u32 as u32), v247);
													v271 = orr_r(v248, v265);
													(v274, v275) = (v271, v270);
													break 'b46;
												} else {
													(v274, v275) = (v248, v247);
													break 'b46;
												}
											}
											v276 = bic_r(v249, v274);
											v277 = any(&v276);
											if v277 {
												v279 = lda_u64(v72, v276);
												v280 = lda_u64(v72, v276);
												v281 = i015438a6f8ded142(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v276, v279, v74, v280, v243);
												(v284, v285, v286, v287, v288) = (v276, v281, v274, splat((0i64 as i32) as u32), v275);
												'l49: loop {
													'b54: {
														v289 = any(&v284);
														if v289 {
															v297 = cne_r(v285, splat(4294967295u32 as u32));
															v298 = and_r(v284, v297);
															v299 = any(&v298);
															if v299 {
																'b59: {
																	v302 = i31d9c4e5d0a5e6a2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v298, a0, v285);
																	v304 = ceq_r(v302, R([vdupq_n_u32(0); 2]));
																	v305 = and_r(v298, v304);
																	v306 = bic_r(v298, v305);
																	v307 = bic_r(v306, v286);
																	v308 = any(&v307);
																	if v308 {
																		'b60: {
																			v311 = lda_u64(v70, v307);
																			v312 = lda_u64(v72, v307);
																			v313 = lda_u64(v72, v307);
																			v314 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v307, v312, v74, v313, v285);
																			v319 = lda_u32(add64(v311, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v314)), R([vdupq_n_u32(0); 2]))), v307);
																			v320 = and_r(v319, splat(65535u32 as u32));
																			v322 = ceq_r(v320, splat(25u32 as u32));
																			v323 = and_r(v307, v322);
																			v324 = bic_r(v307, v322);
																			v325 = any(&v323);
																			if v325 {
																				v335 = lda_u64(add64(a0, splat64(184u64 as u64)), v323);
																				v336 = iac77a5cbdee29851(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v323, a0, a1, a2, v287, v335, v285, a3);
																				v338 = cne_r(v336, splat(4294967295u32 as u32));
																				v339 = and_r(v323, v338);
																				v340 = bsl_r(v339, v336, v288);
																				v341 = orr_r(v286, v339);
																				(v344, v345) = (v340, v341);
																				break 'b60;
																			} else {
																				(v344, v345) = (v288, v286);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v346 = any(&v324);
																			if v346 {
																				'b70: {
																					v349 = ceq_r(v320, splat(26u32 as u32));
																					v350 = and_r(v324, v349);
																					v351 = bic_r(v324, v349);
																					v352 = any(&v350);
																					if v352 {
																						'b71: {
																							v364 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v350, a0, v285, 33u32);
																							v366 = ceq_r(v364, splat(4294967295u32 as u32));
																							v367 = and_r(v350, v366);
																							v368 = any(&v367);
																							if v368 {
																								sta_u32(a3, v367, v285);
																								v376 = bsl_r(v367, splat(9u32 as u32), v344);
																								v377 = orr_r(v345, v367);
																								(v380, v381) = (v377, v376);
																								break 'b71;
																							} else {
																								(v380, v381) = (v345, v344);
																								break 'b71;
																							}
																						}
																						v382 = bic_r(v350, v305);
																						v383 = bic_r(v382, v380);
																						v384 = any(&v383);
																						if v384 {
																							'b83: {
																								v386 = lda_u64(v70, v383);
																								v387 = lda_u64(v72, v383);
																								v388 = lda_u64(v72, v383);
																								v389 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v383, v387, v74, v388, v364);
																								v394 = lda_u32(add64(v386, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v389)), R([vdupq_n_u32(0); 2]))), v383);
																								v397 = cne_r(and_r(v394, splat(65535u32 as u32)), splat(25u32 as u32));
																								v398 = and_r(v383, v397);
																								v399 = any(&v398);
																								if v399 {
																									sta_u32(a3, v398, v364);
																									v403 = bsl_r(v398, splat(10u32 as u32), v381);
																									v404 = orr_r(v380, v398);
																									(v407, v408) = (v404, v403);
																									break 'b83;
																								} else {
																									(v407, v408) = (v380, v381);
																									break 'b83;
																								}
																							}
																							v409 = bic_r(v383, v305);
																							v410 = bic_r(v409, v407);
																							v411 = any(&v410);
																							if v411 {
																								v414 = lda_u64(add64(a0, splat64(192u64 as u64)), v410);
																								v415 = iac77a5cbdee29851(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v410, a0, a1, a2, v287, v414, v364, a3);
																								v417 = cne_r(v415, splat(4294967295u32 as u32));
																								v418 = and_r(v410, v417);
																								v419 = bsl_r(v418, v415, v408);
																								v420 = orr_r(v407, v418);
																								(v371, v372) = (v419, v420);
																								break 'b70;
																							} else {
																								(v371, v372) = (v408, v407);
																								break 'b70;
																							}
																						} else {
																							(v371, v372) = (v381, v380);
																							break 'b70;
																						}
																					} else {
																						(v371, v372) = (v344, v345);
																						break 'b70;
																					}
																				}
																				v373 = any(&v351);
																				if v373 {
																					'b82: {
																						v424 = ceq_r(v320, splat(27u32 as u32));
																						v425 = and_r(v351, v424);
																						v426 = bic_r(v351, v424);
																						v427 = any(&v425);
																						if v427 {
																							'b84: {
																								v430 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v425, a0, v285, 35u32);
																								v432 = ceq_r(v430, splat(4294967295u32 as u32));
																								v433 = and_r(v425, v432);
																								v434 = any(&v433);
																								if v434 {
																									sta_u32(a3, v433, v285);
																									v444 = bsl_r(v433, splat(11u32 as u32), v371);
																									v445 = orr_r(v372, v433);
																									(v448, v449) = (v445, v444);
																									break 'b84;
																								} else {
																									(v448, v449) = (v372, v371);
																									break 'b84;
																								}
																							}
																							v450 = bic_r(v425, v305);
																							v451 = bic_r(v450, v448);
																							v452 = any(&v451);
																							if v452 {
																								'b93: {
																									v454 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v451, a0, v285, 36u32);
																									v456 = ceq_r(v454, splat(4294967295u32 as u32));
																									v457 = bic_r(v451, v456);
																									v458 = any(&v457);
																									if v458 {
																										v461 = lda_u64(v70, v457);
																										v462 = lda_u64(v72, v457);
																										v463 = lda_u64(v72, v457);
																										v464 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v457, v462, v74, v463, v454);
																										v469 = lda_u32(add64(v461, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v464)), R([vdupq_n_u32(0); 2]))), v457);
																										v471 = bsl_r(v457, and_r(v469, splat(65535u32 as u32)), splat(0u32 as u32));
																										v474 = v471;
																										break 'b93;
																									} else {
																										v474 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v475 = ceq_r(v474, splat(31u32 as u32));
																									v477 = orr_r(v475, ceq_r(v474, splat(32u32 as u32)));
																									v478 = v477;
																									v479 = and_r(v451, v478);
																									v480 = any(&v479);
																									if v480 {
																										v483 = lda_u64(add64(a0, splat64(16u64 as u64)), v479);
																										v488 = lda_u32(add64(v483, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 2]))), v479);
																										v489 = cat_w(v488, R([vdupq_n_u32(0); 2]));
																										v491 = lda_u64(add64(a0, splat64(216u64 as u64)), v479);
																										v493 = bsl_r(v479, eq64(v489, v491), v477);
																										v496 = v493;
																										break 'b96;
																									} else {
																										v496 = v477;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v497 = v496;
																									v498 = and_r(v451, v497);
																									v499 = any(&v498);
																									if v499 {
																										'b102: {
																											v501 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v498, a0, v285, 34u32);
																											v503 = ceq_r(v501, splat(4294967295u32 as u32));
																											v504 = and_r(v498, v503);
																											v505 = any(&v504);
																											if v505 {
																												sta_u32(a3, v504, v285);
																												v517 = bsl_r(v504, splat(12u32 as u32), v449);
																												v518 = orr_r(v448, v504);
																												(v521, v522) = (v518, v517);
																												break 'b102;
																											} else {
																												(v521, v522) = (v448, v449);
																												break 'b102;
																											}
																										}
																										v523 = bic_r(v498, v305);
																										v524 = bic_r(v523, v521);
																										v525 = any(&v524);
																										if v525 {
																											'b114: {
																												v527 = v475;
																												v528 = and_r(v524, v527);
																												v529 = bic_r(v524, v527);
																												v530 = any(&v528);
																												if v530 {
																													'b117: {
																														v533 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v528, a0, v454, 39u32);
																														v535 = ceq_r(v533, splat(4294967295u32 as u32));
																														v536 = and_r(v528, v535);
																														v537 = any(&v536);
																														if v537 {
																															sta_u32(a3, v536, v454);
																															v545 = bsl_r(v536, splat(16u32 as u32), v522);
																															v546 = orr_r(v521, v536);
																															(v549, v550) = (v546, v545);
																															break 'b117;
																														} else {
																															(v549, v550) = (v521, v522);
																															break 'b117;
																														}
																													}
																													v551 = bic_r(v528, v305);
																													v552 = bic_r(v551, v549);
																													v553 = any(&v552);
																													if v553 {
																														v555 = lda_u64(v218, v552);
																														v556 = sx64(v287);
																														v557 = ((-1i64 as i32) as i64);
																														v559 = lda_u64(add64(a0, splat64(208u64 as u64)), v552);
																														v561 = lda_u64(add64(a0, splat64(16u64 as u64)), v552);
																														v566 = lda_u32(add64(v561, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v533)), R([vdupq_n_u32(0); 2]))), v552);
																														ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a1, 1u32, v555, v220, v556, splat64(v557 as u64), v559, cat_w(v566, R([vdupq_n_u32(0); 2])));
																														v569 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a0, v454, 30u32);
																														v571 = cne_r(v569, splat(4294967295u32 as u32));
																														v572 = and_r(v552, v571);
																														v573 = any(&v572);
																														if v573 {
																															v576 = idc06288e052b0644(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v572, a0, a1, a2, v287, v569, a3);
																															v578 = cne_r(v576, splat(4294967295u32 as u32));
																															v579 = and_r(v572, v578);
																															v580 = bsl_r(v579, v576, v550);
																															v581 = orr_r(v549, v579);
																															(v540, v541) = (v580, v581);
																															break 'b114;
																														} else {
																															(v540, v541) = (v550, v549);
																															break 'b114;
																														}
																													} else {
																														(v540, v541) = (v550, v549);
																														break 'b114;
																													}
																												} else {
																													(v540, v541) = (v522, v521);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v542 = any(&v529);
																												if v542 {
																													'b130: {
																														v584 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v529, a0, v454, 35u32);
																														v586 = ceq_r(v584, splat(4294967295u32 as u32));
																														v587 = and_r(v529, v586);
																														v588 = any(&v587);
																														if v588 {
																															sta_u32(a3, v587, v454);
																															v598 = bsl_r(v587, splat(17u32 as u32), v540);
																															v599 = orr_r(v541, v587);
																															(v602, v603) = (v599, v598);
																															break 'b130;
																														} else {
																															(v602, v603) = (v541, v540);
																															break 'b130;
																														}
																													}
																													v604 = bic_r(v529, v305);
																													v605 = bic_r(v604, v602);
																													v606 = any(&v605);
																													if v606 {
																														v608 = lda_u64(v218, v605);
																														v609 = sx64(v287);
																														v610 = ((-1i64 as i32) as i64);
																														v612 = lda_u64(add64(a0, splat64(208u64 as u64)), v605);
																														v614 = lda_u64(add64(a0, splat64(16u64 as u64)), v605);
																														v619 = lda_u32(add64(v614, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v584)), R([vdupq_n_u32(0); 2]))), v605);
																														ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v605, a1, 1u32, v608, v220, v609, splat64(v610 as u64), v612, cat_w(v619, R([vdupq_n_u32(0); 2])));
																														if v606 {
																															(v624, v625, v626, v627) = (v605, 0u32, v603, v602);
																															'l141: loop {
																																'b148: {
																																	if ((v625 == 0u32)) {
																																		v634 = 34u32;
																																		break 'b148;
																																	} else {
																																		v634 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v635 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v624, a0, v454, v634);
																																	v637 = ceq_r(v635, splat(4294967295u32 as u32));
																																	v638 = and_r(v624, v637);
																																	v639 = any(&v638);
																																	if v639 {
																																		sta_u32(a3, v638, v454);
																																		v642 = bsl_r(v638, splat(18u32 as u32), v626);
																																		v643 = orr_r(v627, v638);
																																		(v646, v647) = (v643, v642);
																																		break 'b153;
																																	} else {
																																		(v646, v647) = (v627, v626);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v648 = bic_r(v624, v646);
																																	v649 = any(&v648);
																																	if v649 {
																																		v651 = lda_u64(v218, v648);
																																		v652 = (v625 as i64);
																																		ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a1, 2u32, v651, v220, v609, splat64(v610 as u64), splat64(v652 as u64), cat_w(v635, R([vdupq_n_u32(0); 2])));
																																		v655 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a0, a1, v635, a3);
																																		v657 = cne_r(v655, splat(4294967295u32 as u32));
																																		v658 = and_r(v648, v657);
																																		v659 = bsl_r(v658, v655, v647);
																																		v660 = orr_r(v646, v658);
																																		(v663, v664) = (v660, v659);
																																		break 'b156;
																																	} else {
																																		(v663, v664) = (v646, v647);
																																		break 'b156;
																																	}
																																}
																																v665 = bic_r(v624, v663);
																																v666 = any(&v665);
																																if v666 {
																																	v668 = v625.wrapping_add(1u32);
																																	if v666 {
																																		if ((v668 < 2u32)) {
																																			(v624, v625, v626, v627) = (v665, v668, v664, v663);
																																			continue 'l141;
																																		} else {
																																			(v591, v592) = (v663, v664);
																																			break 'b125;
																																		}
																																	} else {
																																		(v591, v592) = (v663, v664);
																																		break 'b125;
																																	}
																																} else {
																																	(v591, v592) = (v663, v664);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v591, v592) = (v602, v603);
																															break 'b125;
																														}
																													} else {
																														(v591, v592) = (v602, v603);
																														break 'b125;
																													}
																												} else {
																													(v591, v592) = (v541, v540);
																													break 'b125;
																												}
																											}
																											v593 = bic_r(v524, v305);
																											v594 = bic_r(v593, v591);
																											v595 = any(&v594);
																											if v595 {
																												v676 = lda_u64(v218, v594);
																												v677 = sx64(v287);
																												v678 = ((-1i64 as i32) as i64);
																												ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a1, 2u32, v676, v220, v677, splat64(v678 as u64), splat64(v678 as u64), cat_w(v501, R([vdupq_n_u32(0); 2])));
																												v681 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a0, a1, v501, a3);
																												v683 = cne_r(v681, splat(4294967295u32 as u32));
																												v684 = and_r(v594, v683);
																												v685 = bsl_r(v684, v681, v592);
																												v686 = orr_r(v591, v684);
																												v687 = bic_r(v594, v686);
																												v689 = bsl_r(v687, add_r(v287, splat((1i64 as i32) as u32)), v287);
																												v690 = orr_r(v305, v687);
																												(v508, v509, v510, v511) = (v690, v686, v689, v685);
																												break 'b101;
																											} else {
																												(v508, v509, v510, v511) = (v305, v591, v287, v592);
																												break 'b101;
																											}
																										} else {
																											(v508, v509, v510, v511) = (v305, v521, v287, v522);
																											break 'b101;
																										}
																									} else {
																										(v508, v509, v510, v511) = (v305, v448, v287, v449);
																										break 'b101;
																									}
																								}
																								v512 = bic_r(v451, v508);
																								v513 = bic_r(v512, v509);
																								v514 = any(&v513);
																								if v514 {
																									v693 = lda_u64(v218, v513);
																									v694 = sx64(v510);
																									v695 = ((-1i64 as i32) as i64);
																									v697 = lda_u64(add64(a0, splat64(200u64 as u64)), v513);
																									v699 = lda_u64(add64(a0, splat64(16u64 as u64)), v513);
																									v704 = lda_u32(add64(v699, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 2]))), v513);
																									ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v513, a1, 1u32, v693, v220, v694, splat64(v695 as u64), v697, cat_w(v704, R([vdupq_n_u32(0); 2])));
																									if v514 {
																										(v709, v710, v711, v712) = (v513, 0u32, v511, v509);
																										'l111: loop {
																											'b120: {
																												if ((v710 == 0u32)) {
																													v719 = 34u32;
																													break 'b120;
																												} else {
																													v719 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v720 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v709, a0, v285, v719);
																												v722 = ceq_r(v720, splat(4294967295u32 as u32));
																												v723 = and_r(v709, v722);
																												v724 = any(&v723);
																												if v724 {
																													sta_u32(a3, v723, v285);
																													v727 = bsl_r(v723, splat(12u32 as u32), v711);
																													v728 = orr_r(v712, v723);
																													(v731, v732) = (v728, v727);
																													break 'b133;
																												} else {
																													(v731, v732) = (v712, v711);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v733 = bic_r(v709, v731);
																												v734 = any(&v733);
																												if v734 {
																													v736 = lda_u64(v218, v733);
																													v737 = (v710 as i64);
																													ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a1, 2u32, v736, v220, v694, splat64(v695 as u64), splat64(v737 as u64), cat_w(v720, R([vdupq_n_u32(0); 2])));
																													v740 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a0, a1, v720, a3);
																													v742 = cne_r(v740, splat(4294967295u32 as u32));
																													v743 = and_r(v733, v742);
																													v744 = bsl_r(v743, v740, v732);
																													v745 = orr_r(v731, v743);
																													(v748, v749) = (v745, v744);
																													break 'b140;
																												} else {
																													(v748, v749) = (v731, v732);
																													break 'b140;
																												}
																											}
																											v750 = bic_r(v709, v748);
																											v751 = any(&v750);
																											if v751 {
																												v753 = v710.wrapping_add(1u32);
																												if v751 {
																													if ((v753 < 2u32)) {
																														(v709, v710, v711, v712) = (v750, v753, v749, v748);
																														continue 'l111;
																													} else {
																														(v437, v438, v439, v440) = (v508, v749, v748, v510);
																														break 'b82;
																													}
																												} else {
																													(v437, v438, v439, v440) = (v508, v749, v748, v510);
																													break 'b82;
																												}
																											} else {
																												(v437, v438, v439, v440) = (v508, v749, v748, v510);
																												break 'b82;
																											}
																										}
																									} else {
																										(v437, v438, v439, v440) = (v508, v511, v509, v510);
																										break 'b82;
																									}
																								} else {
																									(v437, v438, v439, v440) = (v508, v511, v509, v510);
																									break 'b82;
																								}
																							} else {
																								(v437, v438, v439, v440) = (v305, v449, v448, v287);
																								break 'b82;
																							}
																						} else {
																							(v437, v438, v439, v440) = (v305, v371, v372, v287);
																							break 'b82;
																						}
																					}
																					v441 = any(&v426);
																					if v441 {
																						sta_u32(a3, v426, v285);
																						v762 = bsl_r(v426, splat(13u32 as u32), v438);
																						v763 = orr_r(v439, v426);
																						(v355, v356, v357, v358) = (v437, v763, v440, v762);
																						break 'b67;
																					} else {
																						(v355, v356, v357, v358) = (v437, v439, v440, v438);
																						break 'b67;
																					}
																				} else {
																					(v355, v356, v357, v358) = (v305, v372, v287, v371);
																					break 'b67;
																				}
																			} else {
																				(v355, v356, v357, v358) = (v305, v345, v287, v344);
																				break 'b67;
																			}
																		}
																		v359 = bic_r(v307, v355);
																		v360 = bic_r(v359, v356);
																		v362 = bsl_r(v360, add_r(v357, splat((1i64 as i32) as u32)), v357);
																		(v328, v329, v330) = (v356, v362, v358);
																		break 'b59;
																	} else {
																		(v328, v329, v330) = (v286, v287, v288);
																		break 'b59;
																	}
																}
																v331 = bic_r(v298, v328);
																v332 = any(&v331);
																if v332 {
																	v766 = lda_u64(v72, v331);
																	v767 = lda_u64(v72, v331);
																	v768 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v766, v74, v767, v285);
																	v769 = lda_u64(v72, v331);
																	v770 = lda_u64(v72, v331);
																	v771 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v769, v74, v770, v243);
																	v773 = clt_r(v768, v771);
																	v774 = bic_r(v331, v773);
																	v775 = bsl_r(v774, splat(4294967295u32 as u32), v768);
																	(v284, v285, v286, v287, v288) = (v331, v775, v328, v329, v330);
																	continue 'l49;
																} else {
																	(v291, v292) = (v328, v330);
																	break 'b54;
																}
															} else {
																(v291, v292) = (v286, v288);
																break 'b54;
															}
														} else {
															(v291, v292) = (v286, v288);
															break 'b54;
														}
													}
													v293 = bic_r(v276, v291);
													v294 = bsl_r(v293, splat(4294967295u32 as u32), v292);
													v89 = v294;
													break 'b8;
												}
											} else {
												v89 = v275;
												break 'b8;
											}
										} else {
											v89 = v247;
											break 'b8;
										}
									} else {
										v89 = v239;
										break 'b8;
									}
								} else {
									v89 = v212;
									break 'b8;
								}
							} else {
								v89 = v203;
								break 'b8;
							}
						} else {
							v89 = v186;
							break 'b8;
						}
					} else {
						v89 = v169;
						break 'b8;
					}
				}
			} else {
				v89 = v97;
				break 'b8;
			}
		} else {
			v89 = v66;
			break 'b8;
		}
	}
	return v89;
}

/// `wave_join_scan_inner`, called.
pub(super) unsafe fn if56c101dc64d888c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v162: u32;
	let mut v169: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v202: u32;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v278: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v333: u64;
	let mut v334: R<4>;
	let mut v335: u64;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<2>;
	let mut v309: u32;
	let mut v315: u64;
	let mut v320: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v322: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v144);
						if v149 {
							v156 = splat(if ((v145 < v137)) { u32::MAX } else { 0 });
							v157 = and_r(v144, v156);
							v158 = any(&v157);
							if v158 {
								'b25: {
									v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v169 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v162.wrapping_mul(v145).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = splat(if ((v169.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
									v173 = and_r(v157, v172);
									v174 = bic_r(v157, v173);
									v175 = bic_r(v174, v125);
									v176 = any(&v175);
									if v176 {
										v179 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v132, v135, v145, v141);
										if v179 {
											v190 = bsl_r(v175, add_r(v146, splat(((v169 & 268435455u32)) as u32)), v146);
											(v182, v183, v184) = (v190, v147, v148);
											break 'b25;
										} else {
											v194 = bsl_r(v175, add_r(v147, splat(((v169 & 268435455u32)) as u32)), v147);
											v196 = bsl_r(v175, add_r(v148, splat(1u32 as u32)), v148);
											(v182, v183, v184) = (v146, v194, v196);
											break 'b25;
										}
									} else {
										(v182, v183, v184) = (v146, v147, v148);
										break 'b25;
									}
								}
								v185 = bic_r(v157, v125);
								v186 = any(&v185);
								if v186 {
									v198 = v145.wrapping_add(1u32);
									(v144, v145, v146, v147, v148) = (v185, v198, v182, v183, v184);
									continue 'l13;
								} else {
									(v151, v152, v153) = (v183, v182, v184);
									break 'b18;
								}
							} else {
								(v151, v152, v153) = (v147, v146, v148);
								break 'b18;
							}
						} else {
							(v151, v152, v153) = (v147, v146, v148);
							break 'b18;
						}
					}
					if v127 {
						'b30: {
							v202 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b30;
							} else {
								v208 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b30;
							}
						}
						v214 = v77.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v140);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
						v225 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v127 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v152))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
								v235 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v127 {
										v242 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v242);
										ic31406024a9d0100(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v132, v135, v243, v137, v141, 2u32);
										v246 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v248);
										v251 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v251);
										(v255, v256, v257, v258) = (v126, 0u32, splat(v218 as u32), splat(v213 as u32));
										'l39: loop {
											'b44: {
												v259 = any(&v255);
												if v259 {
													v265 = splat(if ((v256 < v137)) { u32::MAX } else { 0 });
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b51: {
															v270 = v135.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v278 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v271.wrapping_mul(v256).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v281 = splat(if ((v278.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v125);
															v285 = any(&v284);
															if v285 {
																v288 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v132, v135, v256, v141);
																if v288 {
																	v296 = (((v270 as u64)) as *const u32).read_unaligned();
																	v302 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v302 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v257))[last(&v284)] as u32));
																	v307 = bsl_r(v284, add_r(v257, splat(((v278 & 268435455u32)) as u32)), v257);
																	(v291, v292) = (v307, v258);
																	break 'b51;
																} else {
																	v309 = (((v270 as u64)) as *const u32).read_unaligned();
																	v315 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v309.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v315 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v258))[last(&v284)] as u32));
																	v320 = bsl_r(v284, add_r(v258, splat(((v278 & 268435455u32)) as u32)), v258);
																	(v291, v292) = (v257, v320);
																	break 'b51;
																}
															} else {
																(v291, v292) = (v257, v258);
																break 'b51;
															}
														}
														v293 = bic_r(v266, v125);
														v294 = any(&v293);
														if v294 {
															v322 = v256.wrapping_add(1u32);
															(v255, v256, v257, v258) = (v293, v322, v291, v292);
															continue 'l39;
														} else {
															(v261, v262) = (v292, v291);
															break 'b44;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b44;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b44;
												}
											}
											if v127 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v126)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v262)[last(&v126)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v333 = v252.wrapping_add(336u64);
												v334 = cat_w(v153, R([vdupq_n_u32(0); 2]));
												v335 = (((v333 as u64)) as *const u64).read_unaligned();
												(((v333 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v335 as u64), v334))[last(&v126)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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

