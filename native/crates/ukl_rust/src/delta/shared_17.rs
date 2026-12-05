//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn i43484e7f7b0f7098(cx: Cx) {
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
	ibc20849101bf71bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_xpasses_inner`, called.
pub(super) unsafe fn i43830a0e3fbe6acb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v111: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v199: bool;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(100352);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v5, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v5, v100);
		v102 = bic_r(v5, v101);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v114 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v115 = fla((cx.fp as u64).wrapping_add(26624), 208);
				id81373ae67bac637(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v69, v72, false);
				v117 = fla((cx.fp as u64).wrapping_add(102912), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(102912), &v102, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v102, 208);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
				v122 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v123 = v69.wrapping_add(4u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v124);
				v126 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v125, v121);
				v128 = fla((cx.fp as u64).wrapping_add(86528), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(86528), &v102, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v102, 64);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v134 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v137 = (((v123 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v137);
				v139 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v141 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v141);
				v143 = fla((cx.fp as u64).wrapping_add(83456), 64);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v102, 64);
				v145 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v102);
				v148 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ieb56562c25f510a5(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v142, v114, v147);
				v150 = fla((cx.fp as u64).wrapping_add(109056), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(109056), &v102, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v102, 104);
				v154 = ld_u64(((cx.fp as u64).wrapping_add(40960).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v156 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v158 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(28u64)) as *const u8, iota(0), 104);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v102, 64);
				v160 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v162 = lda_u32(add64(v160, splat64(0u64 as u64)), v102);
				v164 = lda_u32(add64(v132, splat64(24u64 as u64)), v102);
				v166 = clt_r(v164, v162);
				v167 = bic_r(v102, v166);
				v168 = bsl_r(v167, splat(0u32 as u32), v162);
				v170 = clt_r(v83, v168);
				v171 = and_r(v102, v170);
				v172 = bic_r(v102, v170);
				v173 = any(&v171);
				if v173 {
					cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v171, 64);
					v177 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					v178 = fla((cx.fp as u64).wrapping_add(83480), 64);
					v179 = ld_u32(((cx.fp as u64).wrapping_add(83480)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(83500), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(83500)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(86016), 16);
					{ let i = words2(iota(0)); stj_u64(v171, v177, |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v179, |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v181, |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v189 = fla((cx.fp as u64).wrapping_add(44544), 16);
					cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(86016), &v171, 16);
					cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v171, 64);
					v192 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v171);
					v195 = (((cx.fp as u64).wrapping_add(35328).wrapping_add(16u64).wrapping_add(first(&v171) as u64 * 64)) as *const u32).read_unaligned();
					i1afba967c9d8a916(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v171, v189, v132, 24u32, v132, v195, v136, v194, v83);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v199 = any(&v172);
			if v199 {
				v201 = fla((cx.fp as u64).wrapping_add(54016), 472);
				ie0785a07e0edb1f5(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v114, v138);
				v203 = fla((cx.fp as u64).wrapping_add(120320), 472);
				cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(120320), &v172, 472);
				v205 = fla((cx.fp as u64).wrapping_add(45056), 280);
				ib3945e45907e1357(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v139, v201, v138);
				v207 = fla((cx.fp as u64).wrapping_add(111104), 280);
				cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(111104), &v172, 280);
				v209 = fla((cx.fp as u64).wrapping_add(69120), 216);
				i449e386843d53b48(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v114);
				v211 = fla((cx.fp as u64).wrapping_add(98816), 216);
				cpyb((cx.fp as u64).wrapping_add(69120), (cx.fp as u64).wrapping_add(98816), &v172, 216);
				v213 = ld_u32(((cx.fp as u64).wrapping_add(69120)) as *const u8, iota(0), 216);
				v214 = fla((cx.fp as u64).wrapping_add(76032), 216);
				i449e386843d53b48(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v114);
				cpyb((cx.fp as u64).wrapping_add(76032), (cx.fp as u64).wrapping_add(98816), &v172, 216);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v219 = add_r(v213, v218);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v172, 64);
				v221 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v223 = lda_u32(add64(v221, splat64(4u64 as u64)), v172);
				v224 = mul_r(v219, v223);
				ic2daa3f495b8244b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v205, v132, 32u32, v154, v156, v158, v224, sub_r(v83, v168));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_get`, called.
