//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aa43955fc0a59ea(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v110: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v17 = (l64(a0)[first(&v4) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v23 = clt_r(a1, a2);
			v24 = v23;
			v25 = and_r(v4, v24);
			v28 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v25);
			v32 = and_r(v23, ceq_r(v28, splat((43i64 as i32) as u32)));
			v33 = and_r(v4, v32);
			v35 = bsl_r(v33, add_r(a1, splat(1u32 as u32)), a1);
			v37 = ceq_r(v35, a2);
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v48, v49, v50, v51, v52, v53, v54) = (v39, v35, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v38, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v48);
						if v55 {
							v65 = clt_r(v49, a2);
							v66 = and_r(v48, v65);
							v67 = any(&v66);
							if v67 {
								v72 = lda_u8(add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1]))), v66);
								v73 = v72;
								v74 = sub_r(v73, splat(48u32 as u32));
								v76 = clt_r(v74, splat(10u32 as u32));
								v77 = and_r(v66, v76);
								v78 = bic_r(v66, v76);
								v79 = bsl_r(v77, v74, v50);
								v81 = sub_r(orr_r(v73, splat(32u32 as u32)), splat(97u32 as u32));
								v83 = clt_r(v81, splat(6u32 as u32));
								v84 = and_r(v78, v83);
								v85 = bic_r(v78, v83);
								v88 = bsl_r(v85, splat(16u32 as u32), bsl_r(v84, add_r(v81, splat(10u32 as u32)), v51));
								v89 = bsl_r(v78, v88, v79);
								v91 = ceq_r(v89, splat(16u32 as u32));
								v92 = and_r(v66, v91);
								v93 = bsl_r(v92, splat(4294967295u32 as u32), v52);
								v94 = orr_r(v53, v92);
								v95 = bic_r(v66, v94);
								v96 = mul64(v54, splat64(16u64 as u64));
								v99 = bsl_w(v95, add64(v96, cat_w(v89, R([vdupq_n_u32(0); 1]))), v54);
								v101 = lt64(splat64(4294967295u64 as u64), v99);
								v102 = and_r(v95, v101);
								v103 = bsl_r(v102, splat(4294967295u32 as u32), v93);
								v104 = orr_r(v94, v102);
								v105 = bic_r(v66, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v49, splat(1u32 as u32)), v49);
									(v48, v49, v50, v51, v52, v53, v54) = (v105, v110, v89, v88, v103, v104, v99);
									continue 'l6;
								} else {
									(v57, v58, v59) = (v104, v99, v103);
									break 'b11;
								}
							} else {
								(v57, v58, v59) = (v53, v54, v52);
								break 'b11;
							}
						} else {
							(v57, v58, v59) = (v53, v54, v52);
							break 'b11;
						}
					}
					v60 = bic_r(v39, v57);
					v62 = bsl_r(v60, (lo::<1, 2>(v58)), v59);
					v44 = v62;
					break 'b5;
				}
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = iae27b1d38b4cdad5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aa91da49d0b33d5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v25 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v26 = i60e018333ea8ee9e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v35 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `consolidate_pscan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5adba716f500f06f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u64;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = (cx.fp as u64).wrapping_add(20992);
			v122 = (cx.fp as u64).wrapping_add(27648);
			if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v66, v69, true);
			v124 = (cx.fp as u64).wrapping_add(65536);
			core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			core::ptr::copy((v122 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			v128 = (((v122.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v129 = (cx.fp as u64).wrapping_add(34304);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v131);
			v133 = (cx.fp as u64).wrapping_add(36352);
			idef47040e179673a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v132, v128);
			v135 = (cx.fp as u64).wrapping_add(49152);
			core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
			core::ptr::copy((v133 as u64) as *const u8, (v129 as u64) as *mut u8, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v138);
			v140 = (cx.fp as u64).wrapping_add(38656);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v142);
			v144 = (cx.fp as u64).wrapping_add(46080);
			core::ptr::copy((v129 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
			v146 = (((v144 as u64)) as *const u64).read_unaligned();
			v148 = (((v146.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = (cx.fp as u64).wrapping_add(41984);
			i474718e2fca84754(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v143, v121, v148);
			v151 = (cx.fp as u64).wrapping_add(71680);
			core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 104);
			core::ptr::copy((v149 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
			iec8f76416d88fe20(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v129, v139, a30, a31, a27, v77);
			ied186a116fce2534(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v129, v140, a30, a31, a28);
			return ;
		}
	}
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b040316a2b7320c(cx: Cx) {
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
	i585d55e02ffcddd1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b17e516df83d02f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u64, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(6912), 352);
	v8 = (cx.fp as u64).wrapping_add(18176);
	i1c7ba2a076b852ad(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64).wrapping_add(58368);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 352);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 352), [(v8 as u64); 16], &v0, 352);
	v13 = fla((cx.fp as u64).wrapping_add(7212), 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(7088), 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7208), 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(7192), 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(7200), 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v0, 352);
	return ;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b43cad45b912764(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b56f71a12adf584(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-7))));
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v80 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v2, v48, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v63, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v72, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v79, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b89e558d40f8415(cx: Cx) {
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
	i63c972398f7a5441(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b8a41198e3f76d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v144: R<1>;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v145: R<1>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v153: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v93 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v84) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v36, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v36, v133);
		v135 = bic_r(v36, v134);
		v136 = any(&v135);
		if v136 {
			v148 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v149 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v148);
			ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v149, v105.wrapping_add(16u64), 16u32);
			v153 = (((v105.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v153.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v159 = v102.wrapping_add(8u64);
				v160 = (((v159 as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v160);
				(((v161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v164 = (((v159 as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v164);
				(((v165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v168 = (((v159 as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v168);
				(((v169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v172 = (((v159 as u64)) as *const u32).read_unaligned();
				v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v172);
				(((v173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v176 = (((v159 as u64)) as *const u32).read_unaligned();
				v177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v176);
				(((v177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v180 = (((v159 as u64)) as *const u32).read_unaligned();
				v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v180);
				(((v181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v184 = (((v159 as u64)) as *const u32).read_unaligned();
				v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v184);
				(((v185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v188 = (((v159 as u64)) as *const u32).read_unaligned();
				v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v188);
				(((v189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v192 = (((v159 as u64)) as *const u32).read_unaligned();
				v193 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v192);
				(((v193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v196 = (((v159 as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v196);
				(((v197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v200 = (((v159 as u64)) as *const u32).read_unaligned();
				v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v200);
				(((v201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v204 = (((v159 as u64)) as *const u32).read_unaligned();
				v205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v204);
				(((v205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v208 = (((v159 as u64)) as *const u32).read_unaligned();
				v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v208);
				(((v209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v212 = (((v159 as u64)) as *const u32).read_unaligned();
				v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v212);
				(((v213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v216 = (((v159 as u64)) as *const u32).read_unaligned();
				v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v216);
				(((v217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v220 = (((v159 as u64)) as *const u32).read_unaligned();
				v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v220);
				(((v221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v224 = (((v159 as u64)) as *const u32).read_unaligned();
				v225 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v224);
				(((v225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v228 = (((v159 as u64)) as *const u32).read_unaligned();
				v229 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v228);
				(((v229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v232 = (((v159 as u64)) as *const u32).read_unaligned();
				v233 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v232);
				(((v233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v236 = (((v159 as u64)) as *const u32).read_unaligned();
				v237 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v236);
				(((v237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v240 = (((v159 as u64)) as *const u32).read_unaligned();
				v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v240);
				(((v241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v244 = (((v159 as u64)) as *const u32).read_unaligned();
				v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v244);
				(((v245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v248 = (((v159 as u64)) as *const u32).read_unaligned();
				v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v248);
				(((v249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v252 = (((v159 as u64)) as *const u32).read_unaligned();
				v253 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v252);
				(((v253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v256 = (((v159 as u64)) as *const u32).read_unaligned();
				v257 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v256);
				(((v257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v260 = (((v159 as u64)) as *const u32).read_unaligned();
				v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v260);
				(((v261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v264 = (((v159 as u64)) as *const u32).read_unaligned();
				v265 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v264);
				(((v265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v268 = (((v159 as u64)) as *const u32).read_unaligned();
				v269 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v268);
				(((v269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v272 = (((v159 as u64)) as *const u32).read_unaligned();
				v273 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v272);
				(((v273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v276 = (((v159 as u64)) as *const u32).read_unaligned();
				v277 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v276);
				(((v277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v280 = (((v159 as u64)) as *const u32).read_unaligned();
				v281 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v280);
				(((v281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v284 = (((v159 as u64)) as *const u32).read_unaligned();
				v285 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v284);
				(((v285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v288 = (((v159 as u64)) as *const u32).read_unaligned();
				v289 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v288);
				v290 = (((v159 as u64)) as *const u32).read_unaligned();
				v291 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v93, v290);
				v293 = (((v291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v289, v293);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb4aaedd353ccc5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v68: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v289: bool;
	let mut v460: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v317: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v377: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: i64;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v410: R<1>;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v430: R<2>;
	let mut v431: i64;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v447: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v49 = cne_r(and_r(v46, splat(65535u32 as u32)), splat(21u32 as u32));
		v50 = and_r(v1, v49);
		v51 = any(&v50);
		if v51 {
			sta_u32(a3, v50, a2);
			(v56, v57) = (v50, 4u32);
			break 'b3;
		} else {
			(v56, v57) = (v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v58 = bic_r(v1, v56);
		v59 = any(&v58);
		if v59 {
			v61 = add64(a0, splat64(8u64 as u64));
			v62 = lda_u64(v61, v58);
			v63 = add64(a0, splat64(32u64 as u64));
			v64 = lda_u64(v61, v58);
			v65 = i5a555d803ea9135a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v58, v62, v63, v64, a2);
			(v70, v71, v72, v73, v74, v75) = (v58, v65, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v70);
					if v76 {
						v86 = cne_r(v71, splat(4294967295u32 as u32));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v71);
							v95 = bsl_r(v87, R(core::array::from_fn(|r| vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v72);
							v97 = ceq_r(v95, splat(26u32 as u32));
							v98 = and_r(v87, v97);
							v100 = ceq_r(v73, splat(0u32 as u32));
							v101 = and_r(v98, v100);
							v102 = bic_r(v98, v100);
							v104 = bsl_r(v102, v75, bsl_r(v101, v71, v74));
							v105 = bsl_r(v98, v104, v75);
							v107 = bsl_r(v98, add_r(v73, splat(1u32 as u32)), v73);
							v108 = bic_r(v87, v56);
							v109 = any(&v108);
							if v109 {
								v112 = i5ec98f6601356c11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v108, a0, a2, v71);
								(v70, v71, v72, v73, v74, v75) = (v108, v112, v95, v107, v104, v105);
								continue 'l6;
							} else {
								(v78, v79) = (v107, v105);
								break 'b12;
							}
						} else {
							(v78, v79) = (v73, v75);
							break 'b12;
						}
					} else {
						(v78, v79) = (v73, v75);
						break 'b12;
					}
				}
				'b17: {
					v81 = cne_r(v78, splat(1u32 as u32));
					v82 = and_r(v58, v81);
					v83 = any(&v82);
					if v83 {
						sta_u32(a3, v82, a2);
						v116 = bsl_r(v82, splat(5u32 as u32), splat(v57 as u32));
						v117 = orr_r(v56, v82);
						(v120, v121) = (v117, v116);
						break 'b17;
					} else {
						(v120, v121) = (v56, splat(v57 as u32));
						break 'b17;
					}
				}
				v122 = bic_r(v58, v120);
				v123 = any(&v122);
				if v123 {
					'b22: {
						v125 = id1ec712f362c5477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v122, a0, v79, 29u32);
						v127 = cne_r(v125, splat(4294967295u32 as u32));
						v128 = and_r(v122, v127);
						v129 = any(&v128);
						if v129 {
							sta_u32(a3, v128, v79);
							v133 = bsl_r(v128, splat(6u32 as u32), v121);
							v134 = orr_r(v120, v128);
							(v137, v138) = (v134, v133);
							break 'b22;
						} else {
							(v137, v138) = (v120, v121);
							break 'b22;
						}
					}
					v139 = bic_r(v122, v137);
					v140 = any(&v139);
					if v140 {
						'b27: {
							v142 = id1ec712f362c5477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v139, a0, a2, 28u32);
							v144 = cne_r(v142, splat(4294967295u32 as u32));
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								sta_u32(a3, v145, a2);
								v150 = bsl_r(v145, splat(7u32 as u32), v138);
								v151 = orr_r(v137, v145);
								(v154, v155) = (v151, v150);
								break 'b27;
							} else {
								(v154, v155) = (v137, v138);
								break 'b27;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = any(&v156);
						if v157 {
							v159 = fla((cx.fp as u64).wrapping_add(1792), 8);
							v160 = id9bdc3d28f2efbcb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v156, a0, v79, v159, a3);
							v162 = cne_r(v160, splat(4294967295u32 as u32));
							v163 = and_r(v156, v162);
							v164 = bsl_r(v163, v160, v155);
							v165 = orr_r(v154, v163);
							v166 = bic_r(v156, v165);
							v167 = any(&v166);
							if v167 {
								'b34: {
									v170 = add64(a0, splat64(168u64 as u64));
									v171 = lda_u64(v170, v166);
									v172 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v173 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
									i2ed3af1e7b7f55c2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a1, 0u32, v171, v172, v173, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v175 = id1ec712f362c5477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a0, v79, 30u32);
									v177 = cne_r(v175, splat(4294967295u32 as u32));
									v178 = and_r(v166, v177);
									v179 = any(&v178);
									if v179 {
										v182 = i3676a5099c10178b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, a1, a2, splat((-1i64 as i32) as u32), v175, a3);
										v184 = cne_r(v182, splat(4294967295u32 as u32));
										v185 = and_r(v178, v184);
										v186 = bsl_r(v185, v182, v164);
										v187 = orr_r(v165, v185);
										(v190, v191) = (v187, v186);
										break 'b34;
									} else {
										(v190, v191) = (v165, v164);
										break 'b34;
									}
								}
								v192 = bic_r(v166, v190);
								v193 = any(&v192);
								if v193 {
									v195 = id1ec712f362c5477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v192, a0, a2, 27u32);
									v197 = ceq_r(v195, splat(4294967295u32 as u32));
									v198 = and_r(v192, v197);
									v199 = bsl_r(v198, splat(4294967295u32 as u32), v191);
									v200 = orr_r(v190, v198);
									v201 = bic_r(v192, v200);
									v202 = any(&v201);
									if v202 {
										'b41: {
											v205 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v201, a0, v195);
											v208 = cne_r(and_r(v205, splat(65535u32 as u32)), splat(23u32 as u32));
											v209 = and_r(v201, v208);
											v210 = any(&v209);
											if v210 {
												sta_u32(a3, v209, v195);
												v214 = bsl_r(v209, splat(8u32 as u32), v199);
												v215 = orr_r(v200, v209);
												(v218, v219) = (v215, v214);
												break 'b41;
											} else {
												(v218, v219) = (v200, v199);
												break 'b41;
											}
										}
										v220 = bic_r(v201, v218);
										v221 = any(&v220);
										if v221 {
											v223 = lda_u64(v61, v220);
											v224 = lda_u64(v61, v220);
											v225 = i5a555d803ea9135a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, v223, v63, v224, v195);
											(v228, v229, v230, v231, v232, v233, v234, v235) = (v220, v225, v218, splat(v8 as u32), splat((0i64 as i32) as u32), v219, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v236 = any(&v228);
													if v236 {
														v244 = cne_r(v229, splat(4294967295u32 as u32));
														v245 = and_r(v228, v244);
														v246 = any(&v245);
														if v246 {
															'b54: {
																v249 = icf6c2634129c00ce(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v245, a0, v229);
																v251 = ceq_r(v249, R([vdupq_n_u32(0); 1]));
																v252 = and_r(v245, v251);
																v253 = bic_r(v245, v252);
																v254 = bic_r(v253, v230);
																v255 = any(&v254);
																if v255 {
																	'b55: {
																		v258 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v254, a0, v229);
																		v260 = bsl_r(v254, and_r(v258, splat(65535u32 as u32)), v231);
																		v262 = ceq_r(v260, splat(25u32 as u32));
																		v263 = and_r(v254, v262);
																		v264 = bic_r(v254, v262);
																		v265 = any(&v263);
																		if v265 {
																			v278 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																			v279 = i2e625f0f77773bc0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v263, a0, a1, a2, v232, v278, v229, a3);
																			v281 = cne_r(v279, splat(4294967295u32 as u32));
																			v282 = and_r(v263, v281);
																			v283 = bsl_r(v282, v279, v233);
																			v284 = orr_r(v230, v282);
																			(v287, v288) = (v283, v284);
																			break 'b55;
																		} else {
																			(v287, v288) = (v233, v230);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v289 = any(&v264);
																		if v289 {
																			'b65: {
																				v292 = ceq_r(v260, splat(26u32 as u32));
																				v293 = and_r(v264, v292);
																				v294 = bic_r(v264, v292);
																				v295 = any(&v293);
																				if v295 {
																					'b66: {
																						v307 = id1ec712f362c5477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v229, 33u32);
																						v309 = ceq_r(v307, splat(4294967295u32 as u32));
																						v310 = and_r(v293, v309);
																						v311 = any(&v310);
																						if v311 {
																							sta_u32(a3, v310, v229);
																							v320 = bsl_r(v310, splat(9u32 as u32), v287);
																							v321 = orr_r(v288, v310);
																							(v324, v325) = (v321, v320);
																							break 'b66;
																						} else {
																							(v324, v325) = (v288, v287);
																							break 'b66;
																						}
																					}
																					v326 = bic_r(v293, v252);
																					v327 = bic_r(v326, v324);
																					v328 = any(&v327);
																					if v328 {
																						'b78: {
																							v330 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v327, a0, v307);
																							v332 = bsl_r(v327, and_r(v330, splat(65535u32 as u32)), v234);
																							v334 = cne_r(v332, splat(25u32 as u32));
																							v335 = and_r(v327, v334);
																							v336 = any(&v335);
																							if v336 {
																								sta_u32(a3, v335, v307);
																								v340 = bsl_r(v335, splat(10u32 as u32), v325);
																								v341 = orr_r(v324, v335);
																								(v344, v345) = (v341, v340);
																								break 'b78;
																							} else {
																								(v344, v345) = (v324, v325);
																								break 'b78;
																							}
																						}
																						v346 = bic_r(v327, v252);
																						v347 = bic_r(v346, v344);
																						v348 = any(&v347);
																						if v348 {
																							v351 = lda_u64(add64(a0, splat64(184u64 as u64)), v347);
																							v352 = i2e625f0f77773bc0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v347, a0, a1, a2, v232, v351, v307, a3);
																							v354 = cne_r(v352, splat(4294967295u32 as u32));
																							v355 = and_r(v347, v354);
																							v356 = bsl_r(v355, v352, v345);
																							v357 = orr_r(v344, v355);
																							(v314, v315, v316) = (v356, v357, v332);
																							break 'b65;
																						} else {
																							(v314, v315, v316) = (v345, v344, v332);
																							break 'b65;
																						}
																					} else {
																						(v314, v315, v316) = (v325, v324, v234);
																						break 'b65;
																					}
																				} else {
																					(v314, v315, v316) = (v287, v288, v234);
																					break 'b65;
																				}
																			}
																			v317 = any(&v294);
																			if v317 {
																				'b77: {
																					v361 = ceq_r(v260, splat(27u32 as u32));
																					v362 = and_r(v294, v361);
																					v363 = bic_r(v294, v361);
																					v364 = any(&v362);
																					if v364 {
																						'b79: {
																							v367 = id1ec712f362c5477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v362, a0, v229, 35u32);
																							v369 = ceq_r(v367, splat(4294967295u32 as u32));
																							v370 = and_r(v362, v369);
																							v371 = any(&v370);
																							if v371 {
																								sta_u32(a3, v370, v229);
																								v380 = bsl_r(v370, splat(11u32 as u32), v314);
																								v381 = orr_r(v315, v370);
																								(v384, v385) = (v381, v380);
																								break 'b79;
																							} else {
																								(v384, v385) = (v315, v314);
																								break 'b79;
																							}
																						}
																						v386 = bic_r(v362, v252);
																						v387 = bic_r(v386, v384);
																						v388 = any(&v387);
																						if v388 {
																							v390 = lda_u64(v170, v387);
																							v391 = sx64(v232);
																							v392 = ((-1i64 as i32) as i64);
																							v394 = lda_u64(add64(a0, splat64(192u64 as u64)), v387);
																							v395 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a0, v367);
																							i2ed3af1e7b7f55c2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a1, 1u32, v390, v172, v391, v392, v394, v395);
																							if v388 {
																								(v399, v400, v401, v402, v403) = (v387, 0u32, v235, v385, v384);
																								'l88: loop {
																									'b91: {
																										if ((v400 == 0u32)) {
																											v408 = bsl_r(v399, splat(34u32 as u32), v401);
																											v412 = v408;
																											break 'b91;
																										} else {
																											v410 = bsl_r(v399, splat(36u32 as u32), v401);
																											v412 = v410;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v413 = (words1(v412)[first(&v399) & 15] as u32);
																										v414 = id1ec712f362c5477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v399, a0, v229, v413);
																										v416 = ceq_r(v414, splat(4294967295u32 as u32));
																										v417 = and_r(v399, v416);
																										v418 = any(&v417);
																										if v418 {
																											sta_u32(a3, v417, v229);
																											v421 = bsl_r(v417, splat(12u32 as u32), v402);
																											v422 = orr_r(v403, v417);
																											(v425, v426) = (v422, v421);
																											break 'b94;
																										} else {
																											(v425, v426) = (v403, v402);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v427 = bic_r(v399, v425);
																										v428 = any(&v427);
																										if v428 {
																											v430 = lda_u64(v170, v427);
																											v431 = (v400 as i64);
																											i2ed3af1e7b7f55c2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a1, 2u32, v430, v172, v391, v392, splat64(v431 as u64), cat_w(v414, R([vdupq_n_u32(0); 1])));
																											v434 = i563698b50d2c6b0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, a1, v414, a3);
																											v436 = cne_r(v434, splat(4294967295u32 as u32));
																											v437 = and_r(v427, v436);
																											v438 = bsl_r(v437, v434, v426);
																											v439 = orr_r(v425, v437);
																											(v442, v443) = (v439, v438);
																											break 'b97;
																										} else {
																											(v442, v443) = (v425, v426);
																											break 'b97;
																										}
																									}
																									v444 = bic_r(v399, v442);
																									v445 = any(&v444);
																									if v445 {
																										v447 = v400.wrapping_add(1u32);
																										if v445 {
																											if ((v447 < 2u32)) {
																												(v399, v400, v401, v402, v403) = (v444, v447, v412, v443, v442);
																												continue 'l88;
																											} else {
																												(v374, v375, v376) = (v443, v442, v412);
																												break 'b77;
																											}
																										} else {
																											(v374, v375, v376) = (v443, v442, v412);
																											break 'b77;
																										}
																									} else {
																										(v374, v375, v376) = (v443, v442, v412);
																										break 'b77;
																									}
																								}
																							} else {
																								(v374, v375, v376) = (v385, v384, v235);
																								break 'b77;
																							}
																						} else {
																							(v374, v375, v376) = (v385, v384, v235);
																							break 'b77;
																						}
																					} else {
																						(v374, v375, v376) = (v314, v315, v235);
																						break 'b77;
																					}
																				}
																				v377 = any(&v363);
																				if v377 {
																					sta_u32(a3, v363, v229);
																					v456 = bsl_r(v363, splat(13u32 as u32), v374);
																					v457 = orr_r(v375, v363);
																					(v298, v299, v300, v301) = (v457, v456, v316, v376);
																					break 'b62;
																				} else {
																					(v298, v299, v300, v301) = (v375, v374, v316, v376);
																					break 'b62;
																				}
																			} else {
																				(v298, v299, v300, v301) = (v315, v314, v316, v235);
																				break 'b62;
																			}
																		} else {
																			(v298, v299, v300, v301) = (v288, v287, v234, v235);
																			break 'b62;
																		}
																	}
																	v302 = bic_r(v254, v252);
																	v303 = bic_r(v302, v298);
																	v305 = bsl_r(v303, add_r(v232, splat((1i64 as i32) as u32)), v232);
																	(v268, v269, v270, v271, v272, v273) = (v298, v260, v305, v299, v300, v301);
																	break 'b54;
																} else {
																	(v268, v269, v270, v271, v272, v273) = (v230, v231, v232, v233, v234, v235);
																	break 'b54;
																}
															}
															v274 = bic_r(v245, v268);
															v275 = any(&v274);
															if v275 {
																v460 = i5ec98f6601356c11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v274, a0, v195, v229);
																(v228, v229, v230, v231, v232, v233, v234, v235) = (v274, v460, v268, v269, v270, v271, v272, v273);
																continue 'l44;
															} else {
																(v238, v239) = (v268, v271);
																break 'b49;
															}
														} else {
															(v238, v239) = (v230, v233);
															break 'b49;
														}
													} else {
														(v238, v239) = (v230, v233);
														break 'b49;
													}
												}
												v240 = bic_r(v220, v238);
												v241 = bsl_r(v240, splat(4294967295u32 as u32), v239);
												v68 = v241;
												break 'b7;
											}
										} else {
											v68 = v219;
											break 'b7;
										}
									} else {
										v68 = v199;
										break 'b7;
									}
								} else {
									v68 = v191;
									break 'b7;
								}
							} else {
								v68 = v164;
								break 'b7;
							}
						} else {
							v68 = v155;
							break 'b7;
						}
					} else {
						v68 = v138;
						break 'b7;
					}
				} else {
					v68 = v121;
					break 'b7;
				}
			}
		} else {
			v68 = splat(v57 as u32);
			break 'b7;
		}
	}
	return v68;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bead06832b66be9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i6f63155ba932985d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c08e5c8b27a7e2a(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i0a66a1f010a6202a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c399de5943d2f1a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words1(v42)[first(&v37) & 15] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 15] as u64);
					v48 = (words1(v31)[first(&v46) & 15] as u32);
					v49 = (words1(v19)[first(&v46) & 15] as u32);
					v50 = (words1(a2)[first(&v46) & 15] as u32);
					v51 = i298d955b051e65a1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i92da5e9733a1c1e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c93fe7ac81e94db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i98f10227acb6a1be(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cab2b297181d97a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v9 = 0u32;
		v13 = (l64(a0)[first(&v1) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v33, a3, 1u32);
			v35 = lo::<1, 2>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v9 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words1(v66)[first(&v61) & 15] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 15] as u64);
						v72 = (l64(a1)[first(&v70) & 15] as u64);
						v73 = (l64(a2)[first(&v70) & 15] as u64);
						v74 = (words1(a3)[first(&v70) & 15] as u32);
						v75 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = ifdca3be6c4edccc0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cdf645b3153c3d1(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v40: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: i64;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: i64;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v248: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v40 = a2;
			break 'b3;
		} else {
			'b6: {
				v34 = ceq_r(a3, splat(6u32 as u32));
				v35 = and_r(v2, v34);
				v36 = add64(a1, splat64(16u64 as u64));
				v37 = lda_u64(v36, v35);
				v38 = (a5 == 1u32);
				if v38 {
					v44 = 320u32;
					break 'b6;
				} else {
					v44 = 324u32;
					break 'b6;
				}
			}
			v47 = lda_u32(add64(v37, splat64(((v44 as u64)) as u64)), v35);
			v48 = cat_w(v47, R([vdupq_n_u32(0); 1]));
			v49 = bic_r(v2, v35);
			v50 = any(&v49);
			if v50 {
				'b11: {
					v52 = cle_r(a3, splat(1u32 as u32));
					v53 = (a5 == 2u32);
					v55 = and_r(v52, splat(if v53 { u32::MAX } else { 0 }));
					v56 = and_r(v49, v55);
					v57 = any(&v56);
					if v57 {
						v60 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v56, a1, a4);
						v63 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v60, splat(65535u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v56, v63), 1);
						v68 = bsl_w(v56, cat_w(v66, R([vdupq_n_u32(0); 1])), v48);
						v69 = orr_r(v35, v56);
						(v72, v73) = (v69, v68);
						break 'b11;
					} else {
						(v72, v73) = (v35, v48);
						break 'b11;
					}
				}
				v74 = bic_r(v49, v72);
				v75 = any(&v74);
				if v75 {
					'b16: {
						v77 = ceq_r(a3, splat(0u32 as u32));
						v78 = (a5 == 3u32);
						v80 = and_r(v77, splat(if v78 { u32::MAX } else { 0 }));
						v81 = and_r(v74, v80);
						v82 = any(&v81);
						if v82 {
							v85 = add64(a1, splat64(8u64 as u64));
							v86 = lda_u64(v85, v81);
							v87 = add64(a1, splat64(32u64 as u64));
							v88 = lda_u64(v85, v81);
							v89 = i426935bb81e7096f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v81, v86, v87, v88, a4);
							v91 = bsl_w(v81, cat_w(v89, R([vdupq_n_u32(0); 1])), v73);
							v92 = orr_r(v72, v81);
							(v95, v96) = (v92, v91);
							break 'b16;
						} else {
							(v95, v96) = (v72, v73);
							break 'b16;
						}
					}
					v97 = bic_r(v74, v95);
					v98 = any(&v97);
					if v98 {
						'b21: {
							v102 = and_r(v77, splat(if ((a5 == 4u32)) { u32::MAX } else { 0 }));
							v103 = and_r(v97, v102);
							v104 = any(&v103);
							if v104 {
								v107 = add64(a1, splat64(8u64 as u64));
								v108 = lda_u64(v107, v103);
								v109 = add64(a1, splat64(32u64 as u64));
								v110 = lda_u64(v107, v103);
								v111 = i2c46e3ee67815ac6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v103, v108, v109, v110, a4);
								v113 = bsl_w(v103, cat_w(v111, R([vdupq_n_u32(0); 1])), v96);
								v114 = orr_r(v95, v103);
								(v117, v118) = (v114, v113);
								break 'b21;
							} else {
								(v117, v118) = (v95, v96);
								break 'b21;
							}
						}
						v119 = bic_r(v97, v117);
						v120 = any(&v119);
						if v120 {
							'b26: {
								v122 = ceq_r(a3, splat(2u32 as u32));
								v123 = ceq_r(a3, splat(3u32 as u32));
								v126 = and_r(orr_r(v122, v123), splat(if v38 { u32::MAX } else { 0 }));
								v127 = and_r(v119, v126);
								v128 = any(&v127);
								if v128 {
									v131 = ie4afa6efb05fcfb0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a1, a4);
									v133 = ceq_r(v131, splat(4294967295u32 as u32));
									v134 = bic_r(v127, v133);
									v135 = ((-1i64 as i32) as i64);
									v138 = bsl_w(v127, bsl_w(v134, cat_w(v131, R([vdupq_n_u32(0); 1])), splat64(v135 as u64)), v118);
									v139 = orr_r(v117, v127);
									(v142, v143) = (v139, v138);
									break 'b26;
								} else {
									(v142, v143) = (v117, v118);
									break 'b26;
								}
							}
							v144 = bic_r(v119, v142);
							v145 = any(&v144);
							if v145 {
								'b31: {
									v148 = and_r(v122, splat(if v53 { u32::MAX } else { 0 }));
									v149 = and_r(v144, v148);
									v150 = any(&v149);
									if v150 {
										v153 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v149, a1, a4);
										v159 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v153, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v162 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v159), 1);
										v164 = bsl_w(v149, cat_w(v162, R([vdupq_n_u32(0); 1])), v143);
										v165 = orr_r(v142, v149);
										(v168, v169) = (v165, v164);
										break 'b31;
									} else {
										(v168, v169) = (v142, v143);
										break 'b31;
									}
								}
								v170 = bic_r(v144, v168);
								v171 = any(&v170);
								if v171 {
									'b38: {
										v174 = and_r(v123, splat(if v78 { u32::MAX } else { 0 }));
										v175 = and_r(v170, v174);
										v176 = any(&v175);
										if v176 {
											'b39: {
												v179 = ie4afa6efb05fcfb0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v175, a1, a4);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = bic_r(v175, v181);
												v183 = ((-1i64 as i32) as i64);
												v184 = any(&v182);
												if v184 {
													v192 = i956f7b127938aba5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v182, a1, v179, a4);
													v193 = bsl_w(v182, v192, splat64(v183 as u64));
													v196 = v193;
													break 'b39;
												} else {
													v196 = splat64(v183 as u64);
													break 'b39;
												}
											}
											v197 = bsl_w(v175, v196, v169);
											v198 = orr_r(v168, v175);
											(v187, v188) = (v198, v197);
											break 'b38;
										} else {
											(v187, v188) = (v168, v169);
											break 'b38;
										}
									}
									v189 = bic_r(v170, v187);
									v190 = any(&v189);
									if v190 {
										'b44: {
											v202 = and_r(ceq_r(a3, splat(4u32 as u32)), splat(if v53 { u32::MAX } else { 0 }));
											v203 = and_r(v189, v202);
											v204 = any(&v203);
											if v204 {
												v207 = lda_u64(v36, v203);
												v212 = lda_u32(add64(v207, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v203);
												v214 = bsl_w(v203, cat_w(v212, R([vdupq_n_u32(0); 1])), v188);
												v215 = orr_r(v187, v203);
												(v218, v219) = (v215, v214);
												break 'b44;
											} else {
												(v218, v219) = (v187, v188);
												break 'b44;
											}
										}
										v220 = bic_r(v189, v218);
										v221 = any(&v220);
										if v221 {
											'b51: {
												v225 = and_r(ceq_r(a3, splat(5u32 as u32)), splat(if v53 { u32::MAX } else { 0 }));
												v226 = and_r(v220, v225);
												v227 = any(&v226);
												if v227 {
													v230 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words1(iota(0)); stj_u64(v226, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v232 = i6afeb63bdfb40408(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v226, a1, a4, v230);
													v233 = v232;
													v234 = and_r(v226, v233);
													v235 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v236 = bsl_w(v234, v235, v219);
													v237 = orr_r(v218, v234);
													v238 = bic_r(v226, v237);
													v239 = any(&v238);
													if v239 {
														v248 = lda_u64(v36, v238);
														v255 = lda_u32(add64(v248, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v238);
														v257 = bsl_w(v238, cat_w(v255, R([vdupq_n_u32(0); 1])), v236);
														v258 = orr_r(v237, v238);
														(v242, v243) = (v258, v257);
														break 'b51;
													} else {
														(v242, v243) = (v237, v236);
														break 'b51;
													}
												} else {
													(v242, v243) = (v218, v219);
													break 'b51;
												}
											}
											v244 = bic_r(v220, v242);
											v246 = bsl_w(v244, cat_w(a4, R([vdupq_n_u32(0); 1])), v243);
											v40 = v246;
											break 'b3;
										} else {
											v40 = v219;
											break 'b3;
										}
									} else {
										v40 = v188;
										break 'b3;
									}
								} else {
									v40 = v169;
									break 'b3;
								}
							} else {
								v40 = v143;
								break 'b3;
							}
						} else {
							v40 = v118;
							break 'b3;
						}
					} else {
						v40 = v96;
						break 'b3;
					}
				} else {
					v40 = v73;
					break 'b3;
				}
			} else {
				v40 = v48;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d515571bff64376(cx: Cx) {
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
	ie8603f1f96016b31(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dca747e14bc92d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v28: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v56: u32;
	v1 = k;
	v13 = 0u32;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24, v25) = (v1, 0u32, splat(v13 as u32), v20);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v32 = add_r(a8, splat(8u32 as u32));
				v35 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v32), 1);
				v36 = bsl_r(v22, v35, v24);
				v38 = clt_r(splat(v23 as u32), v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v43 = icfe3920ba766e8f6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
					v44 = v43;
					v48 = bsl_r(v39, mul_r(eor_r(v25, (lo::<1, 2>(v44))), splat(2246822519u32 as u32)), v25);
					v53 = bsl_r(v39, mul_r(eor_r(v48, (lo::<1, 2>(shr64(v44, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v40 {
						v56 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v39, v56, v36, v53);
						continue 'l1;
					} else {
						v28 = v53;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5df726668107b025(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i66d98633cfc5e4e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v50 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19, v20) = (v27, v50, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `wv_held_before`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e17777df86aa8fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = i7363ff35963959a2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e264ae60777f372(cx: Cx) {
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
	i5c93fe7ac81e94db(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e2f5f61562b592e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 15] as u64);
				v67 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words1(v119)[first(&v58) & 15] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 15] as u64);
								v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words1(v154)[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

