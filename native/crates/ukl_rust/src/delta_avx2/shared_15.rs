//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f7753cde49709f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(v123, v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f914ac6052122a6(cx: Cx) {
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
	i3e8c13f18ff7c0e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_drawn`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fde8f3200ba4c33(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<1>) {
	let mut v4: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	i2b07ebcb94c5ea80(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<1, 2>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
		v34 = add_r(a1, splat(24u32 as u32));
		v37 = add64(a0, cat_w(add_r(v34, splat(v20 as u32)), R([vdupq_n_u32(0); 1])));
		v38 = lda_u8(v37, v4);
		v41 = add64(a0, cat_w(add_r(v34, v33), R([vdupq_n_u32(0); 1])));
		v42 = lda_u8(v41, v4);
		sta_u8(v37, v4, v42);
		sta_u8(v41, v4, v38);
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fe459fb6df265a6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v116: u32;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	v2 = k;
	v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v19, v20, v21, v22, v23, v24, v25) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v19);
			if v26 {
				v54 = add_r(a1, splat(8u32 as u32));
				v57 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v19, v54), 1);
				v58 = clt_r(splat(v20 as u32), v57);
				v61 = and_r(v58, clt_r(v21, splat(2u32 as u32)));
				v62 = and_r(v19, v61);
				v63 = any(&v62);
				if v63 {
					'b9: {
						v66 = i3bfbde7394f18a85(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v62, v17, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v62, v68);
						v70 = any(&v69);
						if v70 {
							v73 = i11db11797c0953c8(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v69, a0, a1, v20);
							v75 = bsl_r(v69, ceq_r(v73, R([vdupq_n_u32(0); 1])), v67);
							v78 = v75;
							break 'b9;
						} else {
							v78 = v67;
							break 'b9;
						}
					}
					'b14: {
						v79 = v78;
						v80 = and_r(v62, v79);
						v81 = bic_r(v62, v80);
						v82 = any(&v81);
						if v82 {
							'b15: {
								v85 = ceq_r(v21, splat(0u32 as u32));
								v86 = and_r(v81, v85);
								v87 = bic_r(v81, v85);
								v88 = any(&v86);
								if v88 {
									v97 = bsl_r(v86, v66, v22);
									v98 = ibb5b71f3e7a44033(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v86, a0, a1, v20);
									v99 = bsl_w(v86, v98, v23);
									(v102, v103) = (v97, v99);
									break 'b15;
								} else {
									(v102, v103) = (v22, v23);
									break 'b15;
								}
							}
							'b20: {
								v104 = any(&v87);
								if v104 {
									v106 = bsl_r(v87, v66, v24);
									v107 = ibb5b71f3e7a44033(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v87, a0, a1, v20);
									v108 = bsl_w(v87, v107, v25);
									(v111, v112) = (v106, v108);
									break 'b20;
								} else {
									(v111, v112) = (v24, v25);
									break 'b20;
								}
							}
							v114 = bsl_r(v81, add_r(v21, splat(1u32 as u32)), v21);
							(v91, v92, v93, v94, v95) = (v114, v102, v103, v111, v112);
							break 'b14;
						} else {
							(v91, v92, v93, v94, v95) = (v21, v22, v23, v24, v25);
							break 'b14;
						}
					}
					if v63 {
						v116 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22, v23, v24, v25) = (v62, v116, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v28, v29, v30, v31, v32) = (v91, v92, v94, v93, v95);
						break 'b6;
					}
				} else {
					(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
					break 'b6;
				}
			} else {
				(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
				break 'b6;
			}
		}
		v33 = fla((cx.fp as u64).wrapping_add(11264), 368);
		v34 = fla((cx.fp as u64).wrapping_add(23040), 368);
		i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
		v36 = fla((cx.fp as u64).wrapping_add(64512), 368);
		cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v39 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words1(iota(0)); stj_u32(v2, v28, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v42 = cat_w(v29, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v42, shl64(cat_w(v30, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words1(iota(0)); stj_u64(v2, v31, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words1(iota(0)); stj_u64(v2, v32, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v51 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3036819bf1228900(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ia96bd3f8313ca592(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i303fb8ec9210e223(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: u64;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v142: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v236: R<1>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v192: R<2>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((cx.fp as u64).wrapping_add(1280), 24);
		{ let i = words1(iota(0)); stj_u64(v4, a0, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v17 = fla((cx.fp as u64).wrapping_add(1288), 24);
		{ let i = words1(iota(0)); stj_u32(v4, a1, |j| (((cx.fp as u64).wrapping_add(1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v19 = fla((cx.fp as u64).wrapping_add(1292), 24);
		{ let i = words1(iota(0)); stj_u32(v4, a2, |j| (((cx.fp as u64).wrapping_add(1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(1296), 24);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v23 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				v32 = v31;
				v33 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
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
			v55 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
			v56 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v122, v15);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 2]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v157, v15);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v157, v15);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, v15);
												v211 = v210;
												v212 = i7ab7042d7415a800(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, v15);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 1]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						sta_u64(a4, v231, v128);
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `runs_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30440cc288236ee5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v186: R<1>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v224: bool;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<2>;
	let mut v320: R<1>;
	let mut v182: u32;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: R<1>;
	let mut v298: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = (l64(a0)[first(&v18) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i30fd948737d2d6e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<1, 2>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v63 = { let a = l64(v62); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let a = l64(v62); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = i9c6141241f4d4a78(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]));
					sta_u32(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, 0u32);
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(splat(v131 as u32), v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v131)) as u64)) as u64)), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v152 = v144;
											v153 = add64(a0, v152);
											v154 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v148, a0, a1, splat(v131 as u32));
											v164 = add64(v153, mul64(cat_w(and_r((lo::<1, 2>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v166 = { let a = l64(v164); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v148); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v167 = v152;
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v167, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v166);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v182 = v131.wrapping_add(1u32);
										(v130, v131) = (v136, v182);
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
				'b23: {
					v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v186 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v222, v223) = (v127, 0u32);
						'l22: loop {
							v224 = any(&v222);
							if v224 {
								v227 = clt_r(splat(v223 as u32), v186);
								v228 = and_r(v222, v227);
								v229 = any(&v228);
								if v229 {
									'b38: {
										v232 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v228, a0, a1, splat(v223 as u32));
										v233 = v232;
										v237 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v223) as u64)) as u64)), v228);
										v239 = ceq_r(v237, splat(1u32 as u32));
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										v243 = v239;
										v244 = bic_r(v228, v243);
										v245 = lo::<1, 2>(v242);
										v249 = bsl_r(v244, eor_r(((lo::<1, 2>(v240))), splat(2147483648u32 as u32)), v245);
										v252 = bsl_r(v244, splat(0u32 as u32), (lo::<1, 2>(shr64(v242, (32u64 as u32) % 64))));
										v253 = add64(a0, splat64(776u64 as u64));
										v256 = add64(v253, splat64(((16u32.wrapping_mul(v223) as u64)) as u64));
										v257 = { let a = l64(v256); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v259 = clt_r(v249, v257);
										v260 = and_r(v228, v259);
										v261 = any(&v260);
										if v261 {
											{ let a = l64(v256); let xs = words1(v249); let ys = [0; 8]; let b = bits(&v260); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v267 = add64(v256, splat64(4u64 as u64));
										v268 = { let a = l64(v267); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = cgt_r(v249, v268);
										v271 = and_r(v228, v270);
										v272 = any(&v271);
										if v272 {
											{ let a = l64(v267); let xs = words1(v249); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v277 = add64(v256, splat64(8u64 as u64));
										v278 = { let a = l64(v277); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = clt_r(v252, v278);
										v281 = and_r(v228, v280);
										v282 = any(&v281);
										if v282 {
											{ let a = l64(v277); let xs = words1(v252); let ys = [0; 8]; let b = bits(&v281); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v287 = add64(v256, splat64(12u64 as u64));
										v288 = { let a = l64(v287); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v290 = cgt_r(v252, v288);
										v291 = and_r(v228, v290);
										v292 = any(&v291);
										if v292 {
											{ let a = l64(v287); let xs = words1(v252); let ys = [0; 8]; let b = bits(&v291); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v229 {
										v298 = v223.wrapping_add(1u32);
										(v222, v223) = (v228, v298);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v190 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v192 = add64(a0, v190);
					v195 = add64(v192, mul64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v197 = { let a = l64(v195); let xs = words1(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v200 = v197;
					v201 = ceq_r(v200, splat((0i64 as i32) as u32));
					v204 = and_r(v201, cne_r(a2, splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v206 = bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v207 = cne_r(v200, splat((0i64 as i32) as u32));
					v211 = and_r(v207, ceq_r(add_r(v200, a2), splat((0i64 as i32) as u32)));
					v212 = bic_r(v18, v211);
					v216 = sub_r(v206, bsl_r(v212, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v218 = cne_r(v216, splat((0i64 as i32) as u32));
					v219 = and_r(v18, v218);
					v220 = any(&v219);
					if v220 {
						v301 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v301); let xs = words1(v216); let ys = [0; 8]; let b = bits(&v219); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v307 = mul64(v44, sx64(a2));
				v308 = add64(a0, splat64(636u64 as u64));
				v309 = lo::<1, 2>(v307);
				v310 = { let a = l64(v308); let xs = words1(v309); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v313 = clt_r(add_r(v310, v309), v310);
				v314 = bic_r(v18, v313);
				v315 = bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32));
				v316 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v316); let xs = words1(add_r((lo::<1, 2>(shr64(v307, (32u64 as u32) % 64))), v315)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			}
		}
	} else {
		ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v38, a1, a2);
		return ;
	}
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i306819726c359164(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v164: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v166: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v167: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v185: R<1>;
	let mut v192: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v194: R<1>;
	let mut v288: R<1>;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v271: bool;
	let mut v285: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<1>;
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
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i3bfbde7394f18a85(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v62, v28, a2, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a1, splat(v69 as u32));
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
											v103 = i4954ada0732b313f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v28, a2, a3, a4, v40);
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
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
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
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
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
					v140 = fla((cx.fp as u64).wrapping_add(11776), 368);
					v141 = fla((cx.fp as u64).wrapping_add(23552), 368);
					i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, a0, a5);
					v143 = fla((cx.fp as u64).wrapping_add(55296), 368);
					cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v32, 368);
					cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v32, 368);
					v146 = fla((cx.fp as u64).wrapping_add(12080), 368);
					{ let i = words1(iota(0)); stj_u32(v32, v48, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v148 = fla((cx.fp as u64).wrapping_add(12056), 368);
					v149 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v32, orr_r(v149, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v154 = fla((cx.fp as u64).wrapping_add(12040), 368);
					{ let i = words1(iota(0)); stj_u64(v32, v51, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v156 = fla((cx.fp as u64).wrapping_add(12048), 368);
					{ let i = words1(iota(0)); stj_u64(v32, v52, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v158 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, v140);
					(v161, v162, v163) = (v32, v158, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v164 = any(&v161);
							if v164 {
								v170 = cne_r(v162, splat(4294967295u32 as u32));
								v171 = and_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b32: {
										v176 = cge_r(v162, v163);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v31);
										v180 = any(&v179);
										if v180 {
											(v189, v190, v191) = (v179, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v192 = any(&v189);
													if v192 {
														v199 = add_r(a1, splat(8u32 as u32));
														v202 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v189, v199), 1);
														v205 = and_r(clt_r(splat(v190 as u32), v202), v191);
														v206 = and_r(v189, v205);
														v207 = any(&v206);
														if v207 {
															'b42: {
																v212 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v190)));
																v213 = add_r(a1, splat(v212 as u32));
																v216 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v206, v213), 1);
																v218 = ceq_r(v216, splat(3u32 as u32));
																v219 = and_r(v206, v218);
																v220 = bic_r(v206, v218);
																v221 = any(&v219);
																if v221 {
																	v224 = i4954ada0732b313f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v219, a0, v28, a2, a5, v162, v190);
																	v225 = add_r(v213, splat(4u32 as u32));
																	v228 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v219, v225), 1);
																	v231 = i18348a361579c69b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v219, a0, v28, a2, a5, v162, and_r(R(core::array::from_fn(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v233 = bsl_r(v219, eq64(v224, v231), v191);
																	v236 = v233;
																	break 'b42;
																} else {
																	v236 = v191;
																	break 'b42;
																}
															}
															'b47: {
																v237 = any(&v220);
																if v237 {
																	'b48: {
																		v239 = ceq_r(v216, splat(4u32 as u32));
																		v242 = orr_r(v239, ceq_r(v216, splat(5u32 as u32)));
																		v243 = and_r(v220, v242);
																		v244 = bic_r(v220, v242);
																		v245 = any(&v243);
																		if v245 {
																			v252 = i4954ada0732b313f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v243, a0, v28, a2, a5, v162, v190);
																			v253 = add_r(v213, splat(8u32 as u32));
																			v256 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v253), 1);
																			v257 = cat_w(v256, R([vdupq_n_u32(0); 1]));
																			v258 = add_r(v213, splat(12u32 as u32));
																			v261 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v258), 1);
																			v267 = bsl_r(v243, eq64(v252, orr_r(v257, shl64(cat_w(v261, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v236);
																			v270 = v267;
																			break 'b48;
																		} else {
																			v270 = v236;
																			break 'b48;
																		}
																	}
																	v271 = any(&v244);
																	if v271 {
																		v274 = ceq_r(v216, splat(1u32 as u32));
																		v275 = and_r(v244, v274);
																		v276 = any(&v275);
																		if v276 {
																			v279 = i4954ada0732b313f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v275, a0, v28, a2, a5, v162, v190);
																			v280 = i4954ada0732b313f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v275, a0, v28, a2, a3, a4, v190);
																			v282 = bsl_r(v275, eq64(v279, v280), v270);
																			v248 = v282;
																			break 'b47;
																		} else {
																			v248 = v270;
																			break 'b47;
																		}
																	} else {
																		v248 = v270;
																		break 'b47;
																	}
																} else {
																	v248 = v236;
																	break 'b47;
																}
															}
															v249 = bic_r(v206, v31);
															v250 = any(&v249);
															if v250 {
																v285 = v190.wrapping_add(1u32);
																(v189, v190, v191) = (v249, v285, v248);
																continue 'l31;
															} else {
																v194 = v248;
																break 'b39;
															}
														} else {
															v194 = v191;
															break 'b39;
														}
													} else {
														v194 = v191;
														break 'b39;
													}
												}
												v195 = v194;
												v196 = and_r(v179, v195);
												v197 = bsl_r(v196, v162, v163);
												v185 = v197;
												break 'b32;
											}
										} else {
											v185 = v163;
											break 'b32;
										}
									}
									v186 = bic_r(v171, v31);
									v187 = any(&v186);
									if v187 {
										v288 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v186, v140);
										(v161, v162, v163) = (v186, v288, v185);
										continue 'l17;
									} else {
										v166 = v185;
										break 'b27;
									}
								} else {
									v166 = v163;
									break 'b27;
								}
							} else {
								v166 = v163;
								break 'b27;
							}
						}
						v167 = bsl_r(v32, v166, splat(4294967295u32 as u32));
						v37 = v167;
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

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30919c8499647811(cx: Cx) {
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
	if4182fbb21dcac36(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30ae96252e2654d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30b91fa345a9550b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (cx.fp as u64).wrapping_add(25600);
			ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			v55 = (cx.fp as u64).wrapping_add(55808);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (cx.fp as u64).wrapping_add(32512);
			ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30c89782f5be18d6(cx: Cx) {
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
	idbcda488536cba50(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30fd2931173234aa(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i0ae0dff767c205c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30fd948737d2d6e0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v27: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v42: u32;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(splat(v23 as u32), v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, splat(v23 as u32));
							v38 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v42 = v23.wrapping_add(1u32);
								(v22, v23, v24) = (v32, v42, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = i802b13e23115af99(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30fdebf0a1ebfab1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v11 = i100b40674b17a810(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v15 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v18 = clt_r(v11, splat(v16 as u32));
	v19 = bic_r(v1, v18);
	v20 = bsl_r(v19, splat(v16 as u32), v11);
	v21 = i100b40674b17a810(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v22 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, a3);
	v24 = (v22.wrapping_shr(32u64 as u32) as u32);
	v26 = i936bf2d52c986620(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, v24, ((v22 as u32)), 2u32, 3u32, a3);
	v27 = add_r(v21, v26);
	v29 = clt_r(v27, v20);
	v30 = bic_r(v1, v29);
	v31 = bsl_r(v30, v27, v20);
	v32 = (((v15 as u64)) as *const u32).read_unaligned();
	v34 = clt_r(v31, splat(v32 as u32));
	v35 = bic_r(v1, v34);
	return bsl_r(v35, splat(v32 as u32), v31);
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i310dc5c64e2a58fc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i490a40098676cd99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3111462fb6eaa0d4(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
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

/// `state_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31a83fcc37a09827(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = false;
		if ((a3 == 0u32)) {
			v17 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v19, v20, v21, v22, v23) = (v2, splat(a1 as u32), splat(v11 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v24 = any(&v19);
					if v24 {
						v30 = cne_r(v20, splat(4294967295u32 as u32));
						v31 = and_r(v19, v30);
						v32 = any(&v31);
						if v32 {
							v35 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v36 = fla((cx.fp as u64).wrapping_add(9216), 80);
							i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v31, a0, v20);
							v38 = fla((cx.fp as u64).wrapping_add(20992), 80);
							cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v31, 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v31, 80);
							v42 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v43 = bsl_r(v31, v42, v21);
							v44 = ia6e26f4e89084ff2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v31, v35, splat64(a2 as u64), splat(a3 as u32));
							v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
							v47 = and_r(v31, v46);
							v48 = bsl_r(v47, splat(if false { u32::MAX } else { 0 }), v22);
							v49 = orr_r(v23, v47);
							v50 = bic_r(v31, v49);
							v51 = bsl_r(v50, v43, v20);
							(v19, v20, v21, v22, v23) = (v50, v51, v43, v48, v49);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v26 = bic_r(v2, v23);
				v27 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v22);
				v17 = v27;
				break 'b3;
			}
		}
	}
	return v17;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31ac96214b45afa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31d3ecbd01e896c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v135: R<1>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v169: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = (l64(v67)[first(&v61) & 7] as u64);
				v70 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v69);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v83 = 0u32;
					'l13: loop {
						'b18: {
							v89 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v90 = a4.wrapping_add(v89);
							v91 = a5.wrapping_add(v89);
							v96 = (((v90.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v97 = (v96 != 0u32);
							if v97 {
								'b19: {
									v107 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v108 = (v107 != 0u32);
									if v108 {
										v122 = splat(if v108 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v124 = bsl_r(v61, ceq_r(v122, R([vdupq_n_u32(0); 1])), splat(if v97 { u32::MAX } else { 0 }));
								v111 = v124;
								break 'b18;
							} else {
								v111 = splat(if v97 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v112 = v111;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v129 = v90.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v130 = (((v129 as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v130.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v135 = bic_r(v61, v112);
							if v114 {
								v140 = a1.wrapping_add((((v83.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = a2.wrapping_add(((v83.wrapping_mul(v51) as u64)));
								v144 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v113, 176);
								v147 = (((v140.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v148 = (l64(v144)[first(&v113) & 7] as u64);
								v149 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v147);
								v151 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v152 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v151);
								v154 = (((v140.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v155 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v154);
								v157 = (((v140.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v158 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v157);
								v160 = (((v143.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v161 = i56b29e63f2600dab(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v149, v152, v155, v158, v160);
								v164 = v161;
								break 'b25;
							} else {
								v164 = v44;
								break 'b25;
							}
						}
						v166 = (words1(bsl_r(v135, splat(0u32 as u32), splat(v164 as u32)))[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v90, a3, v166);
						if v62 {
							v169 = v83.wrapping_add(1u32);
							if v62 {
								if ((v169 < v47)) {
									v83 = v169;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_digests`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31da2e2643b11086(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v1: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v98: R<2>;
	let mut v100: R<1>;
	v1 = k;
	v19 = lda_u64(a1, v1);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v1);
	(v23, v24) = (0u32, splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v27 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v23) as u32), a4);
			v29 = clt_r(add_r(splat(v23 as u32), a4), splat(64u32 as u32));
			v32 = and_r(v29, clt_r(v27, v21));
			v33 = and_r(v1, v32);
			v34 = any(&v33);
			if v34 {
				v41 = lda_u64(a1, v33);
				v43 = lda_u32(add64(a1, splat64(36u64 as u64)), v33);
				v44 = mul_r(splat(4u32 as u32), v27);
				v48 = lda_u32(add64(v41, cat_w(add_r(v43, v44), R([vdupq_n_u32(0); 1]))), v33);
				v49 = i4151af9c4a286f5c(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v33, a0, v48);
				v50 = bsl_w(v33, v49, splat64(0u64 as u64));
				v51 = lda_u64(a1, v33);
				v53 = lda_u32(add64(a1, splat64(40u64 as u64)), v33);
				v57 = lda_u32(add64(v51, cat_w(add_r(v53, v44), R([vdupq_n_u32(0); 1]))), v33);
				v59 = ceq_r(v57, splat(1u32 as u32));
				v60 = bic_r(v33, v59);
				v63 = bsl_w(v33, bsl_w(v60, sub64(splat64(0u64 as u64), v50), v50), splat64(0u64 as u64));
				v66 = v63;
				break 'b4;
			} else {
				v66 = splat64(0u64 as u64);
				break 'b4;
			}
		}
		'b7: {
			v67 = fla((cx.fp as u64).wrapping_add(15360), 16);
			id46f11faa1302c44(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, v66, a4, a5, a6);
			v69 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(19456), &v1, 16);
			v72 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v74 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add(8u64)) as *const u8, iota(0), 16);
			if v34 {
				v76 = lda_u64(a2, v33);
				v78 = lda_u32(add64(a2, splat64(8u64 as u64)), v33);
				v82 = add64(v76, cat_w(add_r(v78, mul_r(splat(8u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
				sta_u64(v82, v33, add64(v24, v72));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v87 = add64(v24, v74);
			v88 = any(&v1);
			if v88 {
				v90 = v23.wrapping_add(a5);
				if v88 {
					if ((v90 < 64u32)) {
						(v23, v24) = (v90, v87);
						continue 'l1;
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
		v37 = ceq_r(a4, splat(0u32 as u32));
		v38 = and_r(v1, v37);
		v39 = any(&v38);
		if v39 {
			v98 = lda_u64(a2, v38);
			v100 = lda_u32(add64(a2, splat64(12u64 as u64)), v38);
			sta_u64(add64(v98, cat_w(add_r(v100, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 1]))), v38, v87);
			return ;
		} else {
			return ;
		}
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31e8d7fd28576223(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = i0781acebae9071d7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i7663a0fdc47e26e7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i9604a50aa2747c1b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `doc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32174714c262e163(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v16);
	v18 = (cx.fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(20224), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20224)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(20232), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20232)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(20240), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(20240)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(20248), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v27 as u64), |j| (((cx.fp as u64).wrapping_add(20248)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(20256), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(20256)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v42 = ld_u64(((cx.fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	i02499b24c0ed6850(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((cx.fp as u64).wrapping_add(26112), 176);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((cx.fp as u64).wrapping_add(7168), 176);
	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((cx.fp as u64).wrapping_add(12800), 176);
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3273add54b1f5b3e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ld_u32((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32a532b84b59e31e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	v1 = k;
	v9 = i4e11b528e272a16f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v11 = lo::<1, 2>(shr64(v9, (32u64 as u32) % 64));
	v13 = i794c21d9f20833b7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, (lo::<1, 2>(v9)), 0u32, 1u32, a3);
	v15 = clt_r(v13, splat(1u32 as u32));
	v16 = bic_r(v1, v15);
	v19 = cgt_r(bsl_r(v16, v13, splat(1u32 as u32)), splat(1u32 as u32));
	v20 = bic_r(v1, v19);
	return bsl_r(v20, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32c571bda306fdb9(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i9403162b5acd01c2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i7c8e1d5105a55b3e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

