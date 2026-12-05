//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ca9feb589a58896(cx: Cx) {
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
	i973cde1e793836f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cabc016beafb3c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v132: R<1>;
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
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v127 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i5179ae4391c2d5a4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v127, v139, a30, a31, a27, v77);
			iae8edba0e9130e49(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v127, v140, a30, a31, a28);
			return ;
		}
	}
}

/// `src_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cb67466597e9dc6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v73: u32;
	let mut v84: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: bool;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v97: u64;
	let mut v129: u32;
	v6 = k;
	v18 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v18 as u64) as *mut u8, 176);
	v20 = (cx.fp as u64).wrapping_add(6584);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v22);
	(((v20 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(432u64));
	if a3 {
		'b7: {
			v27 = (cx.fp as u64).wrapping_add(6576);
			v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v29);
			(((v27 as u64)) as *mut u64).write_unaligned(v30);
			v32 = (cx.fp as u64).wrapping_add(6592);
			v33 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v32 as u64)) as *mut u64).write_unaligned(v33.wrapping_add(344u64));
			v36 = (cx.fp as u64).wrapping_add(6608);
			v37 = (((a2 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(v37);
			v39 = (cx.fp as u64).wrapping_add(6612);
			v40 = (((v27 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v40.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v73 = v42;
				break 'b7;
			} else {
				v73 = v44;
				break 'b7;
			}
		}
		(((v39 as u64)) as *mut u32).write_unaligned(v73);
		v75 = (cx.fp as u64).wrapping_add(6600);
		(((v75 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v77 = (cx.fp as u64).wrapping_add(6604);
		(((v77 as u64)) as *mut u32).write_unaligned(0u32);
		v79 = (cx.fp as u64).wrapping_add(19968);
		core::ptr::copy((v18 as u64) as *const u8, (v79 as u64) as *mut u8, 216);
		return ;
	} else {
		'b8: {
			v47 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (cx.fp as u64).wrapping_add(6576);
			(((v49 as u64)) as *mut u64).write_unaligned(0u64);
			v51 = (cx.fp as u64).wrapping_add(6600);
			v52 = (((v47 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v52);
			v54 = (cx.fp as u64).wrapping_add(6604);
			v55 = (cx.fp as u64).wrapping_add(13316);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			(((v54 as u64)) as *mut u32).write_unaligned(v56);
			v58 = (cx.fp as u64).wrapping_add(6608);
			v59 = (cx.fp as u64).wrapping_add(13320);
			v60 = (((v59 as u64)) as *const u32).read_unaligned();
			(((v58 as u64)) as *mut u32).write_unaligned(v60);
			v62 = (cx.fp as u64).wrapping_add(6592);
			v63 = (((v47 as u64)) as *const u32).read_unaligned();
			v64 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v63);
			v65 = (((v47 as u64)) as *const u32).read_unaligned();
			v66 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v65);
			v68 = (((v66.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v68 == 810440018u32)) {
				v84 = 344u32;
				break 'b8;
			} else {
				v84 = 432u32;
				break 'b8;
			}
		}
		(((v62 as u64)) as *mut u64).write_unaligned(v64.wrapping_add(((v84 as u64))));
		v88 = (cx.fp as u64).wrapping_add(6612);
		(((v88 as u64)) as *mut u32).write_unaligned(0u32);
		v90 = (((v47 as u64)) as *const u32).read_unaligned();
		(v92, v93, v94) = (v6, 0u32, v90);
		'l9: loop {
			'b14: {
				v95 = any(&v92);
				if v95 {
					v100 = (((v55 as u64)) as *const u32).read_unaligned();
					v102 = splat(if ((v93 < v100)) { u32::MAX } else { 0 });
					v103 = and_r(v92, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (cx.fp as u64).wrapping_add(14592);
						v108 = (cx.fp as u64).wrapping_add(17152);
						ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, a0, splat(v94 as u32));
						v110 = fla((cx.fp as u64).wrapping_add(35840), 80);
						{ let f = at((cx.fp as u64).wrapping_add(35840), iota(0), 80); core::ptr::copy(f[first(&v103) & 7] as *const u8, (v108 as u64) as *mut u8, 80); }
						core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 80);
						v113 = (cx.fp as u64).wrapping_add(14640);
						v114 = (((v113 as u64)) as *const u32).read_unaligned();
						v115 = (cx.fp as u64).wrapping_add(14636);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = v114.wrapping_sub(v116);
						v118 = ic95f4a92d04dfbd1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, v107);
						v119 = v117.wrapping_add(v118);
						v120 = (((v88 as u64)) as *const u32).read_unaligned();
						(((v88 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(v119));
						v123 = (cx.fp as u64).wrapping_add(14644);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v125 = if any(&v103) { v124 } else { v94 };
						if v104 {
							v129 = if any(&v103) { v93.wrapping_add(1u32) } else { v93 };
							(v92, v93, v94) = (v103, v129, v125);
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
			v97 = (cx.fp as u64).wrapping_add(19968);
			core::ptr::copy((v18 as u64) as *const u8, (v97 as u64) as *mut u8, 216);
			return ;
		}
	}
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cded442d47745c0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a5)[first(&v1) & 7] as u64);
		v21 = eq64(a5, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				if a3 {
					v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v36 = v32;
					break 'b6;
				} else {
					v34 = lda_u32(a1, v1);
					v36 = v34;
					break 'b6;
				}
			}
			'b9: {
				if a3 {
					v38 = lda_u32(a1, v1);
					v43 = v38;
					break 'b9;
				} else {
					v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v43 = v41;
					break 'b9;
				}
			}
			'b12: {
				v44 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v36, a4);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v46 = v45;
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					v50 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, v43, a4);
					v51 = bsl_r(v47, v50, v45);
					v54 = v51;
					break 'b12;
				} else {
					v54 = v45;
					break 'b12;
				}
			}
			v55 = v54;
			v56 = and_r(v1, v55);
			v57 = bic_r(v1, v56);
			v58 = any(&v57);
			if v58 {
				'b17: {
					v60 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v57, a0, v36, a4);
					v61 = fla((cx.fp as u64).wrapping_add(14592), 80);
					v62 = (l64(a0)[first(&v57) & 7] as u64);
					v64 = eq64(a0, splat64(v62 as u64));
					v65 = bic_r(v57, v64);
					v66 = any(&v65);
					if v66 {
						if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v57, a0, v60);
						v70 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v57, 80);
						break 'b17;
					} else {
						ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v57, v62, v60);
						v74 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v57, 80);
						break 'b17;
					}
				}
				'b20: {
					v77 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v57, v61, a4, splat(a2 as u32));
					sta_u64(a5, v57, v77);
					v79 = lda_u64(a5, v57);
					v80 = fla((cx.fp as u64).wrapping_add(21760), 368);
					v81 = fla((cx.fp as u64).wrapping_add(33536), 368);
					if v66 {
						i9c3bcbeaf90ec75c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v57, a0, v43, a2, v79);
						v84 = fla((cx.fp as u64).wrapping_add(76288), 368);
						cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(76288), &v57, 368);
						break 'b20;
					} else {
						i2d40c37611d69758(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v57, v62, v43, a2, v79);
						v88 = fla((cx.fp as u64).wrapping_add(76288), 368);
						cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(76288), &v57, 368);
						break 'b20;
					}
				}
				'b25: {
					cpyb((cx.fp as u64).wrapping_add(21760), (cx.fp as u64).wrapping_add(33536), &v57, 368);
					v92 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v57, v80);
					v94 = ceq_r(cne_r(v92, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
					v95 = v94;
					v96 = and_r(v57, v95);
					v97 = any(&v96);
					if v97 {
						'b26: {
							v99 = lda_u64(a5, v96);
							v100 = fla((cx.fp as u64).wrapping_add(14592), 368);
							v101 = fla((cx.fp as u64).wrapping_add(26368), 368);
							v102 = (l64(a0)[first(&v96) & 7] as u64);
							v104 = eq64(a0, splat64(v102 as u64));
							v105 = bic_r(v96, v104);
							v106 = any(&v105);
							if v106 {
								i9c3bcbeaf90ec75c(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v96, a0, v36, a2, v99);
								v113 = fla((cx.fp as u64).wrapping_add(69120), 368);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(69120), &v96, 368);
								break 'b26;
							} else {
								i2d40c37611d69758(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v96, v102, v36, a2, v99);
								v117 = fla((cx.fp as u64).wrapping_add(69120), 368);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(69120), &v96, 368);
								break 'b26;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26368), &v96, 368);
						v121 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v96, v100);
						v123 = bsl_r(v96, ceq_r(v121, a4), v94);
						v109 = v123;
						break 'b25;
					} else {
						v109 = v94;
						break 'b25;
					}
				}
				v110 = bsl_r(v57, v109, splat(if false { u32::MAX } else { 0 }));
				v29 = v110;
				break 'b5;
			} else {
				v29 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v27 = i39672b7934b89a5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, a2, a3, a4, v19);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d07f26276bcbd27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v43: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v99: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v45: R<1>;
	let mut v105: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v94: R<1>;
	let mut v119: u64;
	let mut v120: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v132: bool;
	let mut v90: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v134: R<1>;
	let mut v183: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v177: R<1>;
	let mut v206: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v173: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v224: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v226: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	(v21, v22, v23, v24) = (v3, splat(0u32 as u32), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v25 = any(&v21);
			if v25 {
				v33 = clt_r(v22, a5);
				v34 = and_r(v21, v33);
				v35 = any(&v34);
				if v35 {
					(v40, v41, v42) = (v34, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b16: {
							v43 = any(&v40);
							if v43 {
								v55 = clt_r(v41, splat(4u32 as u32));
								v56 = and_r(v40, v55);
								v57 = any(&v56);
								if v57 {
									'b26: {
										v60 = v42;
										v61 = and_r(v56, v60);
										v62 = any(&v61);
										if v62 {
											v66 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v22));
											v67 = mul_r(splat(8u32 as u32), v41);
											v68 = add_r(v66, v67);
											v71 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v68), 1);
											v72 = v71;
											v75 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v67);
											v78 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v75), 1);
											v81 = bsl_r(v61, eq64(v72, v78), v42);
											v84 = v81;
											break 'b26;
										} else {
											v84 = v42;
											break 'b26;
										}
									}
									v85 = bsl_r(v56, v84, v42);
									v86 = bic_r(v56, v23);
									v87 = any(&v86);
									if v87 {
										v90 = bsl_r(v86, add_r(v41, splat(1u32 as u32)), v41);
										(v40, v41, v42) = (v86, v90, v85);
										continue 'l7;
									} else {
										v45 = v85;
										break 'b16;
									}
								} else {
									v45 = v42;
									break 'b16;
								}
							} else {
								v45 = v42;
								break 'b16;
							}
						}
						v46 = bic_r(v34, v23);
						v47 = v45;
						v48 = and_r(v46, v47);
						v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v24);
						v50 = orr_r(v23, v48);
						v51 = bic_r(v34, v50);
						v52 = any(&v51);
						if v52 {
							v94 = bsl_r(v51, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23, v24) = (v51, v94, v50, v49);
							continue 'l1;
						} else {
							(v27, v28) = (v50, v49);
							break 'b6;
						}
					}
				} else {
					(v27, v28) = (v23, v24);
					break 'b6;
				}
			} else {
				(v27, v28) = (v23, v24);
				break 'b6;
			}
		}
		'b13: {
			v29 = bic_r(v3, v27);
			v30 = any(&v29);
			if v30 {
				(v101, v102, v103, v104) = (v29, splat(0u32 as u32), v27, v28);
				'l12: loop {
					'b25: {
						v105 = any(&v101);
						if v105 {
							v113 = clt_r(v102, a3);
							v114 = and_r(v101, v113);
							v115 = any(&v114);
							if v115 {
								v119 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v120 = mul_r(splat(4u32 as u32), v102);
								v125 = ld_u32((0u64.wrapping_add((v119 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v114, v120), 1);
								v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v125.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v129, v130, v131) = (v114, splat(0u32 as u32), v126);
								'l27: loop {
									'b38: {
										v132 = any(&v129);
										if v132 {
											v144 = clt_r(v130, splat(4u32 as u32));
											v145 = and_r(v129, v144);
											v146 = any(&v145);
											if v146 {
												'b46: {
													v149 = v131;
													v150 = and_r(v145, v149);
													v151 = any(&v150);
													if v151 {
														v154 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, a2, v102, v130);
														v156 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v158 = add_r(v156, mul_r(splat(8u32 as u32), v130));
														v161 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v150, v158), 1);
														v164 = bsl_r(v150, eq64(v154, v161), v131);
														v167 = v164;
														break 'b46;
													} else {
														v167 = v131;
														break 'b46;
													}
												}
												v168 = bsl_r(v145, v167, v131);
												v169 = bic_r(v145, v103);
												v170 = any(&v169);
												if v170 {
													v173 = bsl_r(v169, add_r(v130, splat(1u32 as u32)), v130);
													(v129, v130, v131) = (v169, v173, v168);
													continue 'l27;
												} else {
													v134 = v168;
													break 'b38;
												}
											} else {
												v134 = v131;
												break 'b38;
											}
										} else {
											v134 = v131;
											break 'b38;
										}
									}
									v135 = bic_r(v114, v103);
									v136 = v134;
									v137 = and_r(v135, v136);
									v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v104);
									v139 = orr_r(v103, v137);
									v140 = bic_r(v114, v139);
									v141 = any(&v140);
									if v141 {
										v177 = bsl_r(v140, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103, v104) = (v140, v177, v139, v138);
										continue 'l12;
									} else {
										(v107, v108) = (v139, v138);
										break 'b25;
									}
								}
							} else {
								(v107, v108) = (v103, v104);
								break 'b25;
							}
						} else {
							(v107, v108) = (v103, v104);
							break 'b25;
						}
					}
					v109 = bic_r(v29, v107);
					v110 = any(&v109);
					if v110 {
						if ((a4 == 4294967295u32)) {
							v183 = bsl_r(v109, splat(if true { u32::MAX } else { 0 }), v108);
							v99 = v183;
							break 'b13;
						} else {
							if v110 {
								v186 = fla((cx.fp as u64).wrapping_add(6912), 368);
								v188 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v189 = add_r(v188, splat(0u32 as u32));
								v192 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v109, v189), 1);
								v193 = v192;
								v194 = fla((cx.fp as u64).wrapping_add(18688), 368);
								i2d40c37611d69758(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, a0, splat(a4 as u32), 0u32, v193);
								v196 = fla((cx.fp as u64).wrapping_add(61952), 368);
								cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(61952), &v109, 368);
								cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v109, 368);
								v199 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, v186);
								(v202, v203, v204, v205) = (v109, v199, v107, v108);
								'l45: loop {
									'b53: {
										v206 = any(&v202);
										if v206 {
											v214 = cne_r(v203, splat(4294967295u32 as u32));
											v215 = and_r(v202, v214);
											v216 = any(&v215);
											if v216 {
												(v221, v222, v223) = (v215, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l54: loop {
													'b59: {
														v224 = any(&v221);
														if v224 {
															v236 = clt_r(v222, splat(4u32 as u32));
															v237 = and_r(v221, v236);
															v238 = any(&v237);
															if v238 {
																'b64: {
																	v241 = v223;
																	v242 = and_r(v237, v241);
																	v243 = any(&v242);
																	if v243 {
																		v246 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v242, a0, splat(a4 as u32), v203);
																		v247 = fla((cx.fp as u64).wrapping_add(38144), 80);
																		ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v242, a0, v246);
																		v249 = fla((cx.fp as u64).wrapping_add(50176), 80);
																		cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(50176), &v242, 80);
																		v251 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v242, v247, v203, v222);
																		v253 = add_r(v188, mul_r(splat(8u32 as u32), v222));
																		v256 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v253), 1);
																		v259 = bsl_r(v242, eq64(v251, v256), v223);
																		v262 = v259;
																		break 'b64;
																	} else {
																		v262 = v223;
																		break 'b64;
																	}
																}
																v263 = bsl_r(v237, v262, v223);
																v264 = bic_r(v237, v204);
																v265 = any(&v264);
																if v265 {
																	v268 = bsl_r(v264, add_r(v222, splat(1u32 as u32)), v222);
																	(v221, v222, v223) = (v264, v268, v263);
																	continue 'l54;
																} else {
																	v226 = v263;
																	break 'b59;
																}
															} else {
																v226 = v223;
																break 'b59;
															}
														} else {
															v226 = v223;
															break 'b59;
														}
													}
													v227 = bic_r(v215, v204);
													v228 = v226;
													v229 = and_r(v227, v228);
													v230 = bsl_r(v229, splat(if false { u32::MAX } else { 0 }), v205);
													v231 = orr_r(v204, v229);
													v232 = bic_r(v215, v231);
													v233 = any(&v232);
													if v233 {
														v271 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, v186);
														v272 = bsl_r(v232, v271, v203);
														(v202, v203, v204, v205) = (v232, v272, v231, v230);
														continue 'l45;
													} else {
														(v208, v209) = (v231, v230);
														break 'b53;
													}
												}
											} else {
												(v208, v209) = (v204, v205);
												break 'b53;
											}
										} else {
											(v208, v209) = (v204, v205);
											break 'b53;
										}
									}
									v210 = bic_r(v109, v208);
									v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v209);
									v99 = v211;
									break 'b13;
								}
							} else {
								v99 = v108;
								break 'b13;
							}
						}
					} else {
						v99 = v108;
						break 'b13;
					}
				}
			} else {
				v99 = v28;
				break 'b13;
			}
		}
		return v99;
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d297a2aac06a622(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i999fe25e255a797b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d6a6dfb65a331af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: u32) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: u32;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v145: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v146: R<1>;
	let mut v198: bool;
	let mut v163: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v200: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v248: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v40 = ceq_r(v39, splat(6u32 as u32));
		v43 = orr_r(v40, ceq_r(v39, splat(8u32 as u32)));
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			if ((a11 != 0u64)) {
				i3c480c4b694b081b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v44, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v50, v51) = (v44, 1u32);
				break 'b5;
			} else {
				(v50, v51) = (v44, 1u32);
				break 'b5;
			}
		} else {
			(v50, v51) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v52 = bic_r(v6, v50);
		v53 = any(&v52);
		if v53 {
			'b11: {
				v58 = a7.wrapping_add(324u64);
				v59 = (((v58 as u64)) as *const u32).read_unaligned();
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v59 as u32), a8), splat(0u32 as u32))));
				v66 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v52, v63), 1);
				v68 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v70 = add_r(splat(v68 as u32), mul_r(splat(4u32 as u32), v66));
				v73 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v52, v70), 1);
				v74 = add_r(v73, splat(20u32 as u32));
				v77 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v52, v74), 1);
				v79 = cne_r(v77, splat(0u32 as u32));
				v80 = and_r(v52, v79);
				v81 = any(&v80);
				if v81 {
					v86 = fla((cx.fp as u64).wrapping_add(9984), 280);
					i51f09201331705d0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v80, a0, a1, a4, a7, a8, a6);
					v88 = fla((cx.fp as u64).wrapping_add(49664), 280);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(49664), &v80, 280);
					v90 = i7abf39211d7e044d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v80, v86, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v91 = bsl_r(v80, v90, splat(v51 as u32));
					v92 = orr_r(v50, v80);
					(v95, v96) = (v92, v91);
					break 'b11;
				} else {
					(v95, v96) = (v50, splat(v51 as u32));
					break 'b11;
				}
			}
			v97 = bic_r(v52, v95);
			v98 = any(&v97);
			if v98 {
				'b16: {
					v100 = (((v58 as u64)) as *const u32).read_unaligned();
					v104 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v100 as u32), a8), splat(1u32 as u32))));
					v107 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v97, v104), 1);
					v108 = fla((cx.fp as u64).wrapping_add(19200), 168);
					v109 = fla((cx.fp as u64).wrapping_add(24576), 168);
					iffc6f87b56f1564f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v97, a0, a2, v107, a3);
					v111 = fla((cx.fp as u64).wrapping_add(44032), 168);
					cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44032), &v97, 168);
					cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(24576), &v97, 168);
					v117 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v107), splat(0u32 as u32))));
					v120 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v97, v117), 1);
					v121 = v120;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v98 {
								'b30: {
									if ((a10 == 3u32)) {
										v181 = ie0840d0a53903a63(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v97, splat64(a1 as u64), v108, v121, splat64(a7 as u64), a8, a9);
										v182 = lo::<1, 2>(v181);
										v184 = lo::<1, 2>(shr64(v181, (32u64 as u32) % 64));
										v185 = i9f66492f9956768c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v97, v108, v184, v182);
										(v194, v195, v196, v197) = (v97, v185, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v198 = any(&v194);
												if v198 {
													v203 = cne_r(v195, splat(4294967295u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														v208 = ib90e3b90a71c58f7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v204, splat64(a1 as u64), v108, v121, splat64(a7 as u64), a8, a9, v195);
														v209 = v208;
														v210 = and_r(v204, v209);
														v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v196);
														v212 = orr_r(v197, v210);
														v213 = bic_r(v204, v212);
														v214 = bic_r(v213, v95);
														v215 = any(&v214);
														if v215 {
															v218 = i67fd903c765c897a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v214, v108, v184, v182, v195);
															v219 = bsl_r(v214, v218, v195);
															(v194, v195, v196, v197) = (v214, v219, v211, v212);
															continue 'l29;
														} else {
															v200 = v211;
															break 'b42;
														}
													} else {
														v200 = v196;
														break 'b42;
													}
												} else {
													v200 = v196;
													break 'b42;
												}
											}
											if v98 {
												v222 = and_r(v200, splat(1));
												v223 = add_r(a9, splat(12u32 as u32));
												v226 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v97, v223), 1);
												v232 = cne_r(v222, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v226.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v233 = bic_r(v97, v232);
												v234 = bsl_r(v233, splat(0u32 as u32), splat(1u32 as u32));
												v192 = v234;
												break 'b30;
											} else {
												v192 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v187 = i857b69d9530c25d3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v97, splat64(a1 as u64), v108, v121, splat64(a7 as u64), a8, a9);
										v188 = v187;
										v189 = bic_r(v97, v188);
										v190 = bsl_r(v189, splat(0u32 as u32), splat(1u32 as u32));
										v192 = v190;
										break 'b30;
									}
								}
								if v98 {
									'b52: {
										v237 = ceq_r(v192, splat(1u32 as u32));
										v240 = and_r(v237, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v241 = and_r(v97, v240);
										v242 = any(&v241);
										if v242 {
											i3c480c4b694b081b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v241, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v248 = bsl_r(v97, v192, v96);
									v84 = v248;
									break 'b10;
								} else {
									v84 = v96;
									break 'b10;
								}
							} else {
								v84 = v96;
								break 'b10;
							}
						}
					}
				}
				v125 = add_r(a9, splat(24u32 as u32));
				v128 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v97, v125), 1);
				v129 = ie0840d0a53903a63(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v97, splat64(a1 as u64), v108, v121, splat64(a7 as u64), a8, a9);
				v130 = lo::<1, 2>(v129);
				v132 = lo::<1, 2>(shr64(v129, (32u64 as u32) % 64));
				v133 = i9f66492f9956768c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v97, v108, v132, v130);
				(v140, v141, v142) = (v97, v133, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v143 = any(&v140);
						if v143 {
							v149 = cne_r(v141, splat(4294967295u32 as u32));
							v150 = and_r(v140, v149);
							v151 = any(&v150);
							if v151 {
								'b39: {
									v154 = ib90e3b90a71c58f7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, splat64(a1 as u64), v108, v121, splat64(a7 as u64), a8, a9, v141);
									v155 = v154;
									v156 = and_r(v150, v155);
									v157 = any(&v156);
									if v157 {
										'b45: {
											if ((a11 != 0u64)) {
												i351e7bca22f26148(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v156, a7, a8, a11, add_r(splat(a12 as u32), v142), (1i64 as i32), v128, v141);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v172 = bsl_r(v156, add_r(v142, splat(1u32 as u32)), v142);
										v163 = v172;
										break 'b39;
									} else {
										v163 = v142;
										break 'b39;
									}
								}
								v164 = bic_r(v150, v95);
								v165 = any(&v164);
								if v165 {
									v174 = i67fd903c765c897a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v164, v108, v132, v130, v141);
									v175 = bsl_r(v164, v174, v141);
									(v140, v141, v142) = (v164, v175, v163);
									continue 'l19;
								} else {
									v145 = v163;
									break 'b28;
								}
							} else {
								v145 = v142;
								break 'b28;
							}
						} else {
							v145 = v142;
							break 'b28;
						}
					}
					v146 = bsl_r(v97, v145, v96);
					v84 = v146;
					break 'b10;
				}
			} else {
				v84 = v96;
				break 'b10;
			}
		} else {
			v84 = splat(v51 as u32);
			break 'b10;
		}
	}
	return v84;
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dbf154a28af6838(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v311: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v180: u64;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v174: i64;
	let mut v177: u64;
	let mut v178: bool;
	let mut v183: i64;
	let mut v186: i32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v320: R<1>;
	let mut v322: u32;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v335: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v196: u32;
	let mut v208: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v210: R<1>;
	let mut v349: u32;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v254: R<1>;
	let mut v361: R<1>;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v262: bool;
	let mut v247: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v280: R<1>;
	let mut v285: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<1>;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(340u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b37: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b37;
								} else {
									v114 = v102;
									break 'b37;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b31: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b31;
				} else {
					v134 = v88;
					break 'b31;
				}
			}
			'b50: {
				if v134 {
					v118 = v87;
					'l49: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b73: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b73;
								} else {
									v150 = v138;
									break 'b73;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l49;
							} else {
								v122 = v119;
								break 'b50;
							}
						} else {
							v122 = v119;
							break 'b50;
						}
					}
				} else {
					v122 = v87;
					break 'b50;
				}
			}
			'b69: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b69;
				} else {
					v157 = 0u32;
					break 'b69;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v172, v173) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v174 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, v173);
							v177 = ((v172 ^ ((v174 as u64)))).wrapping_mul(15485907386658061715u64);
							v178 = any(&v6);
							if v178 {
								v196 = v173.wrapping_add(1u32);
								if v178 {
									if ((v196 < v75)) {
										(v172, v173) = (v177, v196);
										continue 'l24;
									} else {
										v180 = v177;
										break 'b25;
									}
								} else {
									v180 = v177;
									break 'b25;
								}
							} else {
								v180 = v177;
								break 'b25;
							}
						}
					} else {
						v180 = 2685821657736338717u64;
						break 'b25;
					}
				}
				v183 = (((v76 & ((!0u32)))) as i64);
				v186 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
				v190 = (v183.wrapping_add((((v186 as i64)).wrapping_mul((1i64 as i64)))) as u32);
				v192 = (v180.wrapping_shr(56u64 as u32) as u32);
				(v204, v205, v206, v207) = (v6, splat(v73 as u32), splat(v72 as u32), v12);
				'l34: loop {
					'b55: {
						v208 = any(&v204);
						if v208 {
							v217 = clt_r(v205, splat(v72 as u32));
							v218 = and_r(v204, v217);
							v219 = any(&v218);
							if v219 {
								'b70: {
									v222 = add_r(splat(v190 as u32), v205);
									v225 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v218, v222), 1);
									v227 = ceq_r(v225, splat(v192 as u32));
									v228 = v227;
									v229 = and_r(v218, v228);
									v230 = any(&v229);
									if v230 {
										v233 = i78bb29d503aaa119(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v229, a0, v205, v75);
										v235 = bsl_r(v229, ceq_r(v233, splat((0i64 as i32) as u32)), v227);
										v238 = v235;
										break 'b70;
									} else {
										v238 = v227;
										break 'b70;
									}
								}
								v239 = v238;
								v240 = and_r(v218, v239);
								v241 = bsl_r(v240, v205, v206);
								v242 = orr_r(v207, v240);
								v243 = bic_r(v218, v242);
								v244 = any(&v243);
								if v244 {
									v247 = bsl_r(v243, add_r(v205, splat(1u32 as u32)), v205);
									(v204, v205, v206, v207) = (v243, v247, v241, v242);
									continue 'l34;
								} else {
									v210 = v241;
									break 'b55;
								}
							} else {
								v210 = v206;
								break 'b55;
							}
						} else {
							v210 = v206;
							break 'b55;
						}
					}
					'b72: {
						v212 = clt_r(v210, splat(v72 as u32));
						v213 = and_r(v6, v212);
						v214 = any(&v213);
						if v214 {
							v250 = add_r(v210, splat(1u32 as u32));
							v251 = bsl_r(v213, v250, v210);
							(v260, v261) = (v213, v251);
							'l71: loop {
								'b84: {
									v262 = any(&v260);
									if v262 {
										v264 = clt_r(v261, splat(v72 as u32));
										v265 = v264;
										v266 = and_r(v260, v265);
										v267 = add_r(splat(v190 as u32), v261);
										v270 = ld_u8(base_on(&v266, 0u64.wrapping_add((v29 as u64))), ix_on(v266, v267), 1);
										v274 = and_r(v264, ceq_r(v270, splat(v192 as u32)));
										v275 = and_r(v260, v274);
										v276 = any(&v275);
										if v276 {
											v280 = bsl_r(v275, add_r(v261, splat(1u32 as u32)), v261);
											(v260, v261) = (v275, v280);
											continue 'l71;
										} else {
											(v283, v284) = (v213, v261);
											break 'b84;
										}
									} else {
										(v283, v284) = (v213, v261);
										break 'b84;
									}
								}
								'l84: loop {
									v285 = any(&v283);
									if v285 {
										'b89: {
											v287 = cgt_r(v284, v250);
											v288 = v287;
											v289 = and_r(v283, v288);
											v290 = any(&v289);
											if v290 {
												v294 = i78bb29d503aaa119(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v289, a0, sub_r(v284, splat(1u32 as u32)), v75);
												v296 = bsl_r(v289, cne_r(v294, splat((0i64 as i32) as u32)), v287);
												v299 = v296;
												break 'b89;
											} else {
												v299 = v287;
												break 'b89;
											}
										}
										v300 = v299;
										v301 = and_r(v283, v300);
										v302 = any(&v301);
										if v302 {
											v305 = bsl_r(v301, sub_r(v284, splat(1u32 as u32)), v284);
											(v283, v284) = (v301, v305);
											continue 'l84;
										} else {
											v254 = v284;
											break 'b72;
										}
									} else {
										v254 = v284;
										break 'b72;
									}
								}
							}
						} else {
							v254 = v210;
							break 'b72;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v210)[last(&v6)] as u32));
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v254)[last(&v6)] as u32));
					return ;
				}
			} else {
				(v308, v309, v310) = (v6, splat(v73 as u32), splat(v72 as u32));
				break 'b13;
			}
		} else {
			(v308, v309, v310) = (v6, splat(v73 as u32), splat(v72 as u32));
			break 'b13;
		}
	}
	'l13: loop {
		'b28: {
			v311 = any(&v308);
			if v311 {
				v314 = clt_r(v309, v310);
				v315 = and_r(v308, v314);
				v316 = any(&v315);
				if v316 {
					v320 = R(core::array::from_fn(|r| vshlq_u32(add_r(v309, v310).0[r], vdupq_n_s32(-1))));
					v322 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
					v323 = i78bb29d503aaa119(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v315, a0, v320, v322);
					v325 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v323.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v326 = and_r(v315, v325);
					v327 = bic_r(v315, v325);
					v329 = bsl_r(v326, add_r(v320, splat(1u32 as u32)), v309);
					v330 = bsl_r(v327, v320, v310);
					(v308, v309, v310) = (v315, v329, v330);
					continue 'l13;
				} else {
					(v333, v334) = (v6, v309);
					break 'b28;
				}
			} else {
				(v333, v334) = (v6, v309);
				break 'b28;
			}
		}
		'l28: loop {
			'b46: {
				v335 = any(&v333);
				if v335 {
					'b56: {
						v342 = clt_r(v334, splat(v39 as u32));
						v343 = v342;
						v344 = and_r(v333, v343);
						v345 = any(&v344);
						if v345 {
							v349 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v350 = i78bb29d503aaa119(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v344, a0, v334, v349);
							v352 = bsl_r(v344, ceq_r(v350, splat((0i64 as i32) as u32)), v342);
							v355 = v352;
							break 'b56;
						} else {
							v355 = v342;
							break 'b56;
						}
					}
					v356 = v355;
					v357 = and_r(v333, v356);
					v358 = any(&v357);
					if v358 {
						v361 = bsl_r(v357, add_r(v334, splat(1u32 as u32)), v334);
						(v333, v334) = (v357, v361);
						continue 'l28;
					} else {
						break 'b46;
					}
				} else {
					break 'b46;
				}
			}
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v309)[last(&v6)] as u32));
			(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v334)[last(&v6)] as u32));
			return ;
		}
	}
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e09181475a1b49a(cx: Cx) {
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
	ifdec27f5ead9504e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e3861abcb2b4b17(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: i32;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = i7cd21c528e97d4b0(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `wv_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e51f71d448483f7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = ia989c41706477c06(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = (((a0.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v39 = clt_r(v34, splat(v37 as u32));
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e68d26c8ceb39ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	'b5: {
		v7 = k;
		v16 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v17 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, a1, a2, true);
		v19 = fla((cx.fp as u64).wrapping_add(60416), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(60416), &v7, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v7, 216);
		v22 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v24);
		v26 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v27 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v28 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, v25, v27);
		v30 = fla((cx.fp as u64).wrapping_add(43520), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43520), &v7, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v7, 64);
		v33 = (((v23 as u64)) as *const u32).read_unaligned();
		v34 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v33);
		v35 = fla((cx.fp as u64).wrapping_add(40448), 64);
		cpyb((cx.fp as u64).wrapping_add(40448), (cx.fp as u64).wrapping_add(21248), &v7, 64);
		v37 = ld_u64(((cx.fp as u64).wrapping_add(40448)) as *const u8, iota(0), 64);
		v39 = lda_u32(add64(v37, splat64(8u64 as u64)), v7);
		v41 = cne_r(v39, splat(0u32 as u32));
		v42 = and_r(v7, v41);
		v43 = bic_r(v7, v42);
		v44 = any(&v43);
		if v44 {
			'b6: {
				v46 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(40448), (cx.fp as u64).wrapping_add(21248), &v43, 64);
				v48 = ld_u64(((cx.fp as u64).wrapping_add(40448)) as *const u8, iota(0), 64);
				v50 = lda_u32(add64(v48, splat64(0u64 as u64)), v43);
				v51 = add64(v46, splat64(24u64 as u64));
				v52 = lda_u32(v51, v43);
				v54 = cge_r(v52, v50);
				v55 = and_r(v43, v54);
				v56 = bic_r(v43, v55);
				v57 = any(&v56);
				if v57 {
					v62 = mul_r(splat(16u32 as u32), v52);
					sta_u32(v51, v56, v62);
					v64 = add64(v46, splat64(28u64 as u64));
					v65 = lda_u32(v64, v56);
					sta_u32(v64, v56, eor_r(v65, splat(1u32 as u32)));
					v69 = bsl_r(v56, clt_r(v62, v50), splat(if false { u32::MAX } else { 0 }));
					v72 = v69;
					break 'b6;
				} else {
					v72 = splat(if false { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v73 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
				v74 = fla((cx.fp as u64).wrapping_add(26112), 216);
				if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v43, v16);
				v76 = fla((cx.fp as u64).wrapping_add(56320), 216);
				cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(56320), &v43, 216);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 216);
				v79 = fla((cx.fp as u64).wrapping_add(33024), 216);
				if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v43, v16);
				cpyb((cx.fp as u64).wrapping_add(33024), (cx.fp as u64).wrapping_add(56320), &v43, 216);
				v83 = ld_u32(((cx.fp as u64).wrapping_add(33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v84 = add_r(v78, v83);
				cpyb((cx.fp as u64).wrapping_add(40448), (cx.fp as u64).wrapping_add(21248), &v43, 64);
				v86 = ld_u64(((cx.fp as u64).wrapping_add(40448)) as *const u8, iota(0), 64);
				v88 = lda_u32(add64(v86, splat64(4u64 as u64)), v43);
				v89 = mul_r(v84, v88);
				v90 = add64(v73, splat64(32u64 as u64));
				v91 = lda_u32(v90, v43);
				v93 = cge_r(v91, v89);
				v94 = and_r(v43, v93);
				v95 = bic_r(v43, v94);
				v96 = any(&v95);
				if v96 {
					v98 = mul_r(splat(16u32 as u32), v91);
					sta_u32(v90, v95, v98);
					v100 = add64(v73, splat64(36u64 as u64));
					v101 = lda_u32(v100, v95);
					sta_u32(v100, v95, eor_r(v101, splat(1u32 as u32)));
					v105 = bsl_r(v95, clt_r(v98, v89), splat(if false { u32::MAX } else { 0 }));
					v108 = v105;
					break 'b9;
				} else {
					v108 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			v110 = bsl_r(v43, orr_r(v72, v108), splat(if false { u32::MAX } else { 0 }));
			v60 = v110;
			break 'b5;
		} else {
			v60 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v60;
}

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e71185977bd6791(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v88: R<1>;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, splat(0u32 as u32));
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(v21, v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = mul_r(splat(5u32 as u32), v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v41);
						v63 = if00225b69c0a7aed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
						v72 = { let a = l64(v70); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v88 = bsl_r(v26, add_r(v21, splat(1u32 as u32)), v21);
					(v20, v21) = (v26, v88);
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

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e747963a0906395(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	v2 = k;
	v17 = add64(a0, splat64(324u64 as u64));
	v18 = lda_u32(v17, v2);
	v20 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
	v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v20, a3), splat(0u32 as u32))));
	(v26, v27) = (v2, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v26);
			if v28 {
				v51 = clt_r(v27, v18);
				v52 = and_r(v26, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v59 = add64(a2, cat_w(add_r(v24, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
						v61 = ceq_r(v27, splat(3u32 as u32));
						v62 = bic_r(v52, v61);
						v63 = any(&v62);
						if v63 {
							v66 = lda_u32(v17, v62);
							v73 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v66, a1), v27))), R([vdupq_n_u32(0); 1]))), v62);
							v74 = bsl_r(v62, v73, splat(0u32 as u32));
							v77 = v74;
							break 'b11;
						} else {
							v77 = splat(0u32 as u32);
							break 'b11;
						}
					}
					sta_u32(v59, v52, v77);
					if v53 {
						v81 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
						(v26, v27) = (v52, v81);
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
		v32 = add64(a2, cat_w(add_r(v24, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v33 = lda_u32(v17, v2);
		v40 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
		sta_u32(v32, v2, mul_r(v40, a4));
		v46 = cne_r(a5, splat(4294967295u32 as u32));
		v47 = and_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			sta_u32(add64(a2, cat_w(add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v47, a6);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e9a1e8794380e33(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v64: u32;
	let mut v65: u64;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	v1 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 0u32, 4u32);
	v22 = (v21 as u32);
	v23 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 4u32, 4u32);
	v24 = (v23 as u32);
	v26 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
	v27 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = (v27 as u32);
	v30 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26.wrapping_add(4u32), 4u32);
	v31 = (v30 as u32);
	(v33, v34, v35) = (v1, splat(v28 as u32), splat(v31 as u32));
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, a0, v24, mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<1, 2>(v52)), splat(a4 as u32));
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, splat(v31 as u32));
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = (words1(mul_r(splat(8u32 as u32), v34))[first(&v40) & 7] as u32);
				v65 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, v64, 4u32);
				v68 = bsl_r(v40, splat(if ((((v65 as u32)) == a4)) { u32::MAX } else { 0 }), v38);
				v71 = v68;
				break 'b9;
			} else {
				v71 = v38;
				break 'b9;
			}
		}
		'b12: {
			v72 = v71;
			v73 = and_r(v1, v72);
			v74 = any(&v73);
			if v74 {
				v78 = (words1(add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)))[first(&v73) & 7] as u32);
				v79 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a0, v24, v78, 4u32);
				v80 = (v79 as u32);
				(v83, v84) = (v73, v80);
				break 'b12;
			} else {
				(v83, v84) = (v11, v13);
				break 'b12;
			}
		}
		v85 = bic_r(v1, v83);
		return bsl_r(v85, splat(0u32 as u32), splat(v84 as u32));
	}
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0eb27b96d962a0d8(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v24: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v24 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = fla((cx.fp as u64).wrapping_add(14592), 368);
			v13 = fla((cx.fp as u64).wrapping_add(26368), 368);
			ib95a3b1706bc596c(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v0, a0, v8, 0u32, a1);
			v15 = fla((cx.fp as u64).wrapping_add(69120), 368);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(69120), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26368), &v0, 368);
			v18 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v0, v12);
			v20 = ceq_r(v18, splat(4294967295u32 as u32));
			v21 = bic_r(v0, v20);
			v22 = any(&v21);
			if v22 {
				v26 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, a0, v8, v18);
				v27 = fla((cx.fp as u64).wrapping_add(14592), 80);
				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, a0, v26);
				v29 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v21, 80);
				v31 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, v27, v18, splat(1u32 as u32));
				v33 = bsl_r(v21, (lo::<1, 2>(v31)), splat(4294967295u32 as u32));
				v24 = v33;
				break 'b3;
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v24;
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f00e8244c48c186(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v175: u32;
	let mut v166: u32;
	let mut v167: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v182: u32;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v172: u32;
	let mut v173: u32;
	let mut v200: bool;
	let mut v189: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v263: R<1>;
	let mut v267: u32;
	let mut v269: u32;
	let mut v270: R<1>;
	let mut v275: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v253: R<1>;
	let mut v289: R<1>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(8704);
	v59 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(52224);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v128);
				v130 = (cx.fp as u64).wrapping_add(35328);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 420u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v83, 2u32, splat64(((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)) as u64));
			v159 = ceq_r(v157, R([vdupq_n_u32(0); 1]));
			v160 = and_r(v10, v159);
			v161 = bic_r(v10, v160);
			v162 = any(&v161);
			if v162 {
				'b23: {
					if v162 {
						if ((0u32 < v84)) {
							(v166, v167) = (0u32, 0u32);
							'l24: loop {
								v172 = (((v129.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v166)) as u64))) as u64)) as *const u32).read_unaligned();
								v173 = v167.wrapping_add(v172);
								if v162 {
									v189 = v166.wrapping_add(1u32);
									if v162 {
										if ((v189 < v84)) {
											(v166, v167) = (v189, v173);
											continue 'l24;
										} else {
											v175 = v173;
											break 'b23;
										}
									} else {
										v175 = v173;
										break 'b23;
									}
								} else {
									v175 = v173;
									break 'b23;
								}
							}
						} else {
							v175 = 0u32;
							break 'b23;
						}
					} else {
						v175 = 0u32;
						break 'b23;
					}
				}
				v176 = fla((cx.fp as u64).wrapping_add(22528), 168);
				v177 = fla((cx.fp as u64).wrapping_add(27904), 168);
				iccebc01a0764b2d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v161, v58, v134, v137, v84);
				v179 = fla((cx.fp as u64).wrapping_add(47104), 168);
				cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(47104), &v161, 168);
				cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(27904), &v161, 168);
				v182 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v161, v58, v134, v84);
				(v197, v198, v199) = (v161, splat(0u32 as u32), splat(v175 as u32));
				'l25: loop {
					v200 = any(&v197);
					if v200 {
						v203 = clt_r(v198, splat(v182 as u32));
						v204 = and_r(v197, v203);
						v205 = any(&v204);
						if v205 {
							'b40: {
								v208 = add_r(v198, a30);
								v209 = clt_r(v208, splat(v182 as u32));
								v210 = v209;
								v211 = and_r(v204, v210);
								v212 = any(&v211);
								if v212 {
									'b41: {
										v215 = cne_r(v208, splat(0u32 as u32));
										v216 = v215;
										v217 = and_r(v211, v216);
										v218 = any(&v217);
										if v218 {
											v234 = add64(v176, splat64(8u64 as u64));
											v235 = ld_u64(((cx.fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 168);
											v236 = add64(v176, splat64(32u64 as u64));
											v237 = ld_u64(((cx.fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 168);
											v238 = iff26c118624d4bd0(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v217, v235, v236, v237, v208);
											v240 = bsl_r(v217, ceq_r(v238, splat(0u32 as u32)), v215);
											v243 = v240;
											break 'b41;
										} else {
											v243 = v215;
											break 'b41;
										}
									}
									'b47: {
										v244 = v243;
										v245 = and_r(v211, v244);
										v246 = any(&v245);
										if v246 {
											v248 = i4187725448b34043(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v245, v176, v208);
											v249 = bsl_r(v245, v248, v243);
											v252 = v249;
											break 'b47;
										} else {
											v252 = v243;
											break 'b47;
										}
									}
									v253 = bsl_r(v211, v252, v209);
									v221 = v253;
									break 'b40;
								} else {
									v221 = v209;
									break 'b40;
								}
							}
							'b46: {
								v222 = fla((cx.fp as u64).wrapping_add(34304), 8);
								v223 = v221;
								v224 = bic_r(v204, v223);
								v225 = bsl_r(v224, splat(0u32 as u32), splat(1u32 as u32));
								v226 = fla((cx.fp as u64).wrapping_add(34560), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v204, v225, a30, a31, a27);
								v228 = fla((cx.fp as u64).wrapping_add(38400), 8);
								cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(38400), &v204, 8);
								cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(34560), &v204, 8);
								v231 = and_r(v204, v223);
								v232 = any(&v231);
								if v232 {
									v255 = (((v144 as u64)) as *const u32).read_unaligned();
									v257 = v148.wrapping_add(36u32.wrapping_mul(v255));
									v258 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
									v263 = add_r(splat(v257 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v199, v258)), splat(0u32 as u32))));
									{ let i = words1(v263); stj_u32(v231, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v267 = (((v144 as u64)) as *const u32).read_unaligned();
									v269 = v148.wrapping_add(36u32.wrapping_mul(v267));
									v270 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
									v275 = add_r(splat(v269 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v199, v270)), splat(1u32 as u32))));
									{ let i = words1(v275); stj_u32(v231, v208, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							v281 = fla((cx.fp as u64).wrapping_add(34308), 8);
							v282 = ld_u32(((cx.fp as u64).wrapping_add(34308)) as *const u8, iota(0), 8);
							v284 = bsl_r(v204, add_r(v199, v282), v199);
							v285 = bic_r(v204, v160);
							v286 = any(&v285);
							if v286 {
								v289 = bsl_r(v285, add_r(v198, splat(a31 as u32)), v198);
								(v197, v198, v199) = (v285, v289, v284);
								continue 'l25;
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

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f275d1891bd9c59(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a3);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	id8e2404e305d18e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f39545e57cbac04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i391ab7cfffdb17e0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i2d3edf0750463ae6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f3fa5db8dc53476(cx: Cx) {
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
	icbf5f807cc66093c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fb4a98364d5dac6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v7 = fla((cx.fp as u64).wrapping_add(9216), 4);
		v8 = fla((cx.fp as u64).wrapping_add(9472), 4);
		v9 = i3bbd8d299e18cb98(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, splat(a2 as u32), v7, v8);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)) as *const u32).add(8 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)) as *const u32).add(8 * r))));
				v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9216)) as *const u32).add(8 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i806b134e737e7cad(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, v23, splat64(0u64 as u64), splat(0u32 as u32));
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

