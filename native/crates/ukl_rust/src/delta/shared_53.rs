//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_index_one`, called.
pub(super) unsafe fn ibbc3f24dd6e882c5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (cx.fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (cx.fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (cx.fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let a = at(0u64.wrapping_add((v45 as u64)), v46, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_single`, called.
pub(super) unsafe fn ibbe5ae6480b6da82(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v36: R<2>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v134: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v18 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v19 = i24058bc5913856ed(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v3, v19, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v21);
			if v31 {
				v40 = cne_r(v22, splat(4294967295u32 as u32));
				v41 = and_r(v21, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = i043fa080cbaa63a5(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v18, v22);
						v46 = fla((cx.fp as u64).wrapping_add(24832), 80);
						i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v45);
						v48 = fla((cx.fp as u64).wrapping_add(36864), 80);
						cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(36864), &v41, 80);
						v50 = ic61af8486d496400(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, v46, v22, splat(2u32 as u32));
						v51 = bsl_w(v41, v50, v23);
						v52 = i043fa080cbaa63a5(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v18, v22);
						i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v52);
						cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(36864), &v41, 80);
						v55 = ic61af8486d496400(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, v46, v22, splat(3u32 as u32));
						v56 = bsl_w(v41, v55, v24);
						v57 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v25);
						v58 = i043fa080cbaa63a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, v18, v22);
						v59 = fla((cx.fp as u64).wrapping_add(17152), 80);
						i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, v58);
						v61 = fla((cx.fp as u64).wrapping_add(29184), 80);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v41, 80);
						v63 = ic61af8486d496400(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, v59, v22, splat(4u32 as u32));
						v64 = i6cb1b1828b1e6a1d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v41, a1, v63);
						v65 = v64;
						v66 = and_r(v41, v65);
						v67 = bic_r(v41, v66);
						v68 = bic_r(v67, v26);
						v69 = any(&v68);
						if v69 {
							v72 = i043fa080cbaa63a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v18, v22);
							i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v72);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v68, 80);
							v75 = ic61af8486d496400(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, v59, v22, splat(5u32 as u32));
							v76 = i453e83d148e2286f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a0, a2, a3, v51, v56);
							v77 = if7db5af535b9c39b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a1, v75, v76);
							v79 = ceq_r(v77, splat(4294967295u32 as u32));
							v80 = and_r(v68, v79);
							v81 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v27);
							v82 = orr_r(v26, v80);
							v83 = bic_r(v68, v66);
							v84 = bic_r(v83, v82);
							v85 = any(&v84);
							if v85 {
								v96 = i25a39caed962e36c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, a0, a2, a3, v51, v56, (0i64 as i64));
								v98 = ceq_r(v96, splat(4294967295u32 as u32));
								v99 = and_r(v84, v98);
								v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v81);
								v101 = orr_r(v82, v99);
								v102 = bic_r(v84, v66);
								v103 = bic_r(v102, v101);
								v104 = any(&v103);
								if v104 {
									v107 = cat_w(v96, R([vdupq_n_u32(0); 2]));
									v108 = fla((cx.fp as u64).wrapping_add(9728), 8);
									v109 = ifab396722c255bae(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v103, splat64(a0 as u64), a2, v107, v108);
									v111 = cne_r(v109, splat(1u32 as u32));
									v112 = and_r(v103, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v100);
									v114 = orr_r(v101, v112);
									v115 = bic_r(v103, v66);
									v116 = bic_r(v115, v114);
									v117 = v28;
									v118 = and_r(v116, v117);
									v119 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v122 = and_r(v28, ne64(v29, v119));
									v123 = and_r(v116, v122);
									v124 = bsl_r(v123, splat(if false { u32::MAX } else { 0 }), v113);
									v125 = orr_r(v114, v123);
									v126 = bic_r(v116, v66);
									v127 = bic_r(v126, v125);
									v128 = bsl_r(v127, splat(if true { u32::MAX } else { 0 }), v30);
									v129 = bsl_r(v127, splat(if true { u32::MAX } else { 0 }), v28);
									v130 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v131 = bsl_w(v127, v130, v29);
									(v88, v89, v90, v91, v92) = (v125, v124, v129, v131, v128);
									break 'b11;
								} else {
									(v88, v89, v90, v91, v92) = (v101, v100, v28, v29, v30);
									break 'b11;
								}
							} else {
								(v88, v89, v90, v91, v92) = (v82, v81, v28, v29, v30);
								break 'b11;
							}
						} else {
							(v88, v89, v90, v91, v92) = (v26, v27, v28, v29, v30);
							break 'b11;
						}
					}
					v93 = bic_r(v41, v88);
					v94 = any(&v93);
					if v94 {
						v134 = i0370ff7a6ee40b7b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v93, a0, a2, a3, v57, v51, v56);
						(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v93, v134, v51, v56, v57, v88, v89, v90, v91, v92);
						continue 'l1;
					} else {
						(v33, v34, v35) = (v88, v92, v89);
						break 'b6;
					}
				} else {
					(v33, v34, v35) = (v26, v30, v27);
					break 'b6;
				}
			} else {
				(v33, v34, v35) = (v26, v30, v27);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v33);
		return bsl_r(v36, v34, v35);
	}
}

/// `wave_map_count_items`'s chunk of every lane.
pub(super) unsafe fn ibc1a430c0870efc1(cx: Cx) {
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
	i91e70817279fb41a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_mask`, called.
pub(super) unsafe fn ibc425b5a4559a6af(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<4>;
	let mut v30: R<4>;
	let mut v37: R<4>;
	let mut v44: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v53: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `k0_pass_header_items`'s chunk of every lane.
pub(super) unsafe fn ibc589ea474bdf819(cx: Cx) {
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
	i029433046f9caed0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `fx_wants`, called.
pub(super) unsafe fn ibc5edaa28a73f358(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	'b3: {
		v1 = k;
		v11 = add64(a0, splat64(40u64 as u64));
		v12 = lda_u32(v11, v1);
		v14 = ceq_r(v12, splat(0u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u32(v11, v16);
			v21 = ceq_r(v19, splat(1u32 as u32));
			v22 = and_r(v16, v21);
			v23 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
			v24 = v23;
			v25 = bic_r(v22, v24);
			v26 = add64(a0, splat64(44u64 as u64));
			v27 = lda_u32(v26, v25);
			v29 = orr_r(v23, cne_r(v27, splat(1u32 as u32)));
			v32 = bsl_r(v22, orr_r(v29, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
			v33 = orr_r(v15, v22);
			v34 = bic_r(v16, v33);
			v35 = a2;
			v36 = and_r(v34, v35);
			v37 = lda_u32(v26, v36);
			v39 = and_r(a2, ceq_r(v37, splat(2u32 as u32)));
			v42 = bsl_r(v34, and_r(v39, R(core::array::from_fn::<_, 2, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v32);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v45;
}

/// `merge_digests_inner`, called.
pub(super) unsafe fn ibc7f6f6bd975c2b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i427345ca387fc013(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i046dee9f6b3219d2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			id8ee72d7a6fd9baa(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i6f9a2ceddc45b7c2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `delta_refer`, called.
pub(super) unsafe fn ibca5d2225b8f8e18(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v49: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = 8u32.wrapping_mul(v21);
							v44 = a0.wrapping_add(((72u32.wrapping_add(v41) as u64)));
							v45 = (((v25 as u64)) as *const u32).read_unaligned();
							(((v44 as u64)) as *mut u32).write_unaligned(v45);
							v49 = a0.wrapping_add(((76u32.wrapping_add(v41) as u64)));
							v54 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							(((v49 as u64)) as *mut u32).write_unaligned(v54);
							v56 = v21.wrapping_add(1u32);
							v34 = v56;
							break 'b9;
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v58 = v20.wrapping_add(1u32);
					if v35 {
						if ((v58 < a2)) {
							(v20, v21) = (v58, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `wv_held_in`, called.
pub(super) unsafe fn ibcc1c350ae53d32c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla((cx.fp as u64).wrapping_add(6656), 368);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla((cx.fp as u64).wrapping_add(18432), 368);
			ief00b5c3a3ecc99e(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, a0, a4, a1, v27, a3);
			v30 = fla((cx.fp as u64).wrapping_add(61440), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v15, 368);
			cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v15, 368);
			v33 = ib8f7c614be1dc913(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, v18);
			v34 = bsl_r(v15, v33, splat(4294967295u32 as u32));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v37;
}

/// `probe_bound`, called.
pub(super) unsafe fn ibd20a11612a2b3d5(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v37: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: bool;
	let mut v147: R<2>;
	let mut v149: R<4>;
	let mut v156: R<4>;
	let mut v157: i64;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v176: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v178: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v179: R<2>;
	let mut v263: u32;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v268: R<2>;
	let mut v210: u32;
	let mut v211: R<4>;
	let mut v213: i64;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v220: R<2>;
	let mut v228: R<2>;
	let mut v275: bool;
	let mut v283: u32;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v277: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v313: R<2>;
	let mut v326: bool;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v374: R<4>;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v387: u32;
	let mut v388: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v349: bool;
	let mut v389: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v391: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: u32;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: u32;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: u32;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v426: u32;
	let mut v427: bool;
	let mut v419: R<2>;
	let mut v486: u64;
	let mut v490: R<4>;
	let mut v492: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v499: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v509: R<4>;
	let mut v510: i64;
	let mut v511: R<4>;
	let mut v512: u64;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v534: R<2>;
	let mut v535: u32;
	let mut v536: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v520: R<4>;
	let mut v524: R<4>;
	let mut v537: bool;
	let mut v438: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: u64;
	let mut v452: R<2>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v547: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v539: R<2>;
	let mut v455: u32;
	let mut v467: u32;
	let mut v555: R<4>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v563: u32;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v571: bool;
	let mut v580: u32;
	let mut v581: bool;
	let mut v573: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v614: R<2>;
	let mut v592: R<4>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v599: u64;
	let mut v606: R<2>;
	let mut v627: u32;
	let mut v622: R<4>;
	let mut v609: u32;
	let mut v616: R<4>;
	let mut v617: u32;
	let mut v623: R<4>;
	let mut v625: R<2>;
	let mut v642: u32;
	let mut v618: i64;
	let mut v620: R<4>;
	let mut v633: u32;
	let mut v636: u32;
	v11 = k;
	v32 = 0u32;
	v37 = false;
	v42 = 0u64;
	v44 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v11, splat(v44 as u32), splat64(v42 as u64), splat64(v42 as u64), splat64(v42 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v37 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v58 = any(&v46);
		if v58 {
			v61 = cne_r(v47, splat(4294967295u32 as u32));
			v62 = and_r(v46, v61);
			v63 = any(&v62);
			if v63 {
				v66 = fla((cx.fp as u64).wrapping_add(768), 80);
				v67 = fla((cx.fp as u64).wrapping_add(3328), 80);
				i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v47);
				v69 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v62, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v62, 80);
				v73 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v75 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v77 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v79 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v81 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v83 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v85 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v87 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v89 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v90 = bsl_w(v62, v73, v48);
				v91 = bsl_w(v62, v75, v49);
				v92 = bsl_w(v62, v77, v50);
				v93 = bsl_r(v62, v79, v51);
				v94 = bsl_r(v62, v81, v52);
				v95 = bsl_r(v62, v83, v53);
				v96 = bsl_r(v62, v85, v54);
				v97 = bsl_r(v62, v87, v55);
				v98 = bsl_r(v62, v89, v56);
				v99 = sub_r(v95, v94);
				v100 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v62) & 7] as *const u8, (v100 as u64) as *mut u8, 80); }
				v103 = ceq_r(v99, splat(0u32 as u32));
				v104 = and_r(v62, v103);
				v105 = bic_r(v62, v104);
				v106 = any(&v105);
				if v106 {
					'b12: {
						v109 = v98;
						v110 = and_r(v105, v109);
						v111 = any(&v110);
						if v111 {
							'b13: {
								v114 = a0.wrapping_add(304u64);
								v115 = (((v114 as u64)) as *const u32).read_unaligned();
								if ((v115 != 0u32)) {
									v125 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v133 = lda_u64(add64(v90, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v125.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v110);
									v136 = v133;
									break 'b13;
								} else {
									v136 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v138 = eq64(v136, splat64(0u64 as u64));
							v139 = and_r(v110, v138);
							v141 = bsl_r(v139, add_r(v57, v99), v57);
							v142 = orr_r(v104, v139);
							v143 = bic_r(v110, v142);
							v144 = any(&v143);
							if v144 {
								v147 = lda_u32(add64(v90, splat64(632u64 as u64)), v143);
								v149 = v136;
								v156 = mul64(shr64(add64(add64(v149, mul64(splat64(4u64 as u64), add64(cat_w(v147, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v157 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v143, a0, 0u32);
								v170 = lda_u32(add64(v90, add64(v136, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v157 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v147)), R([vdupq_n_u32(0); 2])))), v143);
								(v173, v174, v175) = (v143, v170, v141);
								'l20: loop {
									'b28: {
										v176 = any(&v173);
										if v176 {
											v182 = cne_r(v174, splat(0u32 as u32));
											v183 = and_r(v173, v182);
											v184 = any(&v183);
											if v184 {
												'b37: {
													v188 = sub_r(add_r(v94, v174), splat(1u32 as u32));
													v189 = (((v114 as u64)) as *const u32).read_unaligned();
													v190 = ied50a85ad36536df(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v183, splat64(a0 as u64), v66, v188, splat(v189 as u32));
													v191 = ceq_r(v190, splat((0i64 as i32) as u32));
													v192 = v191;
													v193 = and_r(v183, v192);
													v194 = any(&v193);
													if v194 {
														'b40: {
															v197 = fla((cx.fp as u64).wrapping_add(9472), 80);
															cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(768), &v193, 80);
															v199 = a0.wrapping_add(352u64);
															v200 = (((v199 as u64)) as *const u32).read_unaligned();
															v201 = (v200 != 4294967295u32);
															if v201 {
																v210 = (((v199 as u64)) as *const u32).read_unaligned();
																v211 = ic61af8486d496400(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v193, v197, v188, splat(v210 as u32));
																v213 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v215 = bsl_r(v193, ge64s(v211, splat64(v213 as u64)), splat(if v201 { u32::MAX } else { 0 }));
																v218 = v215;
																break 'b40;
															} else {
																v218 = splat(if v201 { u32::MAX } else { 0 });
																break 'b40;
															}
														}
														v220 = bsl_r(v193, ceq_r(v218, R([vdupq_n_u32(0); 2])), v191);
														v204 = v220;
														break 'b37;
													} else {
														v204 = v191;
														break 'b37;
													}
												}
												v205 = v204;
												v206 = and_r(v183, v205);
												v208 = bsl_r(v206, add_r(v175, splat(1u32 as u32)), v175);
												if v184 {
													v228 = lda_u32(add64(v90, add64(v156, cat_w(mul_r(splat(4u32 as u32), sub_r(v174, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v183);
													(v173, v174, v175) = (v183, v228, v208);
													continue 'l20;
												} else {
													v178 = v208;
													break 'b28;
												}
											} else {
												v178 = v175;
												break 'b28;
											}
										} else {
											v178 = v175;
											break 'b28;
										}
									}
									v179 = orr_r(v142, v143);
									(v119, v120) = (v179, v178);
									break 'b12;
								}
							} else {
								(v119, v120) = (v142, v141);
								break 'b12;
							}
						} else {
							(v119, v120) = (v104, v57);
							break 'b12;
						}
					}
					v121 = bic_r(v105, v119);
					v122 = any(&v121);
					if v122 {
						'b21: {
							v231 = a0.wrapping_add(304u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = (v232 != 0u32);
							if v233 {
								v236 = icf12e84f572bb38b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v121, a0, v47);
								v238 = bsl_r(v121, ceq_r(v236, R([vdupq_n_u32(0); 2])), splat(if v233 { u32::MAX } else { 0 }));
								v241 = v238;
								break 'b21;
							} else {
								v241 = splat(if v233 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v242 = v241;
						v243 = and_r(v121, v242);
						v244 = orr_r(v119, v243);
						v245 = bic_r(v121, v244);
						v246 = any(&v245);
						if v246 {
							v248 = i84f34c09b27fc9cd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v245, splat64(a0 as u64), v66);
							v249 = v248;
							v250 = and_r(v245, v249);
							v251 = a0.wrapping_add(332u64);
							v252 = (((base_on(&v250, (v251 as u64)) as u64)) as *const u32).read_unaligned();
							v253 = a0.wrapping_add(328u64);
							v254 = (((base_on(&v250, (v253 as u64)) as u64)) as *const u32).read_unaligned();
							v257 = bsl_r(v250, add_r(v120, splat(v252.wrapping_sub(v254) as u32)), v120);
							v258 = orr_r(v244, v250);
							v259 = bic_r(v245, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (((v231 as u64)) as *const u32).read_unaligned();
								if ((v263 == 0u32)) {
									v268 = bsl_r(v259, add_r(v257, v99), v257);
									(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v268);
									continue 'l1;
								} else {
									if v260 {
										(v273, v274) = (v259, splat(0u32 as u32));
										'l43: loop {
											'b48: {
												v275 = any(&v273);
												if v275 {
													'b49: {
														v283 = (((v231 as u64)) as *const u32).read_unaligned();
														v284 = clt_r(v274, splat(v283 as u32));
														v286 = and_r(v284, clt_r(v274, v97));
														v287 = v286;
														v288 = and_r(v273, v287);
														v289 = any(&v288);
														if v289 {
															v294 = lda_u8(add64(v91, cat_w(v274, R([vdupq_n_u32(0); 2]))), v288);
															v295 = v294;
															v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v304 = bsl_r(v288, ceq_r(v295, and_r((lo::<2, 4>(shrv64(splat64(v297 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v274), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v286);
															v307 = v304;
															break 'b49;
														} else {
															v307 = v286;
															break 'b49;
														}
													}
													v308 = v307;
													v309 = and_r(v273, v308);
													v310 = any(&v309);
													if v310 {
														v313 = bsl_r(v309, add_r(v274, splat(1u32 as u32)), v274);
														(v273, v274) = (v309, v313);
														continue 'l43;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
											'b55: {
												v277 = (((v231 as u64)) as *const u32).read_unaligned();
												v279 = ceq_r(v274, splat(v277 as u32));
												v280 = and_r(v259, v279);
												v281 = any(&v280);
												if v281 {
													(v323, v324, v325) = (v280, v94, v95);
													'l54: loop {
														'b62: {
															v326 = any(&v323);
															if v326 {
																v329 = clt_r(v324, v325);
																v330 = and_r(v323, v329);
																v331 = any(&v330);
																if v331 {
																	v335 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v324, v325).0[r], vdupq_n_s32(-1))));
																	v336 = ied50a85ad36536df(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v330, splat64(a0 as u64), v66, v335, v274);
																	v338 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v336.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v339 = and_r(v330, v338);
																	v340 = bic_r(v330, v338);
																	v342 = bsl_r(v339, add_r(v335, splat(1u32 as u32)), v324);
																	v343 = bsl_r(v340, v335, v325);
																	(v323, v324, v325) = (v330, v342, v343);
																	continue 'l54;
																} else {
																	(v346, v347, v348) = (v280, v324, v95);
																	break 'b62;
																}
															} else {
																(v346, v347, v348) = (v280, v324, v95);
																break 'b62;
															}
														}
														'l62: loop {
															'b70: {
																v349 = any(&v346);
																if v349 {
																	v357 = clt_r(v347, v348);
																	v358 = and_r(v346, v357);
																	v359 = any(&v358);
																	if v359 {
																		v363 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v347, v348).0[r], vdupq_n_s32(-1))));
																		v364 = ied50a85ad36536df(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v358, splat64(a0 as u64), v66, v363, v274);
																		v366 = R(core::array::from_fn::<_, 2, _>(|r| vcleq_s32(vreinterpretq_s32_u32(v364.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v367 = and_r(v358, v366);
																		v368 = bic_r(v358, v366);
																		v370 = bsl_r(v367, add_r(v363, splat(1u32 as u32)), v347);
																		v371 = bsl_r(v368, v363, v348);
																		(v346, v347, v348) = (v358, v370, v371);
																		continue 'l62;
																	} else {
																		break 'b70;
																	}
																} else {
																	break 'b70;
																}
															}
															v353 = bsl_r(v280, add_r(v257, sub_r(v347, v324)), v257);
															v354 = orr_r(v258, v280);
															(v318, v319) = (v354, v353);
															break 'b55;
														}
													}
												} else {
													(v318, v319) = (v258, v257);
													break 'b55;
												}
											}
											v320 = bic_r(v259, v318);
											v321 = any(&v320);
											if v321 {
												v374 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
												v376 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v377 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v378 = v377;
												v379 = bic_r(v320, v378);
												v380 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v382 = lda_u32(add64(v380, splat64(36u64 as u64)), v379);
												v383 = bsl_r(v379, v382, splat(0u32 as u32));
												(v386, v387, v388) = (v320, 0u32, splat(4294967295u32 as u32));
												'l63: loop {
													'b73: {
														v389 = any(&v386);
														if v389 {
															v393 = clt_r(splat(v387 as u32), v383);
															v396 = and_r(v393, ceq_r(v388, splat(4294967295u32 as u32)));
															v397 = and_r(v386, v396);
															v398 = any(&v397);
															if v398 {
																v401 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v397, v66, v387);
																v403 = lda_u32(add64(v401, splat64(4u64 as u64)), v397);
																v404 = ceq_r(v403, splat(2u32 as u32));
																v405 = v404;
																v406 = and_r(v397, v405);
																v408 = lda_u32(add64(v401, splat64(0u64 as u64)), v406);
																v409 = (((base_on(&v406, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																v411 = and_r(v404, cge_r(v408, splat(v409 as u32)));
																(v414, v415, v416) = (v397, 0u32, v411);
																'l74: loop {
																	'b83: {
																		v417 = any(&v414);
																		if v417 {
																			'b87: {
																				v426 = (((v231 as u64)) as *const u32).read_unaligned();
																				v427 = (v415 < v426);
																				if v427 {
																					v430 = bsl_r(v414, v416, splat(if v427 { u32::MAX } else { 0 }));
																					v433 = v430;
																					break 'b87;
																				} else {
																					v433 = splat(if v427 { u32::MAX } else { 0 });
																					break 'b87;
																				}
																			}
																			v434 = v433;
																			v435 = and_r(v414, v434);
																			v436 = any(&v435);
																			if v436 {
																				v438 = add64(v401, splat64(8u64 as u64));
																				v442 = lda_u16(add64(v438, splat64(((2u32.wrapping_mul(v415) as u64)) as u64)), v435);
																				v443 = v442;
																				v445 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v452 = bsl_r(v435, ceq_r(v443, splat(((((v445.wrapping_shr(((4u32.wrapping_mul(v415) as u64)) as u32) as u32)) & 15u32)) as u32)), v416);
																				if v436 {
																					v455 = v415.wrapping_add(1u32);
																					(v414, v415, v416) = (v435, v455, v452);
																					continue 'l74;
																				} else {
																					v419 = v452;
																					break 'b83;
																				}
																			} else {
																				v419 = v416;
																				break 'b83;
																			}
																		} else {
																			v419 = v416;
																			break 'b83;
																		}
																	}
																	'b95: {
																		v421 = ceq_r(v419, R([vdupq_n_u32(0); 2]));
																		v422 = and_r(v397, v421);
																		v423 = bic_r(v397, v422);
																		v424 = any(&v423);
																		if v424 {
																			iafcdddaefb1dcb2f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v423, splat64(a0 as u64), v401);
																			v459 = (((v251 as u64)) as *const u32).read_unaligned();
																			v460 = (((v253 as u64)) as *const u32).read_unaligned();
																			v462 = bsl_r(v423, splat(v459.wrapping_sub(v460) as u32), v388);
																			v465 = v462;
																			break 'b95;
																		} else {
																			v465 = v388;
																			break 'b95;
																		}
																	}
																	if v398 {
																		v467 = v387.wrapping_add(1u32);
																		(v386, v387, v388) = (v397, v467, v465);
																		continue 'l63;
																	} else {
																		v391 = v465;
																		break 'b73;
																	}
																}
															} else {
																v391 = v388;
																break 'b73;
															}
														} else {
															v391 = v388;
															break 'b73;
														}
													}
													if v321 {
														'b86: {
															v470 = ceq_r(v391, splat(4294967295u32 as u32));
															v471 = v470;
															v472 = and_r(v320, v471);
															v473 = (((base_on(&v472, (v231 as u64)) as u64)) as *const u32).read_unaligned();
															v475 = and_r(v470, splat(if ((v473 == 1u32)) { u32::MAX } else { 0 }));
															v477 = and_r(v475, ne64(v92, splat64(0u64 as u64)));
															v480 = and_r(v477, cne_r(v93, splat(2u32 as u32)));
															v481 = and_r(v320, v480);
															v482 = any(&v481);
															if v482 {
																v486 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v490 = id0b7c3071b283b24(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v481, v92, splat(((((v486.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v492 = v490;
																v494 = ne64(v492, splat64(0u64 as u64));
																v495 = and_r(v481, v494);
																v496 = any(&v495);
																if v496 {
																	'b96: {
																		v509 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v510 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, a0, 0u32);
																		v511 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v512 = (l64(v492)[first(&v495) & 7] as u64);
																		v514 = eq64(v492, splat64(v512 as u64));
																		v515 = bic_r(v495, v514);
																		v516 = any(&v515);
																		if v516 {
																			iacd32092b9e14dd8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v492, splat64(v510 as u64));
																			v520 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		} else {
																			if8c223372f5cf546(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v512, splat64(v510 as u64));
																			v524 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v495, 8);
																	v528 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v529 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v530 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v532 = bsl_r(v495, sub_r(v529, v530), v391);
																	v499 = v532;
																	break 'b86;
																} else {
																	v499 = v391;
																	break 'b86;
																}
															} else {
																v499 = v391;
																break 'b86;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
														v501 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v502 = v501;
														v503 = bic_r(v320, v502);
														v504 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v506 = lda_u32(add64(v504, splat64(36u64 as u64)), v503);
														v507 = bsl_r(v503, v506, splat(0u32 as u32));
														(v534, v535, v536) = (v320, 0u32, v499);
														'l92: loop {
															'b105: {
																v537 = any(&v534);
																if v537 {
																	v547 = clt_r(splat(v535 as u32), v507);
																	v550 = and_r(v547, ceq_r(v536, splat(4294967295u32 as u32)));
																	v551 = and_r(v534, v550);
																	v552 = any(&v551);
																	if v552 {
																		v555 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v66, v535);
																		v557 = lda_u32(add64(v555, splat64(4u64 as u64)), v551);
																		v558 = ceq_r(v557, splat(0u32 as u32));
																		v559 = v558;
																		v560 = and_r(v551, v559);
																		v562 = lda_u32(add64(v555, splat64(0u64 as u64)), v560);
																		v563 = (((base_on(&v560, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																		v565 = and_r(v558, ceq_r(v562, splat(v563 as u32)));
																		(v568, v569, v570) = (v551, 0u32, v565);
																		'l106: loop {
																			'b111: {
																				v571 = any(&v568);
																				if v571 {
																					'b112: {
																						v580 = (((v231 as u64)) as *const u32).read_unaligned();
																						v581 = (v569 < v580);
																						if v581 {
																							v584 = bsl_r(v568, v570, splat(if v581 { u32::MAX } else { 0 }));
																							v587 = v584;
																							break 'b112;
																						} else {
																							v587 = splat(if v581 { u32::MAX } else { 0 });
																							break 'b112;
																						}
																					}
																					v588 = v587;
																					v589 = and_r(v568, v588);
																					v590 = any(&v589);
																					if v590 {
																						v592 = add64(v555, splat64(8u64 as u64));
																						v596 = lda_u16(add64(v592, splat64(((2u32.wrapping_mul(v569) as u64)) as u64)), v589);
																						v597 = v596;
																						v599 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v606 = bsl_r(v589, ceq_r(v597, splat(((((v599.wrapping_shr(((4u32.wrapping_mul(v569) as u64)) as u32) as u32)) & 15u32)) as u32)), v570);
																						if v590 {
																							v609 = v569.wrapping_add(1u32);
																							(v568, v569, v570) = (v589, v609, v606);
																							continue 'l106;
																						} else {
																							v573 = v606;
																							break 'b111;
																						}
																					} else {
																						v573 = v570;
																						break 'b111;
																					}
																				} else {
																					v573 = v570;
																					break 'b111;
																				}
																			}
																			'b119: {
																				v575 = ceq_r(v573, R([vdupq_n_u32(0); 2]));
																				v576 = and_r(v551, v575);
																				v577 = bic_r(v551, v576);
																				v578 = any(&v577);
																				if v578 {
																					'b124: {
																						if v578 {
																							v627 = (((v231 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v627)) {
																								(v616, v617) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l127: loop {
																									v618 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, a0, v617);
																									v620 = icc9f1b76c1ddae20(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v616, splat64(((v618 as u64)) as u64));
																									if v578 {
																										v633 = v617.wrapping_add(1u32);
																										if v578 {
																											v636 = (((v231 as u64)) as *const u32).read_unaligned();
																											if ((v633 < v636)) {
																												(v616, v617) = (v620, v633);
																												continue 'l127;
																											} else {
																												v622 = v620;
																												break 'b124;
																											}
																										} else {
																											v622 = v620;
																											break 'b124;
																										}
																									} else {
																										v622 = v620;
																										break 'b124;
																									}
																								}
																							} else {
																								v622 = splat64(2611923443488327891u64 as u64);
																								break 'b124;
																							}
																						} else {
																							v622 = splat64(2611923443488327891u64 as u64);
																							break 'b124;
																						}
																					}
																					v623 = i3bbb722781cadd30(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v535, v622);
																					v625 = bsl_r(v577, (lo::<2, 4>(v623)), v536);
																					v614 = v625;
																					break 'b119;
																				} else {
																					v614 = v536;
																					break 'b119;
																				}
																			}
																			if v552 {
																				v642 = v535.wrapping_add(1u32);
																				(v534, v535, v536) = (v551, v642, v614);
																				continue 'l92;
																			} else {
																				v539 = v614;
																				break 'b105;
																			}
																		}
																	} else {
																		v539 = v536;
																		break 'b105;
																	}
																} else {
																	v539 = v536;
																	break 'b105;
																}
															}
															v541 = ceq_r(v539, splat(4294967295u32 as u32));
															v542 = bic_r(v320, v541);
															v545 = bsl_r(v320, add_r(v319, bsl_r(v542, v539, v99)), v319);
															(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v545);
															continue 'l1;
														}
													} else {
														(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
														continue 'l1;
													}
												}
											} else {
												(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
												continue 'l1;
											}
										}
									} else {
										(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
										continue 'l1;
									}
								}
							} else {
								(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
								continue 'l1;
							}
						} else {
							(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
							continue 'l1;
						}
					} else {
						(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
						continue 'l1;
					}
				} else {
					(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v57);
					continue 'l1;
				}
			} else {
				return v57;
			}
		} else {
			return v57;
		}
	}
}

/// `wv_room_entry`, called.
pub(super) unsafe fn ibd640851a730ead7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u64, a5: u64) -> bool {
	let mut v3: R<2>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v50: bool;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	'b3: {
		v3 = k;
		v19 = a1.wrapping_add(324u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v27.wrapping_shr(28u32 as u32) != 9u32)) {
			v50 = false;
			break 'b3;
		} else {
			if ((((v27 & 268435455u32)) == 0u32)) {
				v50 = false;
				break 'b3;
			} else {
				v36 = (((v19 as u64)) as *const u32).read_unaligned();
				v43 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v44 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v3, a0, v43, a3);
				v47 = (((a0.wrapping_add(((v44 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 != 9u32)) {
					v50 = false;
					break 'b3;
				} else {
					v55 = a0.wrapping_add(((v44.wrapping_add(24u32) as u64)));
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					if ((v56 == 4294967295u32)) {
						v50 = false;
						break 'b3;
					} else {
						v60 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v60);
						v62 = (((a4 as u64)) as *const u32).read_unaligned();
						v63 = 4u32.wrapping_add(v62);
						v64 = (((v19 as u64)) as *const u32).read_unaligned();
						v71 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_mul(a2).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a5 as u64)) as *mut u32).write_unaligned(v71);
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

/// `i128_max`, called.
pub(super) unsafe fn ibda879da03b85e9f(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v10;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v8;
			break 'b11;
		} else {
			v27 = v6;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `clif_tape_start`, called.
pub(super) unsafe fn ibdfc9455bb80c6e1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v16 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v18 = ceq_r(v16, splat(17u32 as u32));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i21121646bb96a5a3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3);
			v27 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v19);
			v29 = clt_r(v22, v27);
			v30 = bic_r(v19, v29);
			v31 = bsl_r(v30, v27, v22);
			(v34, v35) = (v19, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat(v11 as u32));
			break 'b3;
		}
	}
	'b6: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			v39 = i03b3836d8419e169(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, a1, a2, a3);
			v44 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v36);
			v46 = clt_r(v39, v44);
			v47 = bic_r(v36, v46);
			v49 = bsl_r(v36, bsl_r(v47, v44, v39), v35);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v35;
			break 'b6;
		}
	}
	return v52;
}

/// `po_joins`, called.
pub(super) unsafe fn ibe2cc49f267a98c2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v16: i64;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v16 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = i530b1495796b4a72(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, splat64(v14 as u64), splat64(v16 as u64), a2);
		v19 = i043fa080cbaa63a5(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, a0, v12, v18);
		v20 = fla((cx.fp as u64).wrapping_add(26368), 80);
		i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, a0, v19);
		v22 = fla((cx.fp as u64).wrapping_add(38400), 80);
		cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v3, 80);
		v24 = ic61af8486d496400(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, v20, v18, splat(4u32 as u32));
		v26 = (((v17.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v28 = ne64(v24, splat64(((v26 as i64)) as u64));
		v29 = v28;
		v30 = and_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			v34 = (((v17.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v37 = bsl_r(v30, ne64(v24, splat64(((v34 as i64)) as u64)), v28);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v28;
			break 'b3;
		}
	}
	'b6: {
		v41 = v40;
		v42 = and_r(v3, v41);
		v43 = any(&v42);
		if v43 {
			v46 = (((v17.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v49 = bsl_r(v42, ne64(v24, splat64(((v46 as i64)) as u64)), v40);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v40;
			break 'b6;
		}
	}
	return v52;
}

/// `order_passes_items_inner`, called.
pub(super) unsafe fn ibe3d954f0a8ab272(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i9031fb59862b70d5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `ukl_stc_window`, called.
pub(super) unsafe fn ibe6753e3b123b8c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_count`'s chunk of every lane.
pub(super) unsafe fn ibe7c161d8e9067a0(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	iabbb784d371623fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `chains_finish_items`'s chunk of every lane.
pub(super) unsafe fn ibe8fc9d78a10a247(cx: Cx) {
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
	i42ed788b21041ffb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_runs_cap`, called.
pub(super) unsafe fn ibee556e29fe15b8d(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = ic8fc8abff3a457c0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `perm_span`, called.
pub(super) unsafe fn ibef632d724447238(cx: Cx, k: R<2>, a0: u64, a1: i64) {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v19: i64;
	let mut v23: i64;
	let mut v27: i64;
	let mut v32: u64;
	'b5: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = ie6d548e206906b83(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v10 as u64) as *mut u8, 0, 8);
		(((v10 as u64)) as *mut u32).write_unaligned(0u32);
		v13 = (cx.fp as u64).wrapping_add(1284);
		(((v13 as u64)) as *mut u32).write_unaligned(0u32);
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v9 < v16)) {
			v19 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, v9);
			if ((v19 == a1)) {
				v23 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v8, v9);
				(((v10 as u64)) as *mut u32).write_unaligned(((v23 as u32)));
				v27 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v8, v9.wrapping_add(1u32));
				(((v13 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v32 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v10 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
	return ;
}

/// `wv_end`, called.
pub(super) unsafe fn ibefaf724c8f13d65(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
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
	let mut v123: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			v41 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
			v48 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v49 = ia6b6c88f51b7cee3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v48, splat(a4 as u32));
			v51 = add64(a0, cat_w(v49, R([vdupq_n_u32(0); 2])));
			v52 = lda_u32(v51, v2);
			v53 = ceq_r(v52, splat(6u32 as u32));
			v57 = ceq_r(orr_r(v53, ceq_r(v52, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
			v58 = and_r(v2, v57);
			v59 = bic_r(v2, v58);
			v60 = any(&v59);
			if v60 {
				v66 = lda_u32(v51, v59);
				v68 = ceq_r(v66, splat(8u32 as u32));
				v69 = and_r(v59, v68);
				v70 = bsl_r(v69, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v71 = orr_r(v58, v69);
				v72 = bic_r(v59, v71);
				v73 = any(&v72);
				if v73 {
					'b10: {
						v76 = add64(a0, splat64(488u64 as u64));
						v77 = lda_u32(v76, v72);
						v78 = mul_r(splat(4u32 as u32), v48);
						v82 = lda_u32(add64(a0, cat_w(add_r(v77, v78), R([vdupq_n_u32(0); 2]))), v72);
						v86 = lda_u32(add64(a0, cat_w(add_r(v82, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
						v88 = ceq_r(v86, splat(0u32 as u32));
						v89 = and_r(v72, v88);
						v90 = bic_r(v72, v88);
						v91 = any(&v89);
						if v91 {
							v94 = lda_u32(v76, v89);
							v98 = lda_u32(add64(a0, cat_w(add_r(v94, v78), R([vdupq_n_u32(0); 2]))), v89);
							v102 = lda_u32(add64(a0, cat_w(add_r(v98, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v89);
							v105 = v102;
							break 'b10;
						} else {
							v105 = splat(v15 as u32);
							break 'b10;
						}
					}
					'b15: {
						v106 = any(&v90);
						if v106 {
							'b16: {
								v111 = lda_u32(add64(a0, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
								v112 = i742e79d5191b0b74(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v90, a1, v111);
								v113 = bsl_r(v90, v112, splat(4294967295u32 as u32));
								v114 = ceq_r(v113, splat(4294967295u32 as u32));
								v115 = v114;
								v116 = bic_r(v90, v115);
								v117 = any(&v116);
								if v117 {
									v133 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v116);
									v135 = bsl_r(v116, ceq_r(v133, splat(4294967295u32 as u32)), v114);
									v138 = v135;
									break 'b16;
								} else {
									v138 = v114;
									break 'b16;
								}
							}
							v139 = v138;
							v140 = and_r(v90, v139);
							v141 = bsl_r(v140, splat(4294967293u32 as u32), v70);
							v142 = orr_r(v71, v140);
							v143 = bic_r(v90, v142);
							v144 = any(&v143);
							if v144 {
								v152 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v143);
								v153 = bsl_r(v143, v152, v105);
								(v120, v121, v122, v123) = (v142, v153, v141, v113);
								break 'b15;
							} else {
								(v120, v121, v122, v123) = (v142, v105, v141, v113);
								break 'b15;
							}
						} else {
							(v120, v121, v122, v123) = (v71, v105, v70, splat(4294967295u32 as u32));
							break 'b15;
						}
					}
					v124 = bic_r(v72, v120);
					v125 = any(&v124);
					if v125 {
						v156 = ceq_r(v121, splat(4294967295u32 as u32));
						v157 = v156;
						v158 = bic_r(v124, v157);
						v162 = orr_r(v156, cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
						v163 = and_r(v124, v162);
						v164 = bsl_r(v163, splat(4294967295u32 as u32), v122);
						v165 = orr_r(v120, v163);
						v166 = bic_r(v124, v165);
						v167 = any(&v166);
						if v167 {
							'b25: {
								v170 = cne_r(v123, splat(4294967295u32 as u32));
								v171 = v170;
								v172 = and_r(v166, v171);
								v173 = any(&v172);
								if v173 {
									v179 = lda_u32(add64(a0, cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v172);
									v182 = bsl_r(v172, cne_r(and_r(v179, splat(16777216u32 as u32)), splat(0u32 as u32)), v170);
									v185 = v182;
									break 'b25;
								} else {
									v185 = v170;
									break 'b25;
								}
							}
							'b30: {
								v186 = v185;
								v187 = and_r(v166, v186);
								v188 = any(&v187);
								if v188 {
									'b31: {
										v196 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v123), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v187);
										v198 = ceq_r(v196, splat(4294967295u32 as u32));
										v199 = bic_r(v187, v198);
										v200 = any(&v199);
										if v200 {
											v214 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v196), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v199);
											v215 = bsl_r(v199, v214, splat(4294967295u32 as u32));
											v218 = v215;
											break 'b31;
										} else {
											v218 = splat(4294967295u32 as u32);
											break 'b31;
										}
									}
									v219 = ceq_r(v218, splat(4294967295u32 as u32));
									v220 = v219;
									v221 = bic_r(v187, v220);
									v225 = orr_r(v219, cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
									v226 = and_r(v187, v225);
									v227 = bsl_r(v226, splat(4294967292u32 as u32), v164);
									v228 = orr_r(v165, v226);
									(v203, v204) = (v228, v227);
									break 'b30;
								} else {
									(v203, v204) = (v165, v164);
									break 'b30;
								}
							}
							v205 = bic_r(v166, v203);
							v206 = any(&v205);
							if v206 {
								v231 = bsl_r(v205, and_r(v121, splat(7)), v204);
								v64 = v231;
								break 'b5;
							} else {
								v64 = v204;
								break 'b5;
							}
						} else {
							v64 = v164;
							break 'b5;
						}
					} else {
						v64 = v122;
						break 'b5;
					}
				} else {
					v64 = v70;
					break 'b5;
				}
			} else {
				v64 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v62 = i8a3e70a8493391e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v24, v28, v33, a3, a4, a5);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe fn ibf14e6b437a5e36d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `layer_of`, called.
pub(super) unsafe fn ibf258b9b68f78b71(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v16: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
	v38 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = i174a1a40e8b40bbf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (cx.fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (cx.fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `rr_string`, called.
pub(super) unsafe fn ibf3cda9ee10f874a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<4>;
	let mut v86: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	'b3: {
		v2 = k;
		v18 = fla((cx.fp as u64).wrapping_add(4096), 24);
		zrob((cx.fp as u64).wrapping_add(4096), &v2, 24);
		v20 = lda_u64(a0, v2);
		{ let i = words2(iota(0)); stj_u64(v2, v20, |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v22 = fla((cx.fp as u64).wrapping_add(4104), 24);
		v23 = add64(a0, splat64(8u64 as u64));
		v24 = lda_u64(v23, v2);
		v25 = add64(a0, splat64(40u64 as u64));
		v26 = lda_u64(v23, v2);
		v27 = ibdfc9455bb80c6e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v2, v24, v25, v26, a1);
		{ let i = words2(iota(0)); stj_u32(v2, v27, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v29 = fla((cx.fp as u64).wrapping_add(4108), 24);
		v30 = lda_u64(v23, v2);
		v31 = lda_u64(v23, v2);
		v32 = ie3febaf8db611f4f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v2, v30, v25, v31, a1);
		{ let i = words2(iota(0)); stj_u32(v2, v32, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(4112), 24);
		{ let i = words2(iota(0)); stj_u8(v2, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(5120), 24);
		cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 24);
		v38 = fla((cx.fp as u64).wrapping_add(1536), 24);
		cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
		v41 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
		v43 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v45 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v47 = lda_u64(add64(a0, splat64(24u64 as u64)), v2);
		v48 = lda_u64(v23, v2);
		v49 = lda_u64(v23, v2);
		v50 = i18fa3edf96e47e71(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, v48, v25, v49, a1);
		v55 = lda_u32(add64(v47, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v50)), R([vdupq_n_u32(0); 2]))), v2);
		v57 = cne_r(and_r(v55, splat(65535u32 as u32)), splat(46u32 as u32));
		v60 = orr_r(v57, clt_r(sub_r(v45, v43), splat(2u32 as u32)));
		v61 = v60;
		v62 = bic_r(v2, v61);
		v65 = lda_u8(add64(v41, cat_w(v43, R([vdupq_n_u32(0); 2]))), v62);
		v68 = orr_r(v60, cne_r(v65, splat((34i64 as i32) as u32)));
		v69 = v68;
		v70 = bic_r(v2, v69);
		v71 = sub_r(v45, splat(1u32 as u32));
		v74 = lda_u8(add64(v41, cat_w(v71, R([vdupq_n_u32(0); 2]))), v70);
		v78 = orr_r(v68, cne_r(v74, splat((34i64 as i32) as u32)));
		v79 = and_r(v2, v78);
		v80 = bic_r(v2, v79);
		v81 = any(&v80);
		if v81 {
			v83 = fla((cx.fp as u64).wrapping_add(2304), 24);
			zrob((cx.fp as u64).wrapping_add(2304), &v80, 24);
			{ let i = words2(iota(0)); stj_u64(v80, v41, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(2312), 24);
			{ let i = words2(iota(0)); stj_u32(v80, add_r(v43, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v89 = fla((cx.fp as u64).wrapping_add(2316), 24);
			{ let i = words2(iota(0)); stj_u32(v80, v71, |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v91 = fla((cx.fp as u64).wrapping_add(2320), 24);
			{ let i = words2(iota(0)); stj_u8(v80, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			cpy(l64(a2), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v80, 24);
			v94 = i738730f1cda3e73d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v80, v83);
			v95 = bsl_r(v80, v94, splat(if false { u32::MAX } else { 0 }));
			v98 = v95;
			break 'b3;
		} else {
			v98 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v98;
}

