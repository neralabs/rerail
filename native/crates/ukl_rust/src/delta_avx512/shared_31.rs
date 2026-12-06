//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6627e87495a81288(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(46592), v6);
	v55 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = if762121b01fc084b(cx, fp.wrapping_add(46592), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = id2ad57e00e046617(cx, fp.wrapping_add(46592), v6, v58);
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
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			i1e21793fd4875a36(cx, fp.wrapping_add(46592), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			ib2cf00c6ea2fdc93(cx, fp.wrapping_add(46592), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v6, v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v6, v52, v142);
			v144 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 104);
			ia746df4cefabce48(cx, fp.wrapping_add(46592), v6, splat64(v143 as u64), v121, v148);
			v151 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v6, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v6, 104);
			ie122c298f2381bb5(cx, fp.wrapping_add(46592), v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `intern_made_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6640b1170a4de7f4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib0999514765651d0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6648acf322f33818(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	idf1ced652fe46c1e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66d8854d42494dbf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i207757caffb87281(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 15] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words1(a7)[first(&v43) & 15] as u32);
					v45 = ie6eebd05aa8ca113(cx, fp.wrapping_add(3072), v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66dcf83ee37385bf(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v29: R<1>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v126: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: R<1>;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v172: u32;
	let mut v196: R<1>;
	let mut v217: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v193: bool;
	let mut v199: u64;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v205: bool;
	let mut v206: R<1>;
	let mut v209: u32;
	let mut v236: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v262: u32;
	let mut v249: u32;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v254: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v349: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v351: u32;
	let mut v354: u64;
	let mut v355: u32;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v291: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v371: u32;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v399: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v302: u64;
	let mut v303: u32;
	let mut v381: u32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v439: bool;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v308: u32;
	let mut v309: bool;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v441: bool;
	let mut v573: R<1>;
	let mut v574: u32;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v314: u32;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v553: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v601: u32;
	let mut v975: u64;
	let mut v976: R<1>;
	let mut v1003: u64;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v655: bool;
	let mut v324: bool;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v458: u32;
	let mut v459: u32;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v657: bool;
	let mut v1022: u64;
	let mut v1024: u32;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v967: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v481: bool;
	let mut v660: R<1>;
	let mut v661: u32;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v672: u32;
	let mut v677: u32;
	let mut v681: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v341: u32;
	let mut v545: u32;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v500: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v708: bool;
	let mut v524: u32;
	let mut v528: u32;
	let mut v529: bool;
	let mut v532: R<1>;
	let mut v505: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v712: u64;
	let mut v713: u32;
	let mut v716: R<1>;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v542: R<1>;
	let mut v539: bool;
	let mut v540: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v510: R<1>;
	let mut v959: u32;
	let mut v719: bool;
	let mut v543: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v747: bool;
	let mut v721: R<1>;
	let mut v751: R<1>;
	let mut v754: R<1>;
	let mut v722: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v736: u64;
	let mut v737: u32;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: u32;
	let mut v742: R<1>;
	let mut v743: u32;
	let mut v745: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v808: bool;
	let mut v767: u32;
	let mut v774: R<1>;
	let mut v893: R<1>;
	let mut v813: u32;
	let mut v814: u32;
	let mut v815: bool;
	let mut v818: R<1>;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v881: R<1>;
	let mut v882: u32;
	let mut v894: bool;
	let mut v828: R<1>;
	let mut v825: bool;
	let mut v826: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: bool;
	let mut v778: u32;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v891: R<1>;
	let mut v909: R<1>;
	let mut v912: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v840: R<1>;
	let mut v901: u32;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v841: bool;
	let mut v917: bool;
	let mut v920: R<1>;
	let mut v925: u32;
	let mut v929: u32;
	let mut v931: u32;
	let mut v935: u32;
	let mut v936: bool;
	let mut v939: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v946: R<1>;
	let mut v944: R<1>;
	let mut v940: R<1>;
	let mut v951: R<1>;
	let mut v953: R<2>;
	let mut v954: R<1>;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v949: R<1>;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	v29 = k;
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(46080), v29);
	v94 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = if762121b01fc084b(cx, fp.wrapping_add(46080), v29, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v101 = id2ad57e00e046617(cx, fp.wrapping_add(46080), v29, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v117 = v116.wrapping_add(360u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = (v118 != 0u32);
			if v119 {
				v126 = v119;
				break 'b5;
			} else {
				v123 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v124 = (v123 != 0u32);
				v126 = v124;
				break 'b5;
			}
		}
		if v126 {
			return ;
		} else {
			v131 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(16u32) as u32), a28);
			v136 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v138 = cge_r(v131, splat(v136 as u32));
			v139 = and_r(v29, v138);
			v140 = bic_r(v29, v139);
			v141 = any(&v140);
			if v141 {
				'b14: {
					v143 = (fp as u64).wrapping_add(26880);
					i8e5c1daca7a0df65(cx, fp.wrapping_add(46080), v140, v91, v108);
					v145 = (fp as u64).wrapping_add(60928);
					core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 216);
					v148 = (((v143.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v151 = icf4e1a1928d3c175(cx, fp.wrapping_add(46080), v140, v91, v150);
					v152 = idc2b57642b31b8a0(cx, fp.wrapping_add(46080), v140, v91, v108);
					v154 = (((v151.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v155 = v151.wrapping_add(536u64);
					v156 = (((v155 as u64)) as *const u32).read_unaligned();
					if v141 {
						if ((0u32 < v152)) {
							v159 = 0u32;
							'l15: loop {
								'b25: {
									v161 = 2560u32.wrapping_add(24u32.wrapping_mul(v159));
									v164 = (((v151.wrapping_add(((v161 as u64))) as u64)) as *const u32).read_unaligned();
									v168 = (((v151.wrapping_add(((v161.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = (((v151.wrapping_add(((v161.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										if ((v168 > 0u32)) {
											v188 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v164)) as u64))) as u64)) as *const u32).read_unaligned();
											v192 = (((v151.wrapping_add(((v188.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v193 = (v192 != 0u32);
											if v193 {
												v205 = if2e464d386ad9d37(cx, fp.wrapping_add(46080), v140, v151, v188);
												v206 = bsl_r(v140, splat(if v205 { u32::MAX } else { 0 }), splat(if v193 { u32::MAX } else { 0 }));
												v196 = v206;
												break 'b25;
											} else {
												v196 = splat(if v193 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v196 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v196 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v199 = v151.wrapping_add(((v161.wrapping_add(8u32) as u64)));
								v200 = v196;
								v201 = bic_r(v140, v200);
								(((v199 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32)))[last(&v140)] as u32));
								if v141 {
									v209 = v159.wrapping_add(1u32);
									if v141 {
										if ((v209 < v152)) {
											v159 = v209;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v141 {
						if ((0u32 < v152)) {
							v217 = 0u32;
							'l26: loop {
								'b42: {
									v219 = 2560u32.wrapping_add(24u32.wrapping_mul(v217));
									v222 = v151.wrapping_add(((v219.wrapping_add(8u32) as u64)));
									v223 = (((v222 as u64)) as *const u32).read_unaligned();
									if ((((v223 & 1u32)) != 0u32)) {
										v236 = (((v151.wrapping_add(((v219 as u64))) as u64)) as *const u32).read_unaligned();
										v241 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v236)) as u64))) as u64)) as *const u32).read_unaligned();
										v245 = (((v151.wrapping_add(((v241.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v246 = i3c10df942ad3b6e9(cx, fp.wrapping_add(48128), v140, v151, v152, v154, v245, v245);
										if v246 {
											v249 = (((v222 as u64)) as *const u32).read_unaligned();
											(((v222 as u64)) as *mut u32).write_unaligned(((v249 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v141 {
									v254 = v217.wrapping_add(1u32);
									if v141 {
										if ((v254 < v152)) {
											v217 = v254;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v141 {
						if ((0u32 < v152)) {
							v262 = 0u32;
							'l43: loop {
								'b57: {
									v264 = 2560u32.wrapping_add(24u32.wrapping_mul(v262));
									v267 = v151.wrapping_add(((v264.wrapping_add(12u32) as u64)));
									v268 = (((v267 as u64)) as *const u32).read_unaligned();
									v269 = (v268 == 0u32);
									if v269 {
										v281 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v283 = bsl_r(v140, splat(if ((v281 > 0u32)) { u32::MAX } else { 0 }), splat(if v269 { u32::MAX } else { 0 }));
										v286 = v283;
										break 'b57;
									} else {
										v286 = splat(if v269 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v287 = v286;
									v288 = and_r(v140, v287);
									v289 = any(&v288);
									if v289 {
										v291 = i77f3e4816dfe7490(cx, fp.wrapping_add(46080), v288, v151, v152, v154, v262);
										v292 = bsl_r(v288, splat(if v291 { u32::MAX } else { 0 }), v286);
										v295 = v292;
										break 'b70;
									} else {
										v295 = v286;
										break 'b70;
									}
								}
								'b85: {
									v296 = v295;
									v297 = and_r(v140, v296);
									v298 = any(&v297);
									if v298 {
										v302 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v303 = (((v302 as u64)) as *const u32).read_unaligned();
										(((v302 as u64)) as *mut u32).write_unaligned(((v303 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v308 = (((v267 as u64)) as *const u32).read_unaligned();
									v309 = (v308 == 0u32);
									if v309 {
										v314 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v316 = bsl_r(v140, splat(if ((v314 > 0u32)) { u32::MAX } else { 0 }), splat(if v309 { u32::MAX } else { 0 }));
										v319 = v316;
										break 'b105;
									} else {
										v319 = splat(if v309 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v320 = v319;
									v321 = and_r(v140, v320);
									v322 = any(&v321);
									if v322 {
										v324 = i0e8f0aff796b2d6d(cx, fp.wrapping_add(46080), v321, v151, v152, v154, v262);
										v325 = bsl_r(v321, splat(if v324 { u32::MAX } else { 0 }), v319);
										v328 = v325;
										break 'b123;
									} else {
										v328 = v319;
										break 'b123;
									}
								}
								'b141: {
									v329 = v328;
									v330 = and_r(v140, v329);
									v331 = any(&v330);
									if v331 {
										v335 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v336 = (((v335 as u64)) as *const u32).read_unaligned();
										(((v335 as u64)) as *mut u32).write_unaligned(((v336 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v141 {
									v341 = v262.wrapping_add(1u32);
									if v141 {
										if ((v341 < v152)) {
											v262 = v341;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v141 {
						if ((0u32 < v152)) {
							v349 = 0u32;
							'l58: loop {
								'b71: {
									v351 = 2560u32.wrapping_add(24u32.wrapping_mul(v349));
									v354 = v151.wrapping_add(((v351.wrapping_add(8u32) as u64)));
									v355 = (((v354 as u64)) as *const u32).read_unaligned();
									if ((((v355 & 8u32)) != 0u32)) {
										(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v371 = (((v354 as u64)) as *const u32).read_unaligned();
										if ((((v371 & 16u32)) != 0u32)) {
											(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(13u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v141 {
									v381 = v349.wrapping_add(1u32);
									if v141 {
										if ((v381 < v152)) {
											v349 = v381;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v141 {
						if ((0u32 < v152)) {
							(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v140, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v399 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v402 = (((base_on(&v389, (v151.wrapping_add(((v399 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v406 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v410 != 0u32)) {
										(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
										break 'b88;
									} else {
										v439 = any(&v389);
										if v439 {
											v441 = ia7b304d525a655ab(cx, fp.wrapping_add(46080), v389, v151, v152, v154, v390);
											if v439 {
												if ((0u32 < v406)) {
													(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v389, 0u32, v391, v392, v393, v394, v395, v396, v397);
													'l118: loop {
														'b142: {
															'b136: {
																v458 = (((base_on(&v444, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v402.wrapping_add(v445))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v459 = ib87065de8009a6ab(cx, fp.wrapping_add(46080), v444, v151, v458);
																if v441 {
																	if ((v459 == 3u32)) {
																		(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v481 = any(&v444);
															if v481 {
																'b160: {
																	if ((v459 == 0u32)) {
																		v487 = bsl_r(v444, add_r(v446, splat(1u32 as u32)), v446);
																		(v491, v492, v493, v494, v495, v496) = (v487, v447, v448, v449, v450, v451);
																		break 'b160;
																	} else {
																		if ((v459 == 1u32)) {
																			v500 = bsl_r(v444, add_r(v447, splat(1u32 as u32)), v447);
																			(v491, v492, v493, v494, v495, v496) = (v446, v500, v448, v449, v450, v451);
																			break 'b160;
																		} else {
																			if ((v459 == 2u32)) {
																				v505 = bsl_r(v444, add_r(v448, splat(1u32 as u32)), v448);
																				(v491, v492, v493, v494, v495, v496) = (v446, v447, v505, v449, v450, v451);
																				break 'b160;
																			} else {
																				if ((v459 == 3u32)) {
																					v510 = bsl_r(v444, add_r(v449, splat(1u32 as u32)), v449);
																					(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v510, v450, v451);
																					break 'b160;
																				} else {
																					if ((v459 == 4u32)) {
																						v515 = bsl_r(v444, add_r(v450, splat(1u32 as u32)), v450);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v515, v451);
																						break 'b160;
																					} else {
																						v518 = bsl_r(v444, add_r(v451, splat(1u32 as u32)), v451);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v450, v518);
																						break 'b160;
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v497 = (v459 == 2u32);
																	if v497 {
																		'b185: {
																			v524 = (((v151.wrapping_add(((v458.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v528 = (((v151.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v529 = (v524 == v528);
																			if v529 {
																				v542 = splat(if v529 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v539 = i3c10df942ad3b6e9(cx, fp.wrapping_add(48128), v444, v151, v152, v154, v524, v528);
																				v540 = bsl_r(v444, splat(if v539 { u32::MAX } else { 0 }), splat(if v529 { u32::MAX } else { 0 }));
																				v542 = v540;
																				break 'b185;
																			}
																		}
																		v543 = bsl_r(v444, v542, splat(if v497 { u32::MAX } else { 0 }));
																		v532 = v543;
																		break 'b179;
																	} else {
																		v532 = splat(if v497 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v533 = v532;
																v534 = and_r(v444, v533);
																v536 = bsl_r(v534, add_r(v452, splat(1u32 as u32)), v452);
																(v466, v467, v468, v469, v470, v471, v472) = (v491, v492, v493, v494, v495, v496, v536);
																break 'b142;
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																break 'b142;
															}
														}
														v473 = bic_r(v444, v139);
														v474 = any(&v473);
														if v474 {
															v545 = v445.wrapping_add(1u32);
															if v474 {
																if ((v545 < v406)) {
																	(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v473, v545, v466, v467, v468, v469, v470, v471, v472);
																	continue 'l118;
																} else {
																	(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																	break 'b88;
																}
															} else {
																(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																break 'b88;
															}
														} else {
															(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
															break 'b88;
														}
													}
												} else {
													(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
													break 'b88;
												}
											} else {
												(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
												break 'b88;
											}
										} else {
											(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
											break 'b88;
										}
									}
								}
								v435 = bic_r(v389, v139);
								v436 = any(&v435);
								if v436 {
									v553 = v390.wrapping_add(1u32);
									if v436 {
										if ((v553 < v152)) {
											(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v435, v553, v428, v429, v430, v431, v432, v433, v434);
											continue 'l74;
										} else {
											(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
											break 'b69;
										}
									} else {
										(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
										break 'b69;
									}
								} else {
									(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
									break 'b69;
								}
							}
						} else {
							(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v420 = bic_r(v140, v139);
				v421 = any(&v420);
				if v421 {
					'b93: {
						v562 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v413));
						v564 = add_r(v562, mul_r(splat(4u32 as u32), v414));
						v566 = add_r(v564, mul_r(splat(4u32 as u32), v415));
						v568 = add_r(v566, mul_r(splat(4u32 as u32), v416));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v417));
						if v421 {
							if ((0u32 < v152)) {
								(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v420, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v418, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v590 = 2560u32.wrapping_add(24u32.wrapping_mul(v574));
										v593 = (((base_on(&v573, (v151.wrapping_add(((v590 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v597 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v601 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v601 != 0u32)) {
											v637 = bsl_r(v573, add_r(v575, splat(1u32 as u32)), v575);
											v638 = i9d87317fe33a7c6f(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 0u32);
											v639 = lo::<1, 2>(v638);
											v640 = i9d87317fe33a7c6f(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 1u32);
											v641 = lo::<1, 2>(v640);
											v642 = ceq_r(v576, splat(0u32 as u32));
											v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(v577.0[r])))));
											v645 = ceq_r(v639, v577);
											v649 = orr_r(v644, and_r(v645, clt_r(v641, v578)));
											v650 = and_r(v573, v649);
											v651 = bsl_r(v650, v639, v577);
											v652 = bsl_r(v650, v641, v578);
											v653 = bsl_r(v650, splat(v601 as u32), v576);
											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v637, v653, v651, v652, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
											break 'b119;
										} else {
											v655 = any(&v573);
											if v655 {
												v657 = ia7b304d525a655ab(cx, fp.wrapping_add(46080), v573, v151, v152, v154, v574);
												if v655 {
													if ((0u32 < v597)) {
														(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v573, 0u32, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														'l147: loop {
															'b174: {
																'b165: {
																	v672 = v593.wrapping_add(v661);
																	v677 = (((base_on(&v660, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v672)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v681 = (((base_on(&v660, (v151.wrapping_add(((v677.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v682 = v677.wrapping_add(48u32);
																	v683 = ib87065de8009a6ab(cx, fp.wrapping_add(46080), v660, v151, v677);
																	if v657 {
																		if ((v683 == 3u32)) {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v708 = any(&v660);
																if v708 {
																	v712 = v151.wrapping_add(((v677.wrapping_add(8u32) as u64)));
																	v713 = (((v712 as u64)) as *const u32).read_unaligned();
																	(v716, v717, v718) = (v660, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b196: {
																			v719 = any(&v716);
																			if v719 {
																				'b197: {
																					v747 = (v717 < 8u32);
																					if v747 {
																						v751 = bsl_r(v716, ceq_r(v718, splat(4294967295u32 as u32)), splat(if v747 { u32::MAX } else { 0 }));
																						v754 = v751;
																						break 'b197;
																					} else {
																						v754 = splat(if v747 { u32::MAX } else { 0 });
																						break 'b197;
																					}
																				}
																				v755 = v754;
																				v756 = and_r(v716, v755);
																				v757 = any(&v756);
																				if v757 {
																					'b213: {
																						if ((v713 != 0u32)) {
																							v767 = (((v151.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v717))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v767 == v713)) {
																								v771 = bsl_r(v756, splat(v717 as u32), v718);
																								v774 = v771;
																								break 'b213;
																							} else {
																								v774 = v718;
																								break 'b213;
																							}
																						} else {
																							v774 = v718;
																							break 'b213;
																						}
																					}
																					v775 = bic_r(v756, v139);
																					v776 = any(&v775);
																					if v776 {
																						v778 = v717.wrapping_add(1u32);
																						(v716, v717, v718) = (v775, v778, v774);
																						continue 'l184;
																					} else {
																						v721 = v774;
																						break 'b196;
																					}
																				} else {
																					v721 = v718;
																					break 'b196;
																				}
																			} else {
																				v721 = v718;
																				break 'b196;
																			}
																		}
																		'b202: {
																			v722 = bic_r(v660, v139);
																			if any(&v722) { (((v151.wrapping_add(((v677.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v721)[last(&v722)] as u32)); }
																			v727 = ceq_r(v721, splat(4294967295u32 as u32));
																			v728 = (v683 == 0u32);
																			v730 = and_r(v727, splat(if v728 { u32::MAX } else { 0 }));
																			v731 = and_r(v722, v730);
																			v733 = bsl_r(v731, add_r(v662, splat(1u32 as u32)), v662);
																			v736 = v151.wrapping_add(((v677.wrapping_add(28u32) as u64)));
																			v737 = (((base_on(&v722, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v739 = cgt_r(splat(v737 as u32), v663);
																			v740 = and_r(v722, v739);
																			v741 = (((base_on(&v740, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v742 = bsl_r(v740, splat(v741 as u32), v663);
																			v743 = i1db8fb321c4dd022(cx, fp.wrapping_add(46080), v722, v151, v677);
																			v745 = bsl_r(v722, add_r(v664, splat(v743 as u32)), v664);
																			if v728 {
																				v782 = bsl_r(v722, add_r(v665, splat(1u32 as u32)), v665);
																				v784 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v665));
																				{ let i = words1(v784); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v791, v792, v793, v794, v795, v796, v797) = (v782, v666, v667, v668, v669, v670, v671);
																				break 'b202;
																			} else {
																				if ((v683 == 1u32)) {
																					v801 = bsl_r(v722, add_r(v666, splat(1u32 as u32)), v666);
																					v803 = add_r(v562, mul_r(splat(4u32 as u32), v666));
																					{ let i = words1(v803); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v791, v792, v793, v794, v795, v796, v797) = (v665, v801, v667, v668, v669, v670, v671);
																					break 'b202;
																				} else {
																					'b219: {
																						v808 = (v683 == 2u32);
																						if v808 {
																							'b225: {
																								v813 = (((base_on(&v722, (v151.wrapping_add(((v682.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v814 = (((base_on(&v722, (v712 as u64)) as u64)) as *const u32).read_unaligned();
																								v815 = (v813 == v814);
																								if v815 {
																									v828 = splat(if v815 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v825 = i3c10df942ad3b6e9(cx, fp.wrapping_add(48128), v722, v151, v152, v154, v813, v814);
																									v826 = bsl_r(v722, splat(if v825 { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																									v828 = v826;
																									break 'b225;
																								}
																							}
																							v829 = bsl_r(v722, v828, splat(if v808 { u32::MAX } else { 0 }));
																							v818 = v829;
																							break 'b219;
																						} else {
																							v818 = splat(if v808 { u32::MAX } else { 0 });
																							break 'b219;
																						}
																					}
																					'b231: {
																						v819 = v818;
																						v820 = and_r(v722, v819);
																						v821 = bic_r(v722, v819);
																						v822 = any(&v820);
																						if v822 {
																							v832 = bsl_r(v820, add_r(v667, splat(1u32 as u32)), v667);
																							v834 = add_r(v564, mul_r(splat(4u32 as u32), v667));
																							{ let i = words1(v834); stj_u32(v820, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v840 = v832;
																							break 'b231;
																						} else {
																							v840 = v667;
																							break 'b231;
																						}
																					}
																					v841 = any(&v821);
																					if v841 {
																						if v808 {
																							v846 = bsl_r(v821, add_r(v668, splat(1u32 as u32)), v668);
																							v848 = add_r(v564, mul_r(splat(4u32 as u32), v668));
																							{ let i = words1(v848); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v846, v669, v670, v671);
																							break 'b202;
																						} else {
																							if ((v683 == 3u32)) {
																								v856 = bsl_r(v821, add_r(v669, splat(1u32 as u32)), v669);
																								v858 = add_r(v566, mul_r(splat(4u32 as u32), v669));
																								{ let i = words1(v858); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v856, v670, v671);
																								break 'b202;
																							} else {
																								if ((v683 == 4u32)) {
																									v866 = bsl_r(v821, add_r(v670, splat(1u32 as u32)), v670);
																									v868 = add_r(v568, mul_r(splat(4u32 as u32), v670));
																									{ let i = words1(v868); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v866, v671);
																									break 'b202;
																								} else {
																									v874 = bsl_r(v821, add_r(v671, splat(1u32 as u32)), v671);
																									v876 = add_r(v570, mul_r(splat(4u32 as u32), v671));
																									{ let i = words1(v876); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v874);
																									break 'b202;
																								}
																							}
																						}
																					} else {
																						(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v671);
																						break 'b202;
																					}
																				}
																			}
																		}
																		'b216: {
																			v798 = any(&v722);
																			if v798 {
																				if ((0u32 < v681)) {
																					(v881, v882) = (splat(v682 as u32), 0u32);
																					'l222: loop {
																						v883 = add_r(v881, splat(8u32 as u32));
																						v886 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v722, v883), 1);
																						v891 = bsl_r(v722, add_r(v881, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v886)))), v881);
																						if v798 {
																							v901 = v882.wrapping_add(1u32);
																							if v798 {
																								if ((v901 < v681)) {
																									(v881, v882) = (v891, v901);
																									continue 'l222;
																								} else {
																									v893 = v891;
																									break 'b216;
																								}
																							} else {
																								v893 = v891;
																								break 'b216;
																							}
																						} else {
																							v893 = v891;
																							break 'b216;
																						}
																					}
																				} else {
																					v893 = splat(v682 as u32);
																					break 'b216;
																				}
																			} else {
																				v893 = splat(v682 as u32);
																				break 'b216;
																			}
																		}
																		'b230: {
																			v894 = (v683 < 4u32);
																			if v894 {
																				v909 = bsl_r(v722, splat(if v657 { u32::MAX } else { 0 }), splat(if v894 { u32::MAX } else { 0 }));
																				v912 = v909;
																				break 'b230;
																			} else {
																				v912 = splat(if v894 { u32::MAX } else { 0 });
																				break 'b230;
																			}
																		}
																		'b242: {
																			v913 = v912;
																			v914 = bic_r(v722, v913);
																			v915 = any(&v914);
																			if v915 {
																				'b247: {
																					v917 = (v683 >= 4u32);
																					if v917 {
																						'b252: {
																							v925 = ibe095c1d5ab51984(cx, fp.wrapping_add(47616), v914, v151, v677);
																							v929 = (((v151.wrapping_add(((v925.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v931 = ((v929 & 234881024u32)).wrapping_shr(25u32 as u32);
																							v935 = (((v151.wrapping_add(((v677.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v936 = (v935 == 3u32);
																							if v936 {
																								v946 = splat(if v936 { u32::MAX } else { 0 });
																								break 'b252;
																							} else {
																								v944 = bsl_r(v914, splat(if ((v931 == 3u32)) { u32::MAX } else { 0 }), splat(if v936 { u32::MAX } else { 0 }));
																								v946 = v944;
																								break 'b252;
																							}
																						}
																						v949 = bsl_r(v914, orr_r(v946, splat(if ((v931 == 4u32)) { u32::MAX } else { 0 })), splat(if v917 { u32::MAX } else { 0 }));
																						v939 = v949;
																						break 'b247;
																					} else {
																						v939 = splat(if v917 { u32::MAX } else { 0 });
																						break 'b247;
																					}
																				}
																				v940 = bsl_r(v914, v939, v912);
																				v920 = v940;
																				break 'b242;
																			} else {
																				v920 = v912;
																				break 'b242;
																			}
																		}
																		v921 = v920;
																		v922 = and_r(v722, v921);
																		v923 = any(&v922);
																		if v923 {
																			v951 = add_r(v893, splat(12u32 as u32));
																			v953 = add64(splat64(v151 as u64), cat_w(v951, R([vdupq_n_u32(0); 1])));
																			v954 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v922, v951), 1);
																			{ let i = words1(v951); stj_u32(v922, orr_r(v954, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		} else {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		}
																	}
																} else {
																	(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																	break 'b174;
																}
															}
															v700 = bic_r(v660, v139);
															v701 = any(&v700);
															if v701 {
																v959 = v661.wrapping_add(1u32);
																if v701 {
																	if ((v959 < v597)) {
																		(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v700, v959, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		continue 'l147;
																	} else {
																		(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		break 'b119;
																	}
																} else {
																	(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																	break 'b119;
																}
															} else {
																(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																break 'b119;
															}
														}
													} else {
														(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														break 'b119;
													}
												} else {
													(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
													break 'b119;
												}
											} else {
												(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
												break 'b119;
											}
										}
									}
									v633 = bic_r(v573, v139);
									v634 = any(&v633);
									if v634 {
										v967 = v574.wrapping_add(1u32);
										if v634 {
											if ((v967 < v152)) {
												(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v633, v967, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
												continue 'l102;
											} else {
												(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
												break 'b93;
											}
										} else {
											(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
											break 'b93;
										}
									} else {
										(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
										break 'b93;
									}
								}
							} else {
								(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v611 = bic_r(v420, v139);
					v612 = any(&v611);
					if v612 {
						'b122: {
							v975 = v151.wrapping_add(508u64);
							v976 = i270ee362e3a28337(cx, fp.wrapping_add(46080), v611, v151, v152);
							(((v975 as u64)) as *mut u32).write_unaligned((words1(v976)[last(&v611)] as u32));
							(((v151.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v611)] as u32));
							(((v151.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v605)[last(&v611)] as u32));
							(((v151.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v413)[last(&v611)] as u32));
							(((v155 as u64)) as *mut u32).write_unaligned(v156);
							(((v151.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v611)] as u32));
							(((v151.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words1(v562)[last(&v611)] as u32));
							(((v151.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v611)] as u32));
							(((v151.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words1(v564)[last(&v611)] as u32));
							(((v151.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words1(v416)[last(&v611)] as u32));
							(((v151.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words1(v566)[last(&v611)] as u32));
							(((v151.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v611)] as u32));
							(((v151.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v611)] as u32));
							(((v151.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words1(v607)[last(&v611)] as u32));
							v1003 = v151.wrapping_add(576u64);
							(((v1003 as u64)) as *mut u32).write_unaligned((words1(add_r(v417, v419))[last(&v611)] as u32));
							(((v151.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words1(v568)[last(&v611)] as u32));
							v1009 = cne_r(v608, splat(0u32 as u32));
							v1010 = and_r(v611, v1009);
							v1011 = any(&v1010);
							if v1011 {
								(((v151.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v608)[last(&v1010)] as u32));
								(((v151.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words1(v609)[last(&v1010)] as i32));
								(((v151.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v1010)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1022 = v116.wrapping_add(412u64);
						v1024 = (((v151.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1022 as u64)) as *mut u32).write_unaligned(v1024.wrapping_sub(320u32));
						v1028 = cne_r(v604, splat(0u32 as u32));
						v1029 = and_r(v611, v1028);
						v1030 = any(&v1029);
						if v1030 {
							(((v117 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v608))[last(&v1029)] as u32));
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
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67016c8e0487b191(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = id338a49a2485fb8e(cx, fp.wrapping_add(2560), v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = ib5536bfa9a4a0922(cx, fp.wrapping_add(2560), v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = id338a49a2485fb8e(cx, fp.wrapping_add(2560), v5, a0, 0u32);
			v18 = ib5536bfa9a4a0922(cx, fp.wrapping_add(2560), v5, v17, a1);
			v20 = i7317a5c2170617c4(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i7317a5c2170617c4(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(72u64), a1);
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

/// `rg_read`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6702c817b647cea9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v187: R<1>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = (l64(a3)[first(&v3) & 15] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v3, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a4)[first(&v3) & 15] as u64);
		v32 = eq64(a4, splat64(v30 as u64));
		v33 = bic_r(v3, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v40 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v41 = ceq_r(v40, splat(4294967295u32 as u32));
				v42 = v41;
				v43 = bic_r(v3, v42);
				v46 = lda_u32_o(add64(a0, cat_w(a2, R([vdupq_n_u32(0); 1]))), v43);
				v48 = orr_r(v41, cne_r(v46, splat(5u32 as u32)));
				v49 = v48;
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					v60 = lda_u32_o(add64(a0, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v50);
					v61 = and_r(v60, splat(255u32 as u32));
					v62 = cge_r(v61, splat(2u32 as u32));
					v66 = bsl_r(v50, ceq_r(and_r(v62, cle_r(v61, splat(5u32 as u32))), R([vdupq_n_u32(0); 1])), v48);
					v69 = v66;
					break 'b6;
				} else {
					v69 = v48;
					break 'b6;
				}
			}
			v70 = v69;
			v71 = and_r(v3, v70);
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				v75 = add_r(a2, splat(32u32 as u32));
				v76 = add_r(v75, splat(16u32 as u32));
				v79 = lda_u32_o(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 1]))), v72);
				v80 = ceq_r(v79, splat(2u32 as u32));
				v81 = v80;
				v82 = and_r(v72, v81);
				v86 = lda_u32_o(add64(a0, cat_w(add_r(v75, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
				v89 = and_r(v80, ceq_r(and_r(v86, splat(255u32 as u32)), v40));
				v90 = and_r(v89, splat(1));
				v93 = lda_u32_o(add64(a0, cat_w(v76, R([vdupq_n_u32(0); 1]))), v72);
				v94 = ceq_r(v93, splat(2u32 as u32));
				v95 = v94;
				v96 = and_r(v72, v95);
				v100 = lda_u32_o(add64(a0, cat_w(add_r(v76, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
				v106 = ceq_r(v90, and_r(and_r(v94, ceq_r(and_r(v100, splat(255u32 as u32)), v40)), splat(1)));
				v107 = and_r(v72, v106);
				v108 = orr_r(v71, v107);
				v109 = bic_r(v72, v108);
				v110 = any(&v109);
				if v110 {
					v113 = v89;
					v114 = bic_r(v109, v113);
					v115 = bsl_r(v114, v76, v75);
					v116 = bsl_r(v114, v75, v76);
					v119 = lda_u32_o(add64(a0, cat_w(v116, R([vdupq_n_u32(0); 1]))), v109);
					v120 = ceq_r(v119, splat(4u32 as u32));
					v122 = orr_r(v120, ceq_r(v119, splat(5u32 as u32)));
					v123 = v122;
					v124 = bic_r(v109, v123);
					v125 = ceq_r(v119, splat(2u32 as u32));
					v126 = v125;
					v127 = and_r(v124, v126);
					v131 = lda_u32_o(add64(a0, cat_w(add_r(v116, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v127);
					v135 = orr_r(v122, and_r(v125, cne_r(and_r(v131, splat(255u32 as u32)), v40)));
					v139 = lda_u32_o(add64(a0, cat_w(add_r(v115, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v109);
					v141 = and_r(R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
					v142 = ceq_r(v135, R([vdupq_n_u32(0); 1]));
					v143 = v142;
					v144 = bic_r(v109, v143);
					v148 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v144);
					v151 = orr_r(v142, cge_r(v141, v148));
					v152 = and_r(v109, v151);
					v153 = orr_r(v108, v152);
					v154 = bic_r(v109, v153);
					v155 = any(&v154);
					if v155 {
						v164 = lda_u32_o(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v141)))), R([vdupq_n_u32(0); 1]))), v154);
						v165 = cne_r(v164, splat(1u32 as u32));
						v166 = v165;
						v167 = bic_r(v154, v166);
						v171 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v167);
						v176 = orr_r(v165, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v141.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
						v177 = and_r(v154, v176);
						v178 = orr_r(v153, v177);
						v179 = bic_r(v154, v178);
						v180 = any(&v179);
						if v180 {
							v183 = bic_r(v179, v113);
							sta_u32_o(a3, v179, bsl_r(v183, splat(1u32 as u32), splat(0u32 as u32)));
							sta_u32_o(a4, v179, v141);
							v187 = bsl_r(v179, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
							v55 = v187;
							break 'b5;
						} else {
							v55 = splat(if false { u32::MAX } else { 0 });
							break 'b5;
						}
					} else {
						v55 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v55 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = idf33a96f74d55d38(cx, fp.wrapping_add(0), v3, v21, a1, a2, v25, v30);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6706a8d0c988bf7b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = ie376d6404b5ebb6a(cx, fp.wrapping_add(0), v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i674b0cbf98a31d8b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i677abe5a5e111a20(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v102: R<1>;
	'b5: {
		v3 = k;
		v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
		v18 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
		v22 = lda_u32_o(add64(v18, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v23 = ic9a7e615e60473cf(cx, fp.wrapping_add(35328), v3, v16, v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(192u64 as u64));
			v31 = lda_u64(v30, v27);
			v32 = lda_u64(v30, v27);
			v34 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
			v36 = lda_u32_o(add64(v32, splat64(324u64 as u64)), v27);
			v43 = lda_u32_o(add64(v31, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v36, v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v27);
			v45 = ic785879c317d4675(cx, fp.wrapping_add(35328), v27, a0, v23, splat(a2 as u32), v43);
			v47 = ceq_r(v45, splat(4294967295u32 as u32));
			v48 = and_r(v27, v47);
			v49 = orr_r(v26, v48);
			v50 = bic_r(v27, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v56 = fla((fp as u64).wrapping_add(10240), 376);
					v57 = fla((fp as u64).wrapping_add(22272), 376);
					v58 = (l64(a0)[first(&v50) & 15] as u64);
					v60 = eq64(a0, splat64(v58 as u64));
					v61 = bic_r(v50, v60);
					v62 = any(&v61);
					if v62 {
						i69ae11f568d4b93e(cx, fp.wrapping_add(35328), v50, a0, a1, v23, v45);
						v66 = fla((fp as u64).wrapping_add(70656), 376);
						cpyb((fp as u64).wrapping_add(22272), (fp as u64).wrapping_add(70656), &v50, 376);
						break 'b8;
					} else {
						i644ee6476f25eafc(cx, fp.wrapping_add(35328), v50, v58, a1, v23, v45);
						v70 = fla((fp as u64).wrapping_add(70656), 376);
						cpyb((fp as u64).wrapping_add(22272), (fp as u64).wrapping_add(70656), &v50, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22272), &v50, 376);
				v74 = i7b7078f9a340ac42(cx, fp.wrapping_add(35328), v50, v56);
				(v76, v77, v78, v79) = (v50, v74, splat(if false { u32::MAX } else { 0 }), v49);
				'l9: loop {
					'b14: {
						v80 = any(&v76);
						if v80 {
							v88 = cne_r(v77, splat(4294967295u32 as u32));
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v93 = i7471e52a077bc8e3(cx, fp.wrapping_add(35328), v89, a0, a1, v23, v45, v77);
								v94 = v93;
								v95 = and_r(v89, v94);
								v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v78);
								v97 = orr_r(v79, v95);
								v98 = bic_r(v89, v97);
								v99 = any(&v98);
								if v99 {
									v102 = i7b7078f9a340ac42(cx, fp.wrapping_add(35328), v98, v56);
									(v76, v77, v78, v79) = (v98, v102, v96, v97);
									continue 'l9;
								} else {
									(v82, v83) = (v97, v96);
									break 'b14;
								}
							} else {
								(v82, v83) = (v79, v78);
								break 'b14;
							}
						} else {
							(v82, v83) = (v79, v78);
							break 'b14;
						}
					}
					v84 = bic_r(v50, v82);
					v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v83);
					v54 = v85;
					break 'b5;
				}
			} else {
				v54 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v54;
}

/// `made_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67b5f82972da0a2b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v43: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	'b3: {
		v3 = k;
		v14 = 384u32.wrapping_add(16u32.wrapping_mul(a2));
		v18 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v14.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v43 = false;
			break 'b3;
		} else {
			v26 = 328u32.wrapping_add(v18);
			v27 = v26.wrapping_add(v22);
			v28 = (fp as u64).wrapping_add(3840);
			core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
			(((v28 as u64)) as *mut u64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(3848);
			(((v31 as u64)) as *mut u32).write_unaligned(v26);
			v33 = (fp as u64).wrapping_add(3852);
			(((v33 as u64)) as *mut u32).write_unaligned(v27);
			v35 = (fp as u64).wrapping_add(3856);
			(((v35 as u64)) as *mut u8).write_unaligned((false as u8));
			v37 = (fp as u64).wrapping_add(4608);
			core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 24);
			v39 = (fp as u64).wrapping_add(1792);
			core::ptr::copy((v37 as u64) as *const u8, (v39 as u64) as *mut u8, 24);
			core::ptr::copy((v39 as u64) as *const u8, (a3 as u64) as *mut u8, 24);
			v43 = true;
			break 'b3;
		}
	}
	return v43;
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67cea3e5551e88d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v19 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
		v20 = add64(a0, splat64(176u64 as u64));
		v21 = lda_u64(v20, v1);
		v22 = cat_w(v19, R([vdupq_n_u32(0); 1]));
		v24 = lda_u32_o(add64(v21, v22), v1);
		v26 = ceq_r(v24, splat(1u32 as u32));
		v27 = and_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = ic8372838634e7b48(cx, fp.wrapping_add(10752), v27, a0, a2);
			v31 = cne_r(v30, splat(4294967295u32 as u32));
			(v34, v35) = (v27, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat(if v11 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			v39 = ceq_r(v24, splat(2u32 as u32));
			v40 = v39;
			v41 = and_r(v36, v40);
			v42 = lda_u64(v20, v41);
			v46 = lda_u32_o(add64(v42, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v41);
			v47 = and_r(v46, splat(255u32 as u32));
			v49 = lda_u32(add64(a0, splat64(264u64 as u64)), v41);
			v52 = and_r(v39, ceq_r(v47, v49));
			v53 = and_r(v36, v52);
			v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v35);
			v55 = orr_r(v34, v53);
			v56 = bic_r(v36, v55);
			v57 = any(&v56);
			if v57 {
				v62 = lda_u64(v20, v56);
				v64 = lda_u32_o(add64(v62, v22), v56);
				v65 = ceq_r(v64, splat(2u32 as u32));
				v67 = orr_r(v65, ceq_r(v64, splat(4u32 as u32)));
				v70 = bsl_r(v56, orr_r(v67, ceq_r(v64, splat(5u32 as u32))), v54);
				v60 = v70;
				break 'b8;
			} else {
				v60 = v54;
				break 'b8;
			}
		} else {
			v60 = v35;
			break 'b8;
		}
	}
	return v60;
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e8775d5187b13e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	if704e7e5d2398133(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67ed50f91f2e557e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = ic50e7f0f5249c0bf(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = ia1e6ee440639b656(cx, fp.wrapping_add(2560), v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `k0_agg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67eefd6403f640cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: i64;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v222: R<2>;
	let mut v261: u64;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	'b3: {
		v1 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v35 = i2769afa610ef6c6e(cx, fp.wrapping_add(5632), v1, a0, a4, 34u32);
		v36 = i2769afa610ef6c6e(cx, fp.wrapping_add(5632), v1, a0, a4, 36u32);
		v37 = cne_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i599c423622d2a7b6(cx, fp.wrapping_add(6656), v39, a0, v36);
			v45 = bsl_r(v39, ceq_r(and_r(v42, splat(65535u32 as u32)), splat(35u32 as u32)), v37);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v37;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = bic_r(v1, v49);
		v51 = bsl_r(v50, v35, v36);
		v52 = bsl_r(v50, v36, v35);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			sta_u32(a5, v55, a4);
			(v61, v62) = (v55, 12u32);
			break 'b6;
		} else {
			(v61, v62) = (v11, v13);
			break 'b6;
		}
	}
	'b11: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b12: {
				v66 = i2769afa610ef6c6e(cx, fp.wrapping_add(5632), v63, a0, v51, 41u32);
				v67 = cne_r(v66, splat(4294967295u32 as u32));
				v68 = v67;
				v69 = bic_r(v63, v68);
				v70 = any(&v69);
				if v70 {
					v75 = i2769afa610ef6c6e(cx, fp.wrapping_add(5632), v69, a0, v51, 42u32);
					v77 = bsl_r(v69, cne_r(v75, splat(4294967295u32 as u32)), v67);
					v80 = v77;
					break 'b12;
				} else {
					v80 = v67;
					break 'b12;
				}
			}
			'b15: {
				v81 = v80;
				v82 = and_r(v63, v81);
				v83 = any(&v82);
				if v83 {
					sta_u32(a5, v82, v51);
					v86 = bsl_r(v82, splat(21u32 as u32), splat(v62 as u32));
					v87 = orr_r(v61, v82);
					(v90, v91) = (v87, v86);
					break 'b15;
				} else {
					(v90, v91) = (v61, splat(v62 as u32));
					break 'b15;
				}
			}
			v92 = bic_r(v63, v90);
			v93 = any(&v92);
			if v93 {
				'b20: {
					v95 = i2769afa610ef6c6e(cx, fp.wrapping_add(5632), v92, a0, v51, 35u32);
					v96 = add64(a0, splat64(176u64 as u64));
					v97 = lda_u64(v96, v92);
					v98 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v99 = sx64(a3);
					v100 = ((-1i64 as i32) as i64);
					v102 = lda_u64(add64(a0, splat64(248u64 as u64)), v92);
					v104 = ceq_r(v95, splat(4294967295u32 as u32));
					v105 = and_r(v92, v104);
					v106 = bic_r(v92, v104);
					v108 = lda_u64(add64(a0, splat64(256u64 as u64)), v105);
					v109 = any(&v106);
					if v109 {
						v112 = i761f548e48d738f9(cx, fp.wrapping_add(5632), v106, a0, v95);
						v113 = bsl_w(v106, v112, v108);
						v116 = v113;
						break 'b20;
					} else {
						v116 = v108;
						break 'b20;
					}
				}
				'b23: {
					ia11450fdb16c33c6(cx, fp.wrapping_add(5632), v92, a1, 1u32, v97, v98, v99, splat64(v100 as u64), v102, v116);
					v118 = i2769afa610ef6c6e(cx, fp.wrapping_add(5632), v92, a0, v51, 11u32);
					v120 = cne_r(v118, splat(4294967295u32 as u32));
					v121 = and_r(v92, v120);
					v122 = any(&v121);
					if v122 {
						v124 = lda_u64(v96, v121);
						ia11450fdb16c33c6(cx, fp.wrapping_add(5632), v121, a1, 2u32, v124, v98, v99, splat64(v100 as u64), splat64((0i64 as i64) as u64), cat_w(v118, R([vdupq_n_u32(0); 1])));
						v127 = i223ae642ee95cbdf(cx, fp.wrapping_add(5632), v121, a0, a1, v118, a5);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v121, v129);
						v131 = bsl_r(v130, v127, v91);
						v132 = orr_r(v90, v130);
						(v135, v136) = (v132, v131);
						break 'b23;
					} else {
						(v135, v136) = (v90, v91);
						break 'b23;
					}
				}
				v137 = bic_r(v92, v135);
				v138 = any(&v137);
				if v138 {
					v140 = lda_u64(v96, v137);
					ia11450fdb16c33c6(cx, fp.wrapping_add(5632), v137, a1, 2u32, v140, v98, v99, splat64(v100 as u64), splat64(v100 as u64), cat_w(v52, R([vdupq_n_u32(0); 1])));
					v143 = i223ae642ee95cbdf(cx, fp.wrapping_add(5632), v137, a0, a1, v52, a5);
					v145 = cne_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bsl_r(v146, v143, v136);
					v148 = orr_r(v135, v146);
					v149 = bic_r(v137, v148);
					v150 = any(&v149);
					if v150 {
						'b30: {
							v153 = i2769afa610ef6c6e(cx, fp.wrapping_add(5632), v149, a0, v51, 27u32);
							v155 = ceq_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v149, v155);
							v157 = any(&v156);
							if v157 {
								sta_u32(a5, v156, v51);
								v161 = bsl_r(v156, splat(22u32 as u32), v147);
								v162 = orr_r(v148, v156);
								(v165, v166) = (v162, v161);
								break 'b30;
							} else {
								(v165, v166) = (v148, v147);
								break 'b30;
							}
						}
						v167 = bic_r(v149, v165);
						v168 = any(&v167);
						if v168 {
							'b35: {
								v170 = i599c423622d2a7b6(cx, fp.wrapping_add(6656), v167, a0, v153);
								v173 = cne_r(and_r(v170, splat(65535u32 as u32)), splat(23u32 as u32));
								v174 = and_r(v167, v173);
								v175 = any(&v174);
								if v175 {
									sta_u32(a5, v174, v153);
									v179 = bsl_r(v174, splat(8u32 as u32), v166);
									v180 = orr_r(v165, v174);
									(v183, v184) = (v180, v179);
									break 'b35;
								} else {
									(v183, v184) = (v165, v166);
									break 'b35;
								}
							}
							v185 = bic_r(v167, v183);
							v186 = any(&v185);
							if v186 {
								v188 = add64(a0, splat64(8u64 as u64));
								v189 = lda_u64(v188, v185);
								v190 = add64(a0, splat64(40u64 as u64));
								v191 = lda_u64(v188, v185);
								v192 = i5ce808a534d5985e(cx, fp.wrapping_add(6656), v185, v189, v190, v191, v153);
								(v195, v196, v197, v198, v199) = (v185, v192, v183, splat((0i64 as i32) as u32), v184);
								'l38: loop {
									'b43: {
										v200 = any(&v195);
										if v200 {
											v208 = cne_r(v196, splat(4294967295u32 as u32));
											v209 = and_r(v195, v208);
											v210 = any(&v209);
											if v210 {
												'b48: {
													v213 = i8850ae88179e1e53(cx, fp.wrapping_add(5632), v209, a0, v196);
													v215 = ceq_r(v213, R([vdupq_n_u32(0); 1]));
													v216 = and_r(v209, v215);
													v217 = bic_r(v209, v216);
													v218 = bic_r(v217, v197);
													v219 = any(&v218);
													if v219 {
														v222 = fla((fp as u64).wrapping_add(4352), 4);
														v261 = (fp as u64).wrapping_add(4352);
														v223 = i036b511dee735cb3(cx, fp.wrapping_add(5632), v218, a0, a1, a2, a3, v198, v196, v261, a5);
														v225 = cne_r(v223, splat(4294967295u32 as u32));
														v226 = and_r(v218, v225);
														v227 = bsl_r(v226, v223, v199);
														v228 = orr_r(v197, v226);
														v229 = bic_r(v218, v228);
														v230 = any(&v229);
														if v230 {
															'b53: {
																v239 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(16 * r))));
																v241 = cne_r(v239, splat(4294967295u32 as u32));
																v242 = and_r(v229, v241);
																v243 = any(&v242);
																if v243 {
																	sta_u32(a5, v242, v196);
																	v247 = bsl_r(v242, splat(19u32 as u32), v227);
																	v248 = orr_r(v228, v242);
																	(v251, v252) = (v248, v247);
																	break 'b53;
																} else {
																	(v251, v252) = (v228, v227);
																	break 'b53;
																}
															}
															v253 = bic_r(v229, v216);
															v254 = bic_r(v253, v251);
															v256 = bsl_r(v254, add_r(v198, splat((1i64 as i32) as u32)), v198);
															(v233, v234, v235) = (v251, v256, v252);
															break 'b48;
														} else {
															(v233, v234, v235) = (v228, v198, v227);
															break 'b48;
														}
													} else {
														(v233, v234, v235) = (v197, v198, v199);
														break 'b48;
													}
												}
												v236 = bic_r(v209, v233);
												v237 = any(&v236);
												if v237 {
													v258 = i4505f19ac448306d(cx, fp.wrapping_add(5632), v236, a0, v153, v196);
													(v195, v196, v197, v198, v199) = (v236, v258, v233, v234, v235);
													continue 'l38;
												} else {
													(v202, v203) = (v233, v235);
													break 'b43;
												}
											} else {
												(v202, v203) = (v197, v199);
												break 'b43;
											}
										} else {
											(v202, v203) = (v197, v199);
											break 'b43;
										}
									}
									v204 = bic_r(v185, v202);
									v205 = bsl_r(v204, splat(4294967295u32 as u32), v203);
									v73 = v205;
									break 'b11;
								}
							} else {
								v73 = v184;
								break 'b11;
							}
						} else {
							v73 = v166;
							break 'b11;
						}
					} else {
						v73 = v147;
						break 'b11;
					}
				} else {
					v73 = v136;
					break 'b11;
				}
			} else {
				v73 = v91;
				break 'b11;
			}
		} else {
			v73 = splat(v62 as u32);
			break 'b11;
		}
	}
	return v73;
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68da9aad480e59d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>) {
	let mut v2: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	'b3: {
		v2 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a2.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v17 = fla((fp as u64).wrapping_add(7680), 80);
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((fp as u64).wrapping_add(10240), 80);
		v21 = (l64(a0)[first(&v2) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i9ed97bdfbfe94ba1(cx, fp.wrapping_add(18944), v2, a0, v19);
			v28 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			ic8c7ad680ec71fcd(cx, fp.wrapping_add(18944), v2, v21, v19);
			v32 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v2, 80);
	v37 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v45, v46, v47, v48, v49, v50, v51, v52) = (v2, v41, v39, a1, 0u32, v37, v8, v43);
	'l4: loop {
		'b9: {
			v53 = sub_r(v46, v47);
			v54 = ieb6d156634dc6044(cx, fp.wrapping_add(18944), v45, v17);
			v55 = add_r(v53, v54);
			v56 = clt_r(v48, v55);
			v57 = v56;
			v58 = bic_r(v45, v57);
			v59 = v49.wrapping_add(1u32);
			v61 = lda_u32(add64(a0, splat64(204u64 as u64)), v58);
			v64 = orr_r(v56, ceq_r(splat(v59 as u32), v61));
			v65 = and_r(v45, v64);
			v66 = any(&v65);
			if v66 {
				'b10: {
					sta_u8(a3, v65, and_r(cge_r(v48, v53), splat(1)));
					v70 = cne_r(lda_u8(a3, v65), R([vdupq_n_u32(0); 1]));
					v71 = v70;
					v72 = and_r(v65, v71);
					v73 = bic_r(v65, v71);
					v74 = any(&v72);
					if v74 {
						v82 = lda_u32(add64(v50, splat64(8u64 as u64)), v72);
						v85 = i7dee85b540141b25(cx, fp.wrapping_add(20480), v72, v50, 0u32, sub_r(add_r(v82, v48), v53), splat(1u32 as u32), 0u64);
						v87 = lo::<1, 2>(v85);
						v90 = v87;
						break 'b10;
					} else {
						v90 = splat(v16 as u32);
						break 'b10;
					}
				}
				{ let v = bsl_r(v73, add_r(v47, v48), v90); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v94 = fla((fp as u64).wrapping_add(16384), 80);
				cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(7680), &v65, 80);
				v96 = orr_r(v51, v65);
				v77 = v96;
				break 'b9;
			} else {
				v77 = v51;
				break 'b9;
			}
		}
		'b15: {
			v78 = bic_r(v45, v77);
			v79 = any(&v78);
			if v79 {
				'b16: {
					v99 = bsl_r(v78, sub_r(v48, v55), v48);
					v100 = fla((fp as u64).wrapping_add(13568), 80);
					v101 = (l64(a0)[first(&v78) & 15] as u64);
					v103 = eq64(a0, splat64(v101 as u64));
					v104 = bic_r(v78, v103);
					v105 = any(&v104);
					if v105 {
						i9ed97bdfbfe94ba1(cx, fp.wrapping_add(18944), v78, a0, v52);
						v115 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					} else {
						ic8c7ad680ec71fcd(cx, fp.wrapping_add(18944), v78, v101, v52);
						v119 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					}
				}
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(13568), &v78, 80);
				v124 = ld_u64(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v130 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v131 = bsl_w(v78, v124, v50);
				v132 = bsl_r(v78, v126, v47);
				v133 = bsl_r(v78, v128, v46);
				v134 = bsl_r(v78, v130, v52);
				(v108, v109, v110, v111, v112) = (v133, v132, v99, v131, v134);
				break 'b15;
			} else {
				(v108, v109, v110, v111, v112) = (v46, v47, v48, v50, v52);
				break 'b15;
			}
		}
		if v79 {
			if v79 {
				(v45, v46, v47, v48, v49, v50, v51, v52) = (v78, v108, v109, v110, v59, v111, v77, v112);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i690f5e3bb68405e0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 15] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 15] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = i9ab03217bb46ec21(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = i9ab03217bb46ec21(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = idba4051999cc504b(cx, fp.wrapping_add(0), v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

