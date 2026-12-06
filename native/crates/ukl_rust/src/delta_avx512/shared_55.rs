//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib72dab857cc60ed3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((cx.fp as u64).wrapping_add(8192), 368);
					v33 = lda_u32(v20, v25);
					v34 = fla((cx.fp as u64).wrapping_add(39680), 368);
					v35 = fla((cx.fp as u64).wrapping_add(51456), 368);
					v36 = (l64(a0)[first(&v25) & 15] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v25, v38);
					v40 = any(&v39);
					if v40 {
						ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v25, a0, v33);
						v44 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v25, 368);
						break 'b8;
					} else {
						ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v25, v36, v33);
						v48 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v25, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v25, 368);
				v52 = fla((cx.fp as u64).wrapping_add(39984), 368);
				{ let i = words1(iota(0)); stj_u32(v25, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(39960), 368);
				{ let i = words1(iota(0)); stj_u64(v25, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v56 = fla((cx.fp as u64).wrapping_add(39944), 368);
				{ let i = words1(iota(0)); stj_u64(v25, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v58 = fla((cx.fp as u64).wrapping_add(39952), 368);
				{ let i = words1(iota(0)); stj_u64(v25, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v60 = fla((cx.fp as u64).wrapping_add(63488), 368);
				cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v25, 368);
				v62 = fla((cx.fp as u64).wrapping_add(19968), 368);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v25, 368);
				cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v25, 368);
				v65 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v25, v32);
				(v67, v68, v69, v70) = (v25, v65, splat(4294967295u32 as u32), v24);
				'l9: loop {
					'b14: {
						v71 = any(&v67);
						if v71 {
							v79 = cne_r(v68, splat(4294967295u32 as u32));
							v80 = and_r(v67, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v84 = lda_u32(v20, v80);
									v85 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v80, a0, v84, v68, splat(2u32 as u32));
									v86 = eq64(v85, a3);
									v87 = v86;
									v88 = and_r(v80, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lda_u32(v20, v88);
										v93 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v88, a0, v92, v68, splat(3u32 as u32));
										v95 = bsl_r(v88, eq64(v93, a4), v86);
										v98 = v95;
										break 'b17;
									} else {
										v98 = v86;
										break 'b17;
									}
								}
								'b20: {
									v99 = v98;
									v100 = and_r(v80, v99);
									v101 = any(&v100);
									if v101 {
										v103 = lda_u32(v20, v100);
										v104 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v100, a0, v103, v68, splat(4u32 as u32));
										v106 = bsl_r(v100, eq64(v104, a5), v98);
										v109 = v106;
										break 'b20;
									} else {
										v109 = v98;
										break 'b20;
									}
								}
								'b23: {
									v110 = v109;
									v111 = and_r(v80, v110);
									v112 = any(&v111);
									if v112 {
										v114 = lda_u32(v20, v111);
										v115 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v111, a0, v114, v68, splat(5u32 as u32));
										v117 = bsl_r(v111, (lo::<1, 2>(v115)), v69);
										v118 = orr_r(v70, v111);
										(v121, v122) = (v118, v117);
										break 'b23;
									} else {
										(v121, v122) = (v70, v69);
										break 'b23;
									}
								}
								v123 = bic_r(v80, v121);
								v124 = any(&v123);
								if v124 {
									v126 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v32);
									(v67, v68, v69, v70) = (v123, v126, v122, v121);
									continue 'l9;
								} else {
									(v73, v74) = (v121, v122);
									break 'b14;
								}
							} else {
								(v73, v74) = (v70, v69);
								break 'b14;
							}
						} else {
							(v73, v74) = (v70, v69);
							break 'b14;
						}
					}
					v75 = bic_r(v25, v73);
					v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
					v30 = v76;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = ia59955c79dacef66(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib72f06c917d00d29(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	if210d2d9fd8e6b70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib76a70ba5d89fa97(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v69: R<2>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v128: R<1>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<1>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: u64;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: bool;
	let mut v167: u32;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v175: u32;
	let mut v171: u32;
	let mut v177: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7680);
	v55 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v6, v61);
	v63 = bic_r(v6, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v47 == 0u32)) {
				v69 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v54 as u64); 16], &v63, 176);
				v71 = (l64(v69)[first(&v63) & 15] as u64);
				v72 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v63, v71);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v49)) {
					(v85, v86, v87) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v63, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v63, ceq_r(v126, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v63, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v63, v116);
							if v118 {
								v144 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v148 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v54 as u64); 16], &v117, 176);
								v150 = fla((cx.fp as u64).wrapping_add(32512), 144);
								v151 = (l64(v148)[first(&v117) & 15] as u64);
								if39097b8ab2f928b(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v117, v151, v144, v147);
								v153 = (cx.fp as u64).wrapping_add(52224);
								cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 144), [(v153 as u64); 16], &v117, 144);
								v156 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(112u64)) as *const u8, iota(0), 144);
								v158 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32512).wrapping_add(136u64)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v159 = bsl_r(v117, v156, v86);
								v160 = bsl_r(v117, v158, v87);
								v162 = (((v144.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v163 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v117, v151, v162);
								v164 = (words1(v160)[first(&v117) & 15] != 0);
								if v164 {
									(v167, v168, v169) = (0u32, v159, v160);
									break 'b27;
								} else {
									v175 = (words1(v159)[first(&v117) & 15] as u32);
									(v167, v168, v169) = (v175, v159, v160);
									break 'b27;
								}
							} else {
								(v167, v168, v169) = (v46, v86, v87);
								break 'b27;
							}
						}
						v171 = (words1(bsl_r(v139, splat(0u32 as u32), splat(v167 as u32)))[first(&v63) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v63, v94, a3, v171);
						if v64 {
							v177 = v85.wrapping_add(1u32);
							if v64 {
								if ((v177 < v49)) {
									(v85, v86, v87) = (v177, v168, v169);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v63, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_size`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib77c09aa8a497c9a(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i0e7e2063d10fca49(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib82ce47e77774709(cx: Cx, k: R<1>, a0: u64, a1: i64) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i45dde5e2efd079c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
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
			v32 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib85177302cb534c7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v165: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v210: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v227: R<1>;
	let mut v219: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v228: R<1>;
	let mut v235: R<1>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v27 = (l64(a0)[first(&v5) & 15] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v5, v29);
		v31 = (l64(a1)[first(&v5) & 15] as u64);
		v33 = eq64(a1, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b8: {
				v38 = add64(a0, splat64(180u64 as u64));
				v39 = lda_u32(v38, v5);
				v40 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, v39, a6, splat(2u32 as u32));
				v41 = lda_u32(v38, v5);
				v42 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, v41, a6, splat(3u32 as u32));
				v43 = lda_u32(v38, v5);
				v44 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, v43, a6, splat(4u32 as u32));
				v45 = lda_u32(v38, v5);
				v46 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, v45, a6, splat(5u32 as u32));
				v48 = lda_u32(add64(a1, splat64(440u64 as u64)), v5);
				v51 = eq64(v44, cat_w(v48, R([vdupq_n_u32(0); 1])));
				v52 = and_r(v5, v51);
				v53 = any(&v52);
				if v53 {
					v59 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v52, a0, a4, a5, v40, v42);
					v60 = fla((cx.fp as u64).wrapping_add(10496), 4);
					v61 = fla((cx.fp as u64).wrapping_add(10752), 4);
					v62 = i7350654cd451ca0e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v52, a0, a1, a2, a3, a4, a5, a6, v59, v60, v61);
					v64 = ceq_r(v62, R([vdupq_n_u32(0); 1]));
					v65 = and_r(v52, v64);
					v66 = bic_r(v52, v65);
					v67 = any(&v66);
					if v67 {
						v75 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
						v76 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
						v77 = fla((cx.fp as u64).wrapping_add(11008), 4);
						v78 = i81e3de12b61ed2c1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v66, a1, v46, v59, v75, v76, v77);
						v80 = bsl_r(v66, cne_r(v78, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
						v81 = orr_r(v65, v66);
						(v70, v71) = (v81, v80);
						break 'b8;
					} else {
						(v70, v71) = (v65, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v70, v71) = (v16, splat(if v22 { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v72 = bic_r(v5, v70);
			v73 = any(&v72);
			if v73 {
				v84 = fla((cx.fp as u64).wrapping_add(10752), 4);
				{ let i = words1(iota(0)); stj_u32(v72, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v86 = fla((cx.fp as u64).wrapping_add(11008), 4);
				v87 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v72, a0, a4, a5, v40, v42);
				{ let i = words1(iota(0)); stj_u32(v72, v87, |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v91, v92, v93, v94, v95) = (v72, v71, v70, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l11: loop {
					'b16: {
						v96 = any(&v91);
						if v96 {
							v105 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
							v106 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(16 * r))));
							v108 = clt_r(v105, v106);
							v109 = and_r(v91, v108);
							v110 = any(&v109);
							if v110 {
								'b23: {
									v113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
									v115 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v109, a0, a4, a5, v40, v42, cat_w(v113, R([vdupq_n_u32(0); 1])));
									v117 = ceq_r(v115, splat(4294967295u32 as u32));
									v118 = and_r(v109, v117);
									v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v92);
									v120 = orr_r(v93, v118);
									v121 = bic_r(v109, v120);
									v122 = any(&v121);
									if v122 {
										v125 = cat_w(v115, R([vdupq_n_u32(0); 1]));
										v126 = fla((cx.fp as u64).wrapping_add(11520), 8);
										v127 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v121, a0, a4, v125, v126);
										v129 = ceq_r(v127, splat(0u32 as u32));
										v130 = and_r(v121, v129);
										v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v119);
										v132 = orr_r(v120, v130);
										v133 = bic_r(v121, v132);
										v134 = any(&v133);
										if v134 {
											'b32: {
												v144 = ceq_r(v127, splat(1u32 as u32));
												v145 = v144;
												v146 = and_r(v133, v145);
												v147 = any(&v146);
												if v147 {
													v150 = ld64n((cx.fp as u64).wrapping_add(11520) as u64);
													v151 = i167b020594134d1e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v146, a1, a2, a3, v150);
													v153 = bsl_r(v146, ceq_r(v151, splat(4294967295u32 as u32)), v144);
													v156 = v153;
													break 'b32;
												} else {
													v156 = v144;
													break 'b32;
												}
											}
											v157 = v156;
											v158 = and_r(v133, v157);
											v159 = bsl_r(v158, splat(if true { u32::MAX } else { 0 }), v94);
											v161 = ceq_r(v127, splat(6u32 as u32));
											v162 = and_r(v133, v161);
											v163 = bsl_r(v162, splat(if true { u32::MAX } else { 0 }), v95);
											(v137, v138, v139, v140) = (v132, v131, v159, v163);
											break 'b23;
										} else {
											(v137, v138, v139, v140) = (v132, v131, v94, v95);
											break 'b23;
										}
									} else {
										(v137, v138, v139, v140) = (v120, v119, v94, v95);
										break 'b23;
									}
								}
								v141 = bic_r(v109, v137);
								v142 = any(&v141);
								if v142 {
									v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
									{ let i = words1(iota(0)); stj_u32(v141, add_r(v165, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v91, v92, v93, v94, v95) = (v141, v138, v137, v139, v140);
									continue 'l11;
								} else {
									(v98, v99, v100, v101) = (v137, v139, v138, v140);
									break 'b16;
								}
							} else {
								(v98, v99, v100, v101) = (v93, v94, v92, v95);
								break 'b16;
							}
						} else {
							(v98, v99, v100, v101) = (v93, v94, v92, v95);
							break 'b16;
						}
					}
					v102 = bic_r(v72, v98);
					v103 = any(&v102);
					if v103 {
						v170 = v99;
						v171 = and_r(v102, v170);
						v172 = bsl_r(v171, splat(if false { u32::MAX } else { 0 }), v100);
						v173 = orr_r(v98, v171);
						v174 = bic_r(v102, v173);
						v175 = any(&v174);
						if v175 {
							v179 = lda_u32(add64(a1, splat64(436u64 as u64)), v174);
							v182 = eq64(v44, cat_w(v179, R([vdupq_n_u32(0); 1])));
							v183 = and_r(v174, v182);
							v185 = bsl_r(v183, ceq_r(v101, R([vdupq_n_u32(0); 1])), v172);
							v186 = orr_r(v173, v183);
							v187 = bic_r(v174, v186);
							v188 = any(&v187);
							if v188 {
								'b37: {
									v192 = lda_u32(add64(a1, splat64(432u64 as u64)), v187);
									v194 = eq64(v44, cat_w(v192, R([vdupq_n_u32(0); 1])));
									v195 = v194;
									v196 = bic_r(v187, v195);
									v197 = any(&v196);
									if v197 {
										'b40: {
											v200 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
											v201 = and_r(v101, v200);
											v203 = and_r(v201, ceq_r(a8, R([vdupq_n_u32(0); 1])));
											v204 = v203;
											v205 = bic_r(v196, v204);
											v206 = any(&v205);
											if v206 {
												'b43: {
													v212 = v200;
													v213 = and_r(v205, v212);
													v214 = any(&v213);
													if v214 {
														'b44: {
															v221 = eq64(v46, a9);
															v222 = v221;
															v223 = bic_r(v213, v222);
															v224 = any(&v223);
															if v224 {
																v230 = i2ac3e7c9c42b55a2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v223, a0, v46);
																v231 = bsl_r(v223, v230, v221);
																v234 = v231;
																break 'b44;
															} else {
																v234 = v221;
																break 'b44;
															}
														}
														v235 = bsl_r(v213, v234, v200);
														v227 = v235;
														break 'b43;
													} else {
														v227 = v200;
														break 'b43;
													}
												}
												v228 = bsl_r(v205, v227, v203);
												v217 = v228;
												break 'b40;
											} else {
												v217 = v203;
												break 'b40;
											}
										}
										v219 = bsl_r(v196, ceq_r(v217, R([vdupq_n_u32(0); 1])), v194);
										v209 = v219;
										break 'b37;
									} else {
										v209 = v194;
										break 'b37;
									}
								}
								v210 = bsl_r(v187, v209, v185);
								v57 = v210;
								break 'b5;
							} else {
								v57 = v185;
								break 'b5;
							}
						} else {
							v57 = v172;
							break 'b5;
						}
					} else {
						v57 = v100;
						break 'b5;
					}
				}
			} else {
				v57 = v71;
				break 'b5;
			}
		} else {
			v55 = i7972a87a2777fa07(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v27, v31, a2, a3, a4, a5, a6, a7, a8, a9);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib85fcbbe9938ff27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words1(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ac00471a49a4d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v160: u32;
	let mut v164: u32;
	let mut v166: R<1>;
	let mut v169: u32;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v198: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v193: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v215: u64;
	let mut v216: bool;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v249: u32;
	let mut v251: u64;
	let mut v252: u32;
	let mut v256: u32;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v299: bool;
	let mut v264: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v278: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v334: u32;
	let mut v291: u32;
	let mut v294: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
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
				v131 = (((v77.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v132 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = i1b13a94c2819e747(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = splat(if ((v137 < v133)) { u32::MAX } else { 0 });
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								'b22: {
									v156 = 2784u32.wrapping_add(16u32.wrapping_mul(v137));
									v160 = (((v132.wrapping_add(((v156.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = (((v132.wrapping_add(((v156.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v151, add_r(v138, splat(v160 as u32)), v138);
									v169 = (((v132.wrapping_add(((v156 as u64))) as u64)) as *const u32).read_unaligned();
									v172 = bsl_r(v151, add_r(v139, splat(v160.wrapping_mul(v169) as u32)), v139);
									v173 = (v160 > 0u32);
									if v173 {
										v178 = bsl_r(v151, cgt_r(splat(((v164 & 65535u32)) as u32), v140), splat(if v173 { u32::MAX } else { 0 }));
										v181 = v178;
										break 'b22;
									} else {
										v181 = splat(if v173 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								v182 = v181;
								v183 = and_r(v151, v182);
								v185 = bsl_r(v183, splat(((v164 & 65535u32)) as u32), v140);
								v189 = bsl_r(v151, add_r(v141, splat(v160.wrapping_mul(v164.wrapping_shr(16u32 as u32)) as u32)), v141);
								v190 = bic_r(v151, v125);
								v191 = any(&v190);
								if v191 {
									v193 = v137.wrapping_add(1u32);
									(v136, v137, v138, v139, v140, v141) = (v190, v193, v166, v172, v185, v189);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v189, v166, v172, v185);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v196, v197) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v198 = any(&v196);
							if v198 {
								v222 = clt_r(v197, mul_r(splat(2u32 as u32), add_r(v144, v145)));
								v223 = and_r(v196, v222);
								v224 = any(&v223);
								if v224 {
									v228 = bsl_r(v223, mul_r(v197, splat(2u32 as u32)), v197);
									v229 = bic_r(v223, v125);
									(v196, v197) = (v229, v228);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v202 = 2784u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v203 = (!7u32);
						v204 = (v202 & v203);
						v206 = add_r(splat(v204 as u32), mul_r(splat(8u32 as u32), v197));
						v207 = mul_r(splat(4u32 as u32), v145);
						v208 = add_r(v206, v207);
						v211 = and_r(add_r(add_r(v208, v207), splat(7u32 as u32)), splat(v203 as u32));
						v213 = add_r(v211, mul_r(splat(4u32 as u32), v146));
						v215 = (l64(cat_w(v213, R([vdupq_n_u32(0); 1])))[first(&v126) & 15] as u64);
						v216 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 11u32, v215);
						if ((!v216)) {
							return ;
						} else {
							if v127 {
								(v236, v237, v238, v239) = (v126, 0u32, splat(0u32 as u32), v211);
								'l34: loop {
									'b39: {
										v240 = any(&v236);
										if v240 {
											v243 = splat(if ((v237 < v133)) { u32::MAX } else { 0 });
											v244 = and_r(v236, v243);
											v245 = any(&v244);
											if v245 {
												v249 = 2784u32.wrapping_add(16u32.wrapping_mul(v237));
												v251 = v132.wrapping_add(((v249 as u64)));
												v252 = (((v251 as u64)) as *const u32).read_unaligned();
												v256 = (((v132.wrapping_add(((v249.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												(((v251 as u64)) as *mut u32).write_unaligned((words1(v238)[last(&v244)] as u32));
												(v260, v261, v262, v263) = (v244, 0u32, v238, v239);
												'l40: loop {
													'b50: {
														v264 = any(&v260);
														if v264 {
															v272 = splat(if ((v261 < v256)) { u32::MAX } else { 0 });
															v273 = and_r(v260, v272);
															v274 = any(&v273);
															if v274 {
																v278 = add_r(v206, mul_r(splat(4u32 as u32), v262));
																{ let i = words1(v278); stj_u32(v273, v263, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v283 = bsl_r(v273, add_r(v262, splat(1u32 as u32)), v262);
																v286 = bsl_r(v273, add_r(v263, splat(4u32.wrapping_mul(v252) as u32)), v263);
																v287 = bic_r(v273, v125);
																v288 = any(&v287);
																if v288 {
																	v291 = v261.wrapping_add(1u32);
																	(v260, v261, v262, v263) = (v287, v291, v283, v286);
																	continue 'l40;
																} else {
																	(v266, v267) = (v283, v286);
																	break 'b50;
																}
															} else {
																(v266, v267) = (v262, v263);
																break 'b50;
															}
														} else {
															(v266, v267) = (v262, v263);
															break 'b50;
														}
													}
													v268 = bic_r(v244, v125);
													v269 = any(&v268);
													if v269 {
														v294 = v237.wrapping_add(1u32);
														(v236, v237, v238, v239) = (v268, v294, v266, v267);
														continue 'l34;
													} else {
														(v297, v298) = (v126, 0u32);
														break 'b39;
													}
												}
											} else {
												(v297, v298) = (v126, 0u32);
												break 'b39;
											}
										} else {
											(v297, v298) = (v126, 0u32);
											break 'b39;
										}
									}
									'l39: loop {
										'b47: {
											v299 = any(&v297);
											if v299 {
												v320 = clt_r(splat(v298 as u32), mul_r(splat(2u32 as u32), v197));
												v321 = and_r(v297, v320);
												v322 = any(&v321);
												if v322 {
													(((v132.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v298)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v330 = bic_r(v321, v125);
													v331 = any(&v330);
													if v331 {
														v334 = v298.wrapping_add(1u32);
														(v297, v298) = (v330, v334);
														continue 'l39;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v197)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v204);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v206)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v208)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v213)[last(&v126)] as u32));
										return ;
									}
								}
							} else {
								return ;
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

/// `runs_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9429c75f52ead4e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a1, v16);
				v20 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a2, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib97ba95dbaf8eb94(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = ic95df2d0dbd20655(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i7e04307194b12901(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib980829f1ac157ba(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = ia53967610e5e6ac6(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = ia53967610e5e6ac6(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, splat(a3 as u32)), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `wave_retract_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98251ba64a3e838(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i6e2cbb20cdc90544(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98cd0dd727bba00(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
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

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib997e304f44af098(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v120);
				v123 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v125 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, ((v123 as u32)));
				ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v121, v125);
				v127 = (((v119 as u64)) as *const u32).read_unaligned();
				v128 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v127);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v58, v129);
				v132 = (((v130.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v128, v132);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_key_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9e25adeb2ae4e5d(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words1(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words1(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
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

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9eb7e5df3c8910b(cx: Cx, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `order_rank`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba20cbeead336cb2(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ie5675c6f8e86ae61(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba2b98d991e11837(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			ifce23d0a78fa5d15(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i4170ecba9aa0f519(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v115, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			if1b678fd4e814503(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibab843f6ab5c72d4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibac287bf207d4039(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `sk_label_grow`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibacecba51bd9fc2c(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v48: u64;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v73: bool;
	let mut v91: u32;
	let mut v75: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v100: bool;
	let mut v106: u32;
	let mut v114: u32;
	let mut v83: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v126: u32;
	let mut v130: i64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v141: u32;
	let mut v146: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v164: u64;
	let mut v151: bool;
	let mut v168: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						v47 = 0u32;
						'l9: loop {
							'b18: {
								v48 = a0.wrapping_add(18768u64);
								v51 = v48.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
								v55 = (((v51.wrapping_add((((v47 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
								v56 = (v55 as u64);
								v57 = a0.wrapping_add(51536u64);
								v58 = 4u32.wrapping_mul(v37);
								v60 = v58.wrapping_add(2u32.wrapping_mul(v47));
								v63 = v57.wrapping_add((((v60 as u64)).wrapping_mul(4u64)));
								(((v63 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
								v69 = v57.wrapping_add((((v60.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v69 as u64)) as *mut u32).write_unaligned(((v56.wrapping_shr(32u64 as u32) as u32)));
								v73 = any(&v4);
								if v73 {
									v75 = v47.wrapping_add(1u32);
									if v73 {
										if ((v75 < 2u32)) {
											v47 = v75;
											continue 'l9;
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								} else {
									break 'b18;
								}
							}
							if v73 {
								v83 = v37.wrapping_add(1u32);
								if v73 {
									if ((v83 < v23)) {
										v37 = v83;
										continue 'l7;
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
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v39 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v39 as u64)));
				if ((0u32 < v39)) {
					v91 = 0u32;
					'l14: loop {
						v92 = a0.wrapping_add(18768u64);
						v95 = v92.wrapping_add((((v91 as u64)).wrapping_mul(16u64)));
						(((v95.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v95.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v100 = any(&v4);
						if v100 {
							v106 = v91.wrapping_add(1u32);
							if v100 {
								if ((v106 < v39)) {
									v91 = v106;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v114 = 0u32;
				'l29: loop {
					'b38: {
						v115 = a0.wrapping_add(51536u64);
						v116 = 4u32.wrapping_mul(v114);
						v120 = (((v115.wrapping_add((((v116 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v121 = (v120 as u64);
						v126 = (((v115.wrapping_add((((v116.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v130 = (((v121 | (((v126 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v135 = (((v115.wrapping_add((((v116.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 as u64);
						v141 = (((v115.wrapping_add((((v116.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v146 = (((((v136 | (((v141 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v130 == (-1i64 as i64))) {
							break 'b38;
						} else {
							v154 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v130);
							v155 = a0.wrapping_add(18768u64);
							v158 = v155.wrapping_add((((v154 as u64)).wrapping_mul(16u64)));
							(((v158.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v130);
							v161 = v158.wrapping_add(8u64);
							(((v161 as u64)) as *mut i64).write_unaligned(((v146 as i64)));
							v164 = (((v24 as u64)) as *const u64).read_unaligned();
							(((v24 as u64)) as *mut u64).write_unaligned(v164.wrapping_add(1u64));
							break 'b38;
						}
					}
					v151 = any(&v4);
					if v151 {
						v168 = v114.wrapping_add(1u32);
						if v151 {
							if ((v168 < v23)) {
								v114 = v168;
								continue 'l29;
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
		}
	}
}

/// `scan_gather`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaf85e2fd50edd97(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = i59d6015a75006bd9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((cx.fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((cx.fp as u64).wrapping_add(3840), 8);
					i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v69, a6, a7, a8);
					v72 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(3840), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let i = words1(v85); stj_u32(v81, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = icf7e59d117a7c558(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, bsl_r(v97, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((cx.fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibafc6dd81de17eec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = if8c2282ec76679a8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `atoms_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3286920a987ed7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb39d3ac544f20db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb5883fa488f4ad4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ifd3e8c2a9215eed4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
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
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb6003859fa024e9(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb8375981666d472(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v44: bool;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = (l64(a0)[first(&v3) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = (a4 as u32);
				v27 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v31 = cne_r(and_r(ne64(v27, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v32 = and_r(v3, v31);
				v33 = bic_r(v3, v31);
				v34 = any(&v32);
				if v34 {
					'b10: {
						v40 = bsl_r(v32, splat(a1 as u32), splat(0u32 as u32));
						if v34 {
							(v46, v47, v48, v49, v50, v51) = (v32, v40, splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v55 = lda_u32(add64(a0, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
									v59 = lda_u64(add64(a0, cat_w(add_r(v47, splat(144u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
									v60 = bsl_w(v46, v59, v48);
									v62 = and_r(clt_r(a2, v55), splat(1));
									v69 = cne_r(and_r(and_r(v62, and_r(ne64(v60, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v70 = and_r(v46, v69);
									v71 = bic_r(v46, v69);
									v72 = any(&v70);
									if v72 {
										v82 = lda_u32(add64(a0, cat_w(add_r(v47, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v85 = cne_r(and_r(v82, splat(64u32 as u32)), splat(0u32 as u32));
										v86 = bic_r(v70, v85);
										v87 = bsl_r(v86, v47, splat(v23 as u32));
										v89 = add_r(v87, (lo::<1, 2>(v60)));
										v93 = lda_u64(add64(a0, cat_w(add_r(v47, splat(152u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v97 = lda_u32(add64(a0, cat_w(add_r(v47, splat(160u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v99 = and_r(ne64(v93, splat64(0u64 as u64)), splat(1));
										v103 = and_r(and_r(v99, and_r(clt_r(a2, v97), splat(1))), splat(0xff));
										v105 = add_r(v47, (lo::<1, 2>(v93)));
										v108 = cne_r(v103, splat((0i64 as i32) as u32));
										v109 = bic_r(v70, v108);
										v111 = bsl_r(v70, bsl_r(v109, v89, v105), v47);
										v114 = v111;
										break 'b17;
									} else {
										v114 = v47;
										break 'b17;
									}
								}
								v115 = bsl_r(v71, v114, v49);
								v116 = bsl_r(v71, v55, v50);
								v117 = orr_r(v51, v71);
								v118 = bic_r(v46, v117);
								v119 = any(&v118);
								if v119 {
									(v46, v47, v48, v49, v50, v51) = (v118, v114, v60, v115, v116, v117);
									continue 'l9;
								} else {
									(v74, v75) = (v116, v115);
									break 'b10;
								}
							}
						} else {
							(v74, v75) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v34 {
						v123 = sub_r(a2, v74);
						v125 = i33bf7f0ff1a0f57a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, add_r(v75, splat(40u32 as u32)), v123, a3);
						v126 = bsl_w(v32, v125, splat64(0u64 as u64));
						v43 = v126;
						break 'b8;
					} else {
						v43 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v43 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v44 = any(&v33);
			if v44 {
				v132 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v33);
				v133 = sub_r(a2, v132);
				v135 = i33bf7f0ff1a0f57a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, splat(a1.wrapping_add(40u32) as u32), v133, a3);
				v136 = bsl_w(v33, v135, v43);
				v38 = v136;
				break 'b5;
			} else {
				v38 = v43;
				break 'b5;
			}
		} else {
			v36 = i55bcc9735f8cc42e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, a1, a2, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb98d998683cfa20(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