pub(super) unsafe fn i43a07b67cb6eb116(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i43d0de102b961268(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, splat(a3.wrapping_mul(776u32) as u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `chains_names`'s chunk of every lane.
pub(super) unsafe fn i44283adf623cc77f(cx: Cx) {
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
	i0780924b43b08447(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `keys_of`, called.
pub(super) unsafe fn i449e386843d53b48(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v36: R<2>;
	let mut v50: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v74: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v79: bool;
	let mut v132: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v169: R<2>;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v81: R<2>;
	let mut v121: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v172: bool;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v118: u32;
	let mut v166: u32;
	let mut v183: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v174: R<4>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v230: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v223: u32;
	let mut v252: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<4>;
	let mut v261: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: u32;
	v4 = k;
	v8 = 0u32;
	v20 = fla((cx.fp as u64).wrapping_add(6656), 216);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v22 = add64(a0, splat64(184u64 as u64));
	v23 = lda_u64(v22, v4);
	v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v4);
	v26 = lda_u64(v22, v4);
	v28 = lda_u32(add64(v26, splat64(24u64 as u64)), v4);
	(v30, v31, v32, v33) = (v4, 0u32, splat(v8 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v30);
			if v34 {
				v45 = clt_r(splat(v31 as u32), v28);
				v46 = and_r(v30, v45);
				v47 = any(&v46);
				if v47 {
					'b12: {
						v50 = lda_u64(v22, v46);
						v55 = lda_u32(add64(v50, splat64(((64u32.wrapping_add(v31.wrapping_mul(16u32)) as u64)) as u64)), v46);
						v56 = bsl_r(v46, v55, v32);
						v58 = cne_r(v56, splat(8u32 as u32));
						v59 = and_r(v46, v58);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v64 = lda_u64(v22, v60);
							v65 = add64(v20, splat64(56u64 as u64));
							v66 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
							v70 = id410e024776ced3a(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v60, v64, v31, add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
							v71 = ceq_r(v70, v25);
							(v76, v77, v78) = (v60, 0u32, v71);
							'l11: loop {
								'b24: {
									v79 = any(&v76);
									if v79 {
										v101 = and_r(clt_r(splat(v77 as u32), v70), v78);
										v102 = and_r(v76, v101);
										v103 = any(&v102);
										if v103 {
											v106 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
											v109 = add64(v65, mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v113 = lda_u32(add64(v109, splat64((((v77 as u64)).wrapping_mul(4u64)) as u64)), v102);
											v115 = bsl_r(v102, ceq_r(v113, splat(v77 as u32)), v78);
											if v103 {
												v118 = v77.wrapping_add(1u32);
												(v76, v77, v78) = (v102, v118, v115);
												continue 'l11;
											} else {
												v81 = v115;
												break 'b24;
											}
										} else {
											v81 = v78;
											break 'b24;
										}
									} else {
										v81 = v78;
										break 'b24;
									}
								}
								v83 = bsl_r(v60, orr_r(v33, v81), v33);
								v84 = add64(v20, splat64(36u64 as u64));
								v85 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v84, mul64(cat_w(v85, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v60, splat(8u32 as u32));
								v90 = add64(v20, splat64(16u64 as u64));
								v91 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v60, add_r(v91, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v90, mul64(cat_w(v91, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v60, v70);
								v74 = v83;
								break 'b12;
							}
						} else {
							v74 = v33;
							break 'b12;
						}
					}
					if v47 {
						v121 = v31.wrapping_add(1u32);
						(v30, v31, v32, v33) = (v46, v121, v56, v74);
						continue 'l1;
					} else {
						v36 = v74;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		'b14: {
			v37 = cle_r(v25, splat(8u32 as u32));
			v40 = and_r(v37, ceq_r(v36, R([vdupq_n_u32(0); 2])));
			v41 = and_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				(v130, v131) = (v41, 0u32);
				'l13: loop {
					'b27: {
						v132 = any(&v130);
						if v132 {
							v150 = clt_r(splat(v131 as u32), v25);
							v151 = and_r(v130, v150);
							v152 = any(&v151);
							if v152 {
								v155 = add64(v20, splat64(56u64 as u64));
								v156 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v159 = add64(v155, mul64(cat_w(v156, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v159, splat64((((v131 as u64)).wrapping_mul(4u64)) as u64)), v151, splat(v131 as u32));
								if v152 {
									v166 = v131.wrapping_add(1u32);
									(v130, v131) = (v151, v166);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v134 = add64(v20, splat64(36u64 as u64));
					v135 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
					sta_u32(add64(v134, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v41, splat(8u32 as u32));
					v140 = add64(v20, splat64(16u64 as u64));
					v141 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v41, add_r(v141, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v140, mul64(cat_w(v141, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v41, v25);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v126 = fla((cx.fp as u64).wrapping_add(6660), 216);
		v127 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u32(v4, v127, |j| (((cx.fp as u64).wrapping_add(6660)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v169, v170, v171) = (v4, 0u32, splat(v8 as u32));
		'l21: loop {
			'b36: {
				v172 = any(&v169);
				if v172 {
					v178 = clt_r(splat(v170 as u32), v28);
					v179 = and_r(v169, v178);
					v180 = any(&v179);
					if v180 {
						'b40: {
							v183 = lda_u64(v22, v179);
							v188 = lda_u32(add64(v183, splat64(((64u32.wrapping_add(v170.wrapping_mul(16u32)) as u64)) as u64)), v179);
							v189 = bsl_r(v179, v188, v171);
							v192 = ceq_r(and_r(v189, splat(1u32 as u32)), splat(0u32 as u32));
							v193 = and_r(v179, v192);
							v194 = bic_r(v179, v193);
							v195 = any(&v194);
							if v195 {
								v198 = add64(v20, splat64(36u64 as u64));
								v199 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v198, mul64(cat_w(v199, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v194, v189);
								v204 = add64(v20, splat64(16u64 as u64));
								v205 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v208 = add64(v204, mul64(cat_w(v205, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								v209 = lda_u64(v22, v194);
								v210 = add64(v20, splat64(56u64 as u64));
								v211 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v215 = id410e024776ced3a(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v194, v209, v170, add64(v210, mul64(cat_w(v211, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
								sta_u32(v208, v194, v215);
								v217 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v194, add_r(v217, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v180 {
							v223 = v170.wrapping_add(1u32);
							(v169, v170, v171) = (v179, v223, v189);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v174 = fla((cx.fp as u64).wrapping_add(6668), 216);
			{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v226, v227, v228, v229) = (v4, 0u32, splat(v8 as u32), splat(v8 as u32));
			'l39: loop {
				'b47: {
					v230 = any(&v226);
					if v230 {
						v247 = clt_r(splat(v227 as u32), v28);
						v248 = and_r(v226, v247);
						v249 = any(&v248);
						if v249 {
							'b50: {
								v252 = lda_u64(v22, v248);
								v254 = lda_u32(add64(v252, splat64(12u64 as u64)), v248);
								v255 = cne_r(v254, splat(0u32 as u32));
								v256 = v255;
								v257 = and_r(v248, v256);
								v258 = any(&v257);
								if v258 {
									v261 = lda_u64(v22, v257);
									v266 = lda_u32(add64(v261, splat64(((64u32.wrapping_add(v227.wrapping_mul(16u32)) as u64)) as u64)), v257);
									v267 = bsl_r(v257, v266, v228);
									v269 = bsl_r(v257, ceq_r(v267, splat(32u32 as u32)), v255);
									(v272, v273) = (v269, v267);
									break 'b50;
								} else {
									(v272, v273) = (v255, v228);
									break 'b50;
								}
							}
							v274 = v272;
							v275 = and_r(v248, v274);
							v276 = bic_r(v248, v274);
							v278 = bsl_r(v276, splat(0u32 as u32), bsl_r(v275, splat(1u32 as u32), v229));
							v279 = ld_u32(((cx.fp as u64).wrapping_add(6668)) as *const u8, iota(0), 216);
							{ let i = words2(iota(0)); stj_u32(v248, add_r(v279, v278), |j| (((cx.fp as u64).wrapping_add(6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v249 {
								v283 = v227.wrapping_add(1u32);
								(v226, v227, v228, v229) = (v248, v283, v273, v278);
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
				v232 = fla((cx.fp as u64).wrapping_add(6664), 216);
				v233 = ld_u32(((cx.fp as u64).wrapping_add(6668)) as *const u8, iota(0), 216);
				v234 = lda_u64(v22, v4);
				v236 = lda_u32(add64(v234, splat64(12u64 as u64)), v4);
				v238 = ceq_r(v236, splat(3u32 as u32));
				v239 = bic_r(v4, v238);
				{ let i = words2(iota(0)); stj_u32(v4, add_r(v233, bsl_r(v239, splat(0u32 as u32), v25)), |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v243 = fla((cx.fp as u64).wrapping_add(15360), 216);
				cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(6656), &v4, 216);
				return ;
			}
		}
	}
}

/// `ord_a1`, called.
pub(super) unsafe fn i44d933b103d23696(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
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
		v25 = lda_u32(add64(a0, splat64(132u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(120u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `k0_pass_docs_items_n`, called.
#[inline]
pub(super) unsafe fn i44fec3dbcf7f9029(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v8: u64;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, ((v4 as u32)));
	v8 = (((v6.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	return ((v8 as u32));
}

/// `src_cmp`, called.
pub(super) unsafe fn i4518ee306c42861f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v28: R<2>;
	let mut v60: u32;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	v14 = add64(a0, splat64(184u64 as u64));
	v15 = lda_u64(v14, v1);
	v17 = lda_u32(add64(v15, splat64(0u64 as u64)), v1);
	(v19, v20, v21, v22, v23) = (v1, 0u32, splat(v12 as u32), splat(v12 as u32), v6);
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v32 = clt_r(splat(v20 as u32), v17);
				v33 = and_r(v19, v32);
				v34 = any(&v33);
				if v34 {
					v37 = lda_u64(v14, v33);
					v41 = lda_u8(add64(v37, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v33);
					v42 = v41;
					v43 = ib3701cf978714f86(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a1, v42);
					v44 = ib3701cf978714f86(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a2, v42);
					v46 = ne64(v43, v44);
					v47 = and_r(v33, v46);
					v49 = lt64s(v43, v44);
					v50 = and_r(v47, v49);
					v51 = bic_r(v47, v49);
					v53 = bsl_r(v51, splat((1i64 as i32) as u32), bsl_r(v50, splat((-1i64 as i32) as u32), v21));
					v54 = bsl_r(v47, v53, v22);
					v55 = orr_r(v23, v47);
					v56 = bic_r(v33, v55);
					v57 = any(&v56);
					if v57 {
						v60 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22, v23) = (v56, v60, v53, v54, v55);
						continue 'l1;
					} else {
						(v26, v27) = (v55, v54);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v1, v26);
		return bsl_r(v28, splat((0i64 as i32) as u32), v27);
	}
}

/// `wv_doc`, called.
pub(super) unsafe fn i459eabcde7a20d86(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words2(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i0ba56d3dad366b63(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `drop_parts_drop_items`'s chunk of every lane.
pub(super) unsafe fn i45e0d32dc8f4004e(cx: Cx) {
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
	i68c3abd5ab73d471(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_live`, called.
pub(super) unsafe fn i4611dc625633c109(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i3dc0e59efbc56c1d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i4d7fc2074631b06c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i2bdbf3ccd2c23469(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn i4621747a5a87ebac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v200: u32;
	let mut v201: u32;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v289: u64;
	let mut v292: R<2>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v300: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: u32;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v325: u64;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v334: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v275: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v442: u32;
	let mut v446: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v362: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v440: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: R<2>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v408: R<2>;
	let mut v410: R<4>;
	let mut v416: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 2]);
	v61 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v17, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v17, v121);
		v123 = bic_r(v17, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				'b17: {
					v171 = (((v93 as u64)) as *const u32).read_unaligned();
					v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v174 = i941a209dd616bf32(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v137, v146, v149, v104, v171);
					v175 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), v104), splat(0u32 as u32))));
					v182 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v179), 1);
					v183 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v137, v182, v171);
					v185 = (((v152.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v186 = v185.wrapping_sub(1u32);
					v187 = (cx.fp as u64).wrapping_add(22784);
					v189 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v190 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v76, v189);
					v192 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v193 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v76, v192);
					v194 = (cx.fp as u64).wrapping_add(24320);
					if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v90, v190, v193, 5u32, v173, 2u32);
					v196 = (cx.fp as u64).wrapping_add(36352);
					core::ptr::copy((v196 as u64) as *const u8, (v194 as u64) as *mut u8, 48);
					core::ptr::copy((v194 as u64) as *const u8, (v187 as u64) as *mut u8, 48);
					v200 = (((v194.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v201 = (((v153 as u64)) as *const u32).read_unaligned();
					v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v201 as u32), v104), splat(2u32 as u32))));
					v208 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v205), 1);
					v209 = v208;
					v210 = ib233f4b411fd8461(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v137, v146, v149, v104, v171);
					v211 = cne_r(v210, splat(4294967295u32 as u32));
					v212 = i00df6bb6faeba488(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v137, v146, v149, v104, v171, v173);
					v213 = ib45f8b1425bddbde(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v76, v137, v140, v143, v146, v187, v149, v104, v183, v212);
					v214 = and_r(v213, splat(v186 as u32));
					if v168 {
						if ((0u32 <= v186)) {
							(v217, v218, v219, v220, v221, v222) = (v167, v214, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v49, 0u32);
							'l18: loop {
								'b25: {
									v223 = v152.wrapping_add(384u64);
									v224 = mul_r(splat(16u32 as u32), v218);
									v226 = add64(splat64(v223 as u64), cat_w(v224, R([vdupq_n_u32(0); 2])));
									v227 = { let a = at(0u64.wrapping_add((v223 as u64)), v224, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v217); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v228 = bsl_r(v217, v227, v219);
									v230 = ceq_r(v228, splat(0u32 as u32));
									v231 = and_r(v217, v230);
									v232 = any(&v231);
									if v232 {
										v243 = { let a = at(0u64.wrapping_add((v223 as u64)), v224, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v104, splat(1u32 as u32))); let b = bits(&v231); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v244 = bsl_r(v231, v243, v228);
										v247 = v244;
										break 'b25;
									} else {
										v247 = v228;
										break 'b25;
									}
								}
								'b31: {
									v249 = ceq_r(v247, splat(0u32 as u32));
									v250 = and_r(v217, v249);
									v251 = bsl_r(v250, splat(if true { u32::MAX } else { 0 }), v220);
									v252 = orr_r(v221, v250);
									v253 = bic_r(v217, v252);
									v254 = bic_r(v253, v166);
									v255 = any(&v254);
									if v255 {
										v258 = ie40a443d8324d682(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v254, v76, v137, v140, v143, v146, v187, v149, v104, v183, v212, sub_r(v247, splat(1u32 as u32)), v171, v173);
										v259 = v258;
										v260 = and_r(v254, v259);
										v261 = orr_r(v252, v260);
										v262 = bic_r(v254, v261);
										v263 = bic_r(v262, v166);
										v266 = bsl_r(v263, and_r(add_r(v218, splat(1u32 as u32)), splat(v186 as u32)), v218);
										(v269, v270) = (v261, v266);
										break 'b31;
									} else {
										(v269, v270) = (v252, v218);
										break 'b31;
									}
								}
								v271 = bic_r(v217, v269);
								v272 = bic_r(v271, v166);
								v273 = any(&v272);
								if v273 {
									v275 = v222.wrapping_add(1u32);
									if v273 {
										if ((v275 <= v186)) {
											(v217, v218, v219, v220, v221, v222) = (v272, v270, v228, v251, v269, v275);
											continue 'l18;
										} else {
											(v234, v235) = (v270, v251);
											break 'b17;
										}
									} else {
										(v234, v235) = (v270, v251);
										break 'b17;
									}
								} else {
									(v234, v235) = (v270, v251);
									break 'b17;
								}
							}
						} else {
							(v234, v235) = (v214, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v234, v235) = (v214, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v168 {
					'b26: {
						v283 = v211;
						v284 = and_r(v167, v283);
						v285 = bic_r(v167, v283);
						v286 = any(&v284);
						if v286 {
							v289 = v152.wrapping_add(384u64);
							v292 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(1u32 as u32)));
							v294 = add64(splat64(v289 as u64), cat_w(v292, R([vdupq_n_u32(0); 2])));
							{ let a = at(0u64.wrapping_add((v289 as u64)), v292, 1); let xs = words2(v209); let ys = [0; 8]; let b = bits(&v284); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v299 = v235;
							break 'b26;
						} else {
							v299 = splat(if v61 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b34: {
						v300 = any(&v285);
						if v300 {
							'b37: {
								v302 = and_r(v212, splat(2147483647u32 as u32));
								v304 = add_r(splat(v173.wrapping_mul(8u32) as u32), v302);
								v306 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v309 = add_r(add_r(splat(v306 as u32), mul_r(splat(128u32 as u32), v304)), splat(8u32 as u32));
								v312 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v285, v309), 1);
								v313 = cne_r(v312, splat(0u32 as u32));
								v314 = v313;
								v315 = and_r(v285, v314);
								v316 = any(&v315);
								if v316 {
									v325 = v152.wrapping_add(384u64);
									v328 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(2u32 as u32)));
									v330 = add64(splat64(v325 as u64), cat_w(v328, R([vdupq_n_u32(0); 2])));
									v331 = i95eae6202614a1b0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v315, v76, v137, v146, v187, v149, v104);
									{ let a = at(0u64.wrapping_add((v325 as u64)), v328, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v331)))); let ys = [0; 8]; let b = bits(&v315); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v338 = ceq_r(v235, R([vdupq_n_u32(0); 2]));
							v339 = and_r(v285, v338);
							v340 = bic_r(v285, v338);
							v341 = bsl_r(v339, splat(if false { u32::MAX } else { 0 }), v299);
							v342 = any(&v340);
							if v342 {
								'b50: {
									v346 = and_r(v313, splat(if ((v200 != 0u32)) { u32::MAX } else { 0 }));
									v347 = and_r(v340, v346);
									v348 = bic_r(v340, v346);
									v349 = any(&v347);
									if v349 {
										'b51: {
											v352 = fla((cx.fp as u64).wrapping_add(27904), 128);
											v353 = i915b45a0f9033774(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v347, v76, v137, v140, v143, v146, v187, v149, v104, v183, v352);
											v354 = i49dbfcc0f9de5bb0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v347, splat64(v76 as u64), splat64(v146 as u64), splat64(v187 as u64), v302, v352, v353);
											v355 = cne_r(v174, splat(4294967295u32 as u32));
											v356 = v355;
											v357 = and_r(v347, v356);
											v358 = any(&v357);
											if v358 {
												v364 = i24500abb31ed332d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v357, v76, v137, v140, v143, v146, v187, v149, v104, v183, v174);
												v366 = bsl_r(v357, cne_r(v364, splat(4294967295u32 as u32)), v355);
												v369 = v366;
												break 'b51;
											} else {
												v369 = v355;
												break 'b51;
											}
										}
										v371 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v372 = and_r(v347, v371);
										v373 = bic_r(v347, v371);
										v374 = ceq_r(v354, splat(0u32 as u32));
										v376 = bsl_r(v372, and_r(v374, v369), v341);
										v377 = any(&v373);
										if v377 {
											v379 = v374;
											v380 = and_r(v373, v379);
											v381 = bic_r(v373, v379);
											v383 = bsl_r(v380, ceq_r(v369, R([vdupq_n_u32(0); 2])), v376);
											v384 = any(&v381);
											if v384 {
												'b63: {
													v388 = ceq_r(and_r(v354, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v389 = v388;
													v390 = and_r(v381, v389);
													v391 = any(&v390);
													if v391 {
														v394 = fla((cx.fp as u64).wrapping_add(33280), 176);
														cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v76 as u64); 8], &v390, 176);
														v396 = fla((cx.fp as u64).wrapping_add(38912), 48);
														cpy(at((cx.fp as u64).wrapping_add(38912), iota(0), 48), [(v187 as u64); 8], &v390, 48);
														v398 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 48);
														v399 = fla((cx.fp as u64).wrapping_add(38936), 48);
														v400 = ld_u32(((cx.fp as u64).wrapping_add(38936)) as *const u8, iota(0), 48);
														v405 = lda_u32(add64(v398, mul64(cat_w(add_r(v400, v302), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v390);
														v406 = i1787f558a85c28fe(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v390, v394, v405);
														v408 = sub_r(and_r(v354, splat(268435455u32 as u32)), splat(1u32 as u32));
														v410 = lda_u64(add64(v406, splat64(600u64 as u64)), v390);
														v416 = lda_u32(add64(v406, add64(v410, cat_w(mul_r(splat(4u32 as u32), v408), R([vdupq_n_u32(0); 2])))), v390);
														v418 = bsl_r(v390, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v388);
														v421 = v418;
														break 'b63;
													} else {
														v421 = v388;
														break 'b63;
													}
												}
												v422 = bsl_r(v381, v421, v383);
												v361 = v422;
												break 'b50;
											} else {
												v361 = v383;
												break 'b50;
											}
										} else {
											v361 = v376;
											break 'b50;
										}
									} else {
										v361 = v341;
										break 'b50;
									}
								}
								v362 = any(&v348);
								if v362 {
									'b60: {
										v424 = ceq_r(v174, splat(4294967295u32 as u32));
										v425 = v424;
										v426 = bic_r(v348, v425);
										v427 = any(&v426);
										if v427 {
											v430 = i24500abb31ed332d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v426, v76, v137, v140, v143, v146, v187, v149, v104, v183, v174);
											v431 = cne_r(v430, splat(4294967295u32 as u32));
											v432 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v433 = and_r(v431, splat(1));
											v436 = bsl_r(v426, ceq_r(v433, and_r(v432, splat(1))), v424);
											v439 = v436;
											break 'b60;
										} else {
											v439 = v424;
											break 'b60;
										}
									}
									v440 = bsl_r(v348, v439, v361);
									v319 = v440;
									break 'b34;
								} else {
									v319 = v361;
									break 'b34;
								}
							} else {
								v319 = v341;
								break 'b34;
							}
						} else {
							v319 = v299;
							break 'b34;
						}
					}
					v321 = ceq_r(v319, R([vdupq_n_u32(0); 2]));
					v322 = and_r(v167, v321);
					v323 = any(&v322);
					if v323 {
						v442 = (((v153 as u64)) as *const u32).read_unaligned();
						v446 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v442 as u32), v104), splat(3u32 as u32))));
						{ let i = words2(v446); stj_u32(v322, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `clif_f17_first_child`, called.
#[inline]
pub(super) unsafe fn i4632f0f6b5d01150(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = i950fd1fee2788cd1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `merge_count_inner`, called.
pub(super) unsafe fn i46c50e2a36c17d80(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v5: R<2>;
	let mut v37: u32;
	let mut v53: i32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<2>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v125: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v194: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v209: u32;
	v5 = k;
	v37 = 0u32;
	v53 = 0i32;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64).wrapping_add(8704);
	v60 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(57344);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a5, a3, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words2(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = fla((cx.fp as u64).wrapping_add(27648), 208);
			id81373ae67bac637(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v73, v76, false);
			v130 = fla((cx.fp as u64).wrapping_add(59904), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(59904), &v5, 208);
			v133 = ld_u32(((cx.fp as u64).wrapping_add(27648).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v134 = v73.wrapping_add(4u64);
			v135 = (((v134 as u64)) as *const u32).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v135);
			v137 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v136, v133);
			v139 = fla((cx.fp as u64).wrapping_add(43520), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(43520), &v5, 64);
			v142 = ld_u64(((cx.fp as u64).wrapping_add(36352).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v144 = ld_u32(((cx.fp as u64).wrapping_add(36352).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((cx.fp as u64).wrapping_add(36352).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v148 = ld_u32(((cx.fp as u64).wrapping_add(36352).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v149 = (((v134 as u64)) as *const u32).read_unaligned();
			v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v149);
			(v152, v153, v154, v155, v156, v157) = (0u32, splat(v53 as u32), splat(v37 as u32), 0u32, splat(v37 as u32), 0u32);
			'l14: loop {
				'b19: {
					v160 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v152) as u32), a30);
					v162 = clt_r(add_r(splat(v152 as u32), a30), splat(64u32 as u32));
					v165 = and_r(v162, clt_r(v160, v133));
					v166 = and_r(v5, v165);
					v167 = bic_r(v5, v165);
					v172 = lda_u32(add64(v142, cat_w(add_r(v144, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 2]))), v166);
					v174 = bsl_r(v167, splat((0i64 as i32) as u32), bsl_r(v166, v172, v153));
					v176 = cne_r(v174, splat((0i64 as i32) as u32));
					v177 = and_r(v5, v176);
					v178 = bic_r(v5, v176);
					v180 = bsl_r(v178, splat(0u32 as u32), bsl_r(v177, splat(1u32 as u32), v154));
					v181 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v180, a30, a31, a27);
					v182 = v155.wrapping_add(v181);
					v184 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v174.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v185 = and_r(v5, v184);
					v186 = bic_r(v5, v184);
					v188 = bsl_r(v186, splat(0u32 as u32), bsl_r(v185, splat(1u32 as u32), v156));
					v189 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v188, a30, a31, a27);
					v190 = v157.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v194 = v152.wrapping_add(a31);
						if v191 {
							if ((v194 < 64u32)) {
								(v152, v153, v154, v155, v156, v157) = (v194, v174, v180, v182, v188, v190);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v89 {
					v202 = (((cx.fp as u64).wrapping_add(36352).wrapping_add(0u64).wrapping_add(first(&v88) as u64 * 64)) as *const u64).read_unaligned();
					v203 = (((cx.fp as u64).wrapping_add(36352).wrapping_add(28u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					v204 = 4u32.wrapping_mul(v85);
					(((v202.wrapping_add(((v203.wrapping_add(v204) as u64))) as u64)) as *mut u32).write_unaligned(v182);
					v209 = (((cx.fp as u64).wrapping_add(36352).wrapping_add(32u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					(((v202.wrapping_add(((v209.wrapping_add(v204) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe fn i46dd3ce9e4dbeb62(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(105984);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v116 = fla((cx.fp as u64).wrapping_add(26624), 208);
				id81373ae67bac637(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v70, v73, true);
				v118 = fla((cx.fp as u64).wrapping_add(108544), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(108544), &v103, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v103, 208);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26624).wrapping_add(184u64)) as *const u8, iota(0), 208);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
				v125 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(92160), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(92160), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v103, 64);
				v134 = (((v126 as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v134);
				v136 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v138 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v138);
				v140 = fla((cx.fp as u64).wrapping_add(89088), 64);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v142 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v103);
				v145 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ieb56562c25f510a5(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v139, v115, v144);
				v147 = fla((cx.fp as u64).wrapping_add(114688), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(114688), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v151 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v153 = lda_u32(add64(v151, splat64(0u64 as u64)), v103);
				v155 = clt_r(v84, v153);
				v156 = and_r(v103, v155);
				v157 = any(&v156);
				if v157 {
					iee291433a8975be9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v156, v115, v125, v84);
					ibcabae2d79dc991a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v156, v115, v125, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v164 = fla((cx.fp as u64).wrapping_add(44288), 216);
				i449e386843d53b48(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v115);
				v166 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(104448), &v103, 216);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(44288)) as *const u8, iota(0), 216);
				v169 = fla((cx.fp as u64).wrapping_add(51200), 216);
				i449e386843d53b48(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(104448), &v103, 216);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v176 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v178 = lda_u32(add64(v176, splat64(4u64 as u64)), v103);
				v181 = clt_r(v84, mul_r(v174, v178));
				v182 = and_r(v103, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((cx.fp as u64).wrapping_add(58112), 472);
					ie0785a07e0edb1f5(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v182, v115, v135);
					v187 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(58112), (cx.fp as u64).wrapping_add(125952), &v182, 472);
					if5d19d1f93454d15(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v182, v135, v136, v185, v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v192 = ie4e193f173181023(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v122);
			cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
			v194 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
			v196 = lda_u32(add64(v194, splat64(4u64 as u64)), v103);
			v199 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v196, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v201, v202) = (v103, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v203 = any(&v201);
					if v203 {
						v212 = clt_r(v202, v199);
						v213 = and_r(v201, v212);
						v214 = any(&v213);
						if v214 {
							v218 = bsl_r(v213, mul_r(v202, splat(2u32 as u32)), v202);
							(v201, v202) = (v213, v218);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v207 = clt_r(v84, mul_r(v192, v202));
				v208 = and_r(v103, v207);
				v209 = any(&v208);
				if v209 {
					v221 = fla((cx.fp as u64).wrapping_add(73216), 472);
					ie0785a07e0edb1f5(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v208, v115, v135);
					v223 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(73216), (cx.fp as u64).wrapping_add(125952), &v208, 472);
					ib6d70ad8d21ae60e(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v208, v115, v135, v221, v84);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

