//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_ranges_inner`, called.
pub(super) unsafe fn i262ee4b933062e47(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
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
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	v6 = k;
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(100864);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia45dc6882e711f5e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v6, a5, a3, a27);
	v56 = ceq_r(v54, splat(4294967295u32 as u32));
	v57 = and_r(v6, v56);
	v58 = bic_r(v6, v57);
	v59 = any(&v58);
	if v59 {
		'b5: {
			v61 = (words2(v54)[first(&v58) & 7] as u32);
			v62 = i1742a06651263f0e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v58, a5, a3, v61);
			v64 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
			v65 = mul_r(v54, v64);
			v68 = add64(splat64(a1 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v70 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
			v73 = add64(splat64(a2 as u64), cat_w(mul_r(v54, v70), R([vdupq_n_u32(0); 2])));
			v77 = mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v79 = mul64(cat_w(v77, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v80 = add64(splat64(a4 as u64), v79);
			v81 = add64(splat64(a5 as u64), v79);
			v84 = add_r(mul_r(sub_r(splat(a27 as u32), v62), splat(8u32 as u32)), a28);
			v85 = lda_u32(a3, v58);
			v90 = lda_u32(add64(v80, mul64(cat_w(add_r(splat(0u32 as u32), v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
			v91 = cge_r(v84, v90);
			v92 = v91;
			v93 = bic_r(v58, v92);
			v94 = any(&v93);
			if v94 {
				v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v77), 4);
				v99 = cne_r(v98, splat(0u32 as u32));
				v100 = v99;
				v101 = bic_r(v93, v100);
				v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v77), 4);
				v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
				v109 = v106;
				break 'b5;
			} else {
				v109 = v91;
				break 'b5;
			}
		}
		v110 = v109;
		v111 = and_r(v58, v110);
		v112 = orr_r(v57, v111);
		v113 = bic_r(v58, v112);
		v114 = any(&v113);
		if v114 {
			'b10: {
				v116 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v117 = fla((cx.fp as u64).wrapping_add(26880), 216);
				v118 = (l64(v68)[first(&v113) & 7] as u64);
				v119 = (l64(v73)[first(&v113) & 7] as u64);
				i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v118, v119, false);
				v121 = fla((cx.fp as u64).wrapping_add(103936), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(103936), &v113, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v113, 216);
				v125 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v126 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v127 = add64(v68, splat64(4u64 as u64));
				v128 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v113, v65), 4);
				v129 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v128);
				v130 = fla((cx.fp as u64).wrapping_add(35840), 64);
				v131 = (l64(v129)[first(&v113) & 7] as u64);
				v133 = eq64(v129, splat64(v131 as u64));
				v134 = bic_r(v113, v133);
				v135 = any(&v134);
				if v135 {
					i733eb910f36ffe1b(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v129, v125);
					v139 = fla((cx.fp as u64).wrapping_add(87040), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87040), &v113, 64);
					break 'b10;
				} else {
					i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v131, v125);
					v143 = fla((cx.fp as u64).wrapping_add(87040), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87040), &v113, 64);
					break 'b10;
				}
			}
			'b13: {
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v113, 64);
				v148 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v149 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v113, v65), 4);
				v150 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v149);
				v151 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v153 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v113, v65), 4);
				v154 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v153);
				v155 = fla((cx.fp as u64).wrapping_add(83968), 64);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v113, 64);
				v157 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(4u64 as u64)), v113);
				v160 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v154, v116, v159);
				v162 = fla((cx.fp as u64).wrapping_add(110080), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110080), &v113, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v113, 104);
				v166 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v169 = fla((cx.fp as u64).wrapping_add(83968), 216);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(19968), &v113, 216);
				v171 = fla((cx.fp as u64).wrapping_add(84152), 216);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v113);
				v177 = clt_r(v84, add_r(v174, splat(8u32 as u32)));
				v178 = and_r(v113, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(44800), 288);
					ic85c6202f2d4dcf6(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v178, v116, v150);
					v183 = fla((cx.fp as u64).wrapping_add(109056), 288);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(109056), &v178, 288);
					i1679e4e3b5873743(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v178, v150, v151, v181, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(54016), 216);
			i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v116);
			v190 = fla((cx.fp as u64).wrapping_add(99840), 216);
			cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(99840), &v113, 216);
			v192 = ld_u32(((cx.fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
			v193 = fla((cx.fp as u64).wrapping_add(60928), 216);
			i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v116);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(99840), &v113, 216);
			v197 = ld_u32(((cx.fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v198 = add_r(v192, v197);
			cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v113, 64);
			v200 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
			v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v113);
			v205 = clt_r(v84, mul_r(v198, v202));
			v206 = and_r(v113, v205);
			v207 = any(&v206);
			if v207 {
				v209 = fla((cx.fp as u64).wrapping_add(67840), 480);
				i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v206, v116, v150);
				v211 = fla((cx.fp as u64).wrapping_add(121344), 480);
				cpyb((cx.fp as u64).wrapping_add(67840), (cx.fp as u64).wrapping_add(121344), &v206, 480);
				v214 = lda_u32(add64(v148, splat64(36u64 as u64)), v206);
				v216 = cne_r(v214, splat(0u32 as u32));
				v217 = bic_r(v206, v216);
				ia6c75aeff30551e4(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v206, v150, v151, v209, bsl_r(v217, v166, v168), v84);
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

/// `wave_seed_open`'s chunk of every lane.
pub(super) unsafe fn i2658c65ef2c98c7a(cx: Cx) {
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
	i23ef71d6b6df5009(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn i267917eb62b1b8b7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `k0_nodes`, called.
pub(super) unsafe fn i26ac7311bc375a2f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `clif_rel_group`, called.
pub(super) unsafe fn i26df07c3fba1f1ee(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `chains_count_inner`, called.
pub(super) unsafe fn i274839cc3183d576(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v98, v76, 11u32, cat_w(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 2]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				v123 = fla((cx.fp as u64).wrapping_add(19968), 216);
				i9201864eba557e73(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, splat64(v51 as u64), splat64(v68 as u64));
				v125 = fla((cx.fp as u64).wrapping_add(42496), 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(42496), &v119, 216);
				v128 = (((v65.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v129 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v51, v128);
				i020f09902d4ad3ca(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v123, splat64(v129 as u64), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `delta_start`, called.
pub(super) unsafe fn i27583efa86f48bff(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v14);
			'l3: loop {
				'b7: {
					v21 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v19, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v19, v68, v55, v20);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v19, 4294967295u32, v55, v20);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v45, v48);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v10, 0u32, v14);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `cache_index_room`, called.
pub(super) unsafe fn i275aaaae5514b05e(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `src_diff`, called.
pub(super) unsafe fn i2777b6ce8cb5e425(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: i32;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v63: R<2>;
	let mut v79: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0i32;
		v13 = add64(a0, splat64(176u64 as u64));
		v14 = lda_u64(v13, v1);
		v16 = ne64(v14, splat64(0u64 as u64));
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(v13, v17);
			v22 = lda_u64(add64(v20, splat64(600u64 as u64)), v17);
			v28 = lda_u32(add64(v20, add64(v22, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v17);
			(v31, v32) = (v17, v28);
			break 'b3;
		} else {
			(v31, v32) = (v5, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			'b11: {
				v36 = fla((cx.fp as u64).wrapping_add(7168), 4);
				v37 = fla((cx.fp as u64).wrapping_add(7424), 1);
				v38 = fla((cx.fp as u64).wrapping_add(10240), 80);
				i6fc1f28735150c8e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, a1, v36, v37);
				v40 = fla((cx.fp as u64).wrapping_add(29696), 80);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29696), &v33, 80);
				v43 = ld_u64(((cx.fp as u64).wrapping_add(10240).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v45 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v47 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(10240).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v48 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v49 = v48;
				v50 = bic_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b12: {
						v56 = v47;
						v57 = and_r(v50, v56);
						v58 = bic_r(v50, v56);
						v59 = any(&v57);
						if v59 {
							v65 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
							v66 = sub_r(v65, v45);
							v68 = lda_u64(add64(v43, splat64(600u64 as u64)), v57);
							v74 = lda_u32(add64(v43, add64(v68, cat_w(mul_r(splat(4u32 as u32), v66), R([vdupq_n_u32(0); 2])))), v57);
							v77 = v74;
							break 'b12;
						} else {
							v77 = splat(v7 as u32);
							break 'b12;
						}
					}
					v79 = bsl_r(v50, bsl_r(v58, splat((1i64 as i32) as u32), v77), splat((-1i64 as i32) as u32));
					v62 = v79;
					break 'b11;
				} else {
					v62 = splat((-1i64 as i32) as u32);
					break 'b11;
				}
			}
			v63 = bsl_r(v33, v62, v32);
			v54 = v63;
			break 'b8;
		} else {
			v54 = v32;
			break 'b8;
		}
	}
	return v54;
}

/// `enc_forms`, called.
pub(super) unsafe fn i2799fd9fe30ef827(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = ieaa9b823e447ac0d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v25, a1, v34, a2);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `k0_walk`, called.
#[inline(never)]
pub(super) unsafe fn i27aa6c6b632bfd83(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v17: u32;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v76: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: u64;
	let mut v205: i64;
	let mut v206: i64;
	let mut v207: i64;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v265: u64;
	let mut v266: u64;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v321: i64;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v332: bool;
	let mut v752: u64;
	let mut v753: u64;
	let mut v754: R<2>;
	let mut v755: u64;
	let mut v756: u64;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v359: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v372: u64;
	let mut v373: u64;
	let mut v374: u64;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v416: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v427: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v400: i64;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v469: u64;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v477: i64;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v679: i64;
	let mut v680: R<4>;
	let mut v681: i64;
	let mut v683: i64;
	let mut v685: u64;
	let mut v687: R<2>;
	let mut v690: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v695: R<2>;
	let mut v696: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v528: bool;
	let mut v705: u32;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v541: i64;
	let mut v542: R<4>;
	let mut v543: i64;
	let mut v545: i64;
	let mut v547: u64;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v662: i64;
	let mut v663: R<4>;
	let mut v664: i64;
	let mut v667: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v594: i64;
	let mut v595: R<4>;
	let mut v596: i64;
	let mut v598: i64;
	let mut v600: u64;
	let mut v602: R<2>;
	let mut v605: R<2>;
	let mut v722: i64;
	let mut v723: i64;
	let mut v726: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v610: R<2>;
	let mut v611: u32;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v739: u32;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v637: i64;
	let mut v638: i64;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v654: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v57 = if1ec6e3f10d6db36(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v57 {
			v59 = i114be2ce08567922(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v76 = v59;
			break 'b3;
		} else {
			'b6: {
				v61 = a0.wrapping_add(24u64);
				v62 = (((v61 as u64)) as *const u64).read_unaligned();
				v63 = a0.wrapping_add(8u64);
				v64 = (((v63 as u64)) as *const u64).read_unaligned();
				v65 = a0.wrapping_add(40u64);
				v66 = (((v63 as u64)) as *const u64).read_unaligned();
				v67 = i76b59c340849040b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v64, v65, v66, a2);
				v72 = (((v62.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v67)) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((v72 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v81, v82, v83) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v81, v82, v83) = (v1, v6, v17);
					break 'b6;
				}
			}
			v84 = any(&v81);
			if v84 {
				v86 = (((v63 as u64)) as *const u64).read_unaligned();
				v87 = (((v63 as u64)) as *const u64).read_unaligned();
				v88 = i45c6074e50f72dfb(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v81, v86, v65, v87, splat(a2 as u32));
				(v91, v92, v93, v94) = (v81, v88, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v95 = any(&v91);
						if v95 {
							v106 = cne_r(v92, splat(4294967295u32 as u32));
							v107 = and_r(v91, v106);
							v108 = any(&v107);
							if v108 {
								v111 = (((v61 as u64)) as *const u64).read_unaligned();
								v112 = (((v63 as u64)) as *const u64).read_unaligned();
								v113 = (((v63 as u64)) as *const u64).read_unaligned();
								v114 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v107, v112, v65, v113, v92);
								v116 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v114));
								v119 = ld_u32((0u64.wrapping_add((v111 as u64))) as *const u8, ix_on(v107, v116), 1);
								v124 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v119, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v125 = and_r(v107, v124);
								v127 = ceq_r(v93, splat(0u32 as u32));
								v128 = bic_r(v125, v127);
								v130 = bsl_r(v125, bsl_r(v128, v94, v92), v94);
								v132 = bsl_r(v125, add_r(v93, splat(1u32 as u32)), v93);
								v133 = bic_r(v107, v82);
								v134 = any(&v133);
								if v134 {
									v137 = (((v63 as u64)) as *const u64).read_unaligned();
									v138 = (((v63 as u64)) as *const u64).read_unaligned();
									v139 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v137, v65, v138, v92);
									v140 = (((v63 as u64)) as *const u64).read_unaligned();
									v141 = (((v63 as u64)) as *const u64).read_unaligned();
									v142 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v140, v65, v141, splat(a2 as u32));
									v144 = clt_r(v139, v142);
									v145 = bic_r(v133, v144);
									v146 = bsl_r(v145, splat(4294967295u32 as u32), v139);
									(v91, v92, v93, v94) = (v133, v146, v132, v130);
									continue 'l9;
								} else {
									(v97, v98) = (v132, v130);
									break 'b14;
								}
							} else {
								(v97, v98) = (v93, v94);
								break 'b14;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b14;
						}
					}
					'b19: {
						v99 = bic_r(v81, v82);
						v101 = cne_r(v97, splat(1u32 as u32));
						v102 = and_r(v99, v101);
						v103 = any(&v102);
						if v103 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v150 = bsl_r(v102, splat(5u32 as u32), splat(v83 as u32));
							v151 = orr_r(v82, v102);
							(v154, v155) = (v151, v150);
							break 'b19;
						} else {
							(v154, v155) = (v82, splat(v83 as u32));
							break 'b19;
						}
					}
					v156 = bic_r(v99, v154);
					v157 = any(&v156);
					if v157 {
						'b24: {
							v159 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v156, a0, v98, 29u32);
							v161 = cne_r(v159, splat(4294967295u32 as u32));
							v162 = and_r(v156, v161);
							v163 = any(&v162);
							if v163 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v98)[last(&v162)] as u32));
								v167 = bsl_r(v162, splat(6u32 as u32), v155);
								v168 = orr_r(v154, v162);
								(v171, v172) = (v168, v167);
								break 'b24;
							} else {
								(v171, v172) = (v154, v155);
								break 'b24;
							}
						}
						v173 = bic_r(v156, v171);
						v174 = any(&v173);
						if v174 {
							'b29: {
								v176 = i8d6a49b3bc8aa422(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v173, a0, a2, 28u32);
								v178 = cne_r(v176, splat(4294967295u32 as u32));
								v179 = and_r(v173, v178);
								v180 = any(&v179);
								if v180 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v184 = bsl_r(v179, splat(7u32 as u32), v172);
									v185 = orr_r(v171, v179);
									(v188, v189) = (v185, v184);
									break 'b29;
								} else {
									(v188, v189) = (v171, v172);
									break 'b29;
								}
							}
							v190 = bic_r(v173, v188);
							v191 = any(&v190);
							if v191 {
								v193 = (cx.fp as u64).wrapping_add(1792);
								v194 = i51291bce2a6609bb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v190, a0, v98, v193, a3);
								v196 = cne_r(v194, splat(4294967295u32 as u32));
								v197 = and_r(v190, v196);
								v198 = bsl_r(v197, v194, v189);
								v199 = orr_r(v188, v197);
								v200 = bic_r(v190, v199);
								v201 = any(&v200);
								if v201 {
									'b36: {
										v204 = a0.wrapping_add(176u64);
										v205 = (((v204 as u64)) as *const i64).read_unaligned();
										v206 = (a2 as i64);
										v207 = (((v193 as u64)) as *const i64).read_unaligned();
										i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a1, 0u32, splat64(v205 as u64), splat64(v206 as u64), splat64(v207 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v209 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v98, 30u32);
										v211 = cne_r(v209, splat(4294967295u32 as u32));
										v212 = and_r(v200, v211);
										v213 = any(&v212);
										if v213 {
											v216 = i8d97d407599e51db(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v212, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v209, a3);
											v218 = cne_r(v216, splat(4294967295u32 as u32));
											v219 = and_r(v212, v218);
											v220 = bsl_r(v219, v216, v198);
											v221 = orr_r(v199, v219);
											(v224, v225) = (v221, v220);
											break 'b36;
										} else {
											(v224, v225) = (v199, v198);
											break 'b36;
										}
									}
									v226 = bic_r(v200, v224);
									v227 = any(&v226);
									if v227 {
										v229 = i8d6a49b3bc8aa422(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a2, 27u32);
										v231 = ceq_r(v229, splat(4294967295u32 as u32));
										v232 = and_r(v226, v231);
										v233 = bsl_r(v232, splat(4294967295u32 as u32), v225);
										v234 = orr_r(v224, v232);
										v235 = bic_r(v226, v234);
										v236 = any(&v235);
										if v236 {
											'b43: {
												v239 = (((v61 as u64)) as *const u64).read_unaligned();
												v240 = (((v63 as u64)) as *const u64).read_unaligned();
												v241 = (((v63 as u64)) as *const u64).read_unaligned();
												v242 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v235, v240, v65, v241, v229);
												v244 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v242));
												v247 = ld_u32((0u64.wrapping_add((v239 as u64))) as *const u8, ix_on(v235, v244), 1);
												v250 = cne_r(and_r(v247, splat(65535u32 as u32)), splat(23u32 as u32));
												v251 = and_r(v235, v250);
												v252 = any(&v251);
												if v252 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v229)[last(&v251)] as u32));
													v256 = bsl_r(v251, splat(8u32 as u32), v233);
													v257 = orr_r(v234, v251);
													(v260, v261) = (v257, v256);
													break 'b43;
												} else {
													(v260, v261) = (v234, v233);
													break 'b43;
												}
											}
											v262 = bic_r(v235, v260);
											v263 = any(&v262);
											if v263 {
												v265 = (((v63 as u64)) as *const u64).read_unaligned();
												v266 = (((v63 as u64)) as *const u64).read_unaligned();
												v267 = i45c6074e50f72dfb(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v262, v265, v65, v266, v229);
												(v270, v271, v272, v273, v274) = (v262, v267, v260, splat((0i64 as i32) as u32), v261);
												'l46: loop {
													'b51: {
														v275 = any(&v270);
														if v275 {
															v283 = cne_r(v271, splat(4294967295u32 as u32));
															v284 = and_r(v270, v283);
															v285 = any(&v284);
															if v285 {
																'b56: {
																	v288 = i6a830441e6a555e7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v284, a0, v271);
																	v290 = ceq_r(v288, R([vdupq_n_u32(0); 2]));
																	v291 = and_r(v284, v290);
																	v292 = bic_r(v284, v291);
																	v293 = bic_r(v292, v272);
																	v294 = any(&v293);
																	if v294 {
																		'b57: {
																			v297 = (((v61 as u64)) as *const u64).read_unaligned();
																			v298 = (((v63 as u64)) as *const u64).read_unaligned();
																			v299 = (((v63 as u64)) as *const u64).read_unaligned();
																			v300 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v293, v298, v65, v299, v271);
																			v302 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v300));
																			v305 = ld_u32((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v293, v302), 1);
																			v306 = and_r(v305, splat(65535u32 as u32));
																			v308 = ceq_r(v306, splat(25u32 as u32));
																			v309 = and_r(v293, v308);
																			v310 = bic_r(v293, v308);
																			v311 = any(&v309);
																			if v311 {
																				v321 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v322 = i45d58c4e9c49b432(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v309, a0, a1, a2, v273, v321, v271, a3);
																				v324 = cne_r(v322, splat(4294967295u32 as u32));
																				v325 = and_r(v309, v324);
																				v326 = bsl_r(v325, v322, v274);
																				v327 = orr_r(v272, v325);
																				(v330, v331) = (v326, v327);
																				break 'b57;
																			} else {
																				(v330, v331) = (v274, v272);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v332 = any(&v310);
																			if v332 {
																				'b67: {
																					v335 = ceq_r(v306, splat(26u32 as u32));
																					v336 = and_r(v310, v335);
																					v337 = bic_r(v310, v335);
																					v338 = any(&v336);
																					if v338 {
																						'b68: {
																							v350 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v336, a0, v271, 33u32);
																							v352 = ceq_r(v350, splat(4294967295u32 as u32));
																							v353 = and_r(v336, v352);
																							v354 = any(&v353);
																							if v354 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v271)[last(&v353)] as u32));
																								v362 = bsl_r(v353, splat(9u32 as u32), v330);
																								v363 = orr_r(v331, v353);
																								(v366, v367) = (v363, v362);
																								break 'b68;
																							} else {
																								(v366, v367) = (v331, v330);
																								break 'b68;
																							}
																						}
																						v368 = bic_r(v336, v291);
																						v369 = bic_r(v368, v366);
																						v370 = any(&v369);
																						if v370 {
																							'b80: {
																								v372 = (((v61 as u64)) as *const u64).read_unaligned();
																								v373 = (((v63 as u64)) as *const u64).read_unaligned();
																								v374 = (((v63 as u64)) as *const u64).read_unaligned();
																								v375 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v369, v373, v65, v374, v350);
																								v377 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v375));
																								v380 = ld_u32((0u64.wrapping_add((v372 as u64))) as *const u8, ix_on(v369, v377), 1);
																								v383 = cne_r(and_r(v380, splat(65535u32 as u32)), splat(25u32 as u32));
																								v384 = and_r(v369, v383);
																								v385 = any(&v384);
																								if v385 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v350)[last(&v384)] as u32));
																									v389 = bsl_r(v384, splat(10u32 as u32), v367);
																									v390 = orr_r(v366, v384);
																									(v393, v394) = (v390, v389);
																									break 'b80;
																								} else {
																									(v393, v394) = (v366, v367);
																									break 'b80;
																								}
																							}
																							v395 = bic_r(v369, v291);
																							v396 = bic_r(v395, v393);
																							v397 = any(&v396);
																							if v397 {
																								v400 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v401 = i45d58c4e9c49b432(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v396, a0, a1, a2, v273, v400, v350, a3);
																								v403 = cne_r(v401, splat(4294967295u32 as u32));
																								v404 = and_r(v396, v403);
																								v405 = bsl_r(v404, v401, v394);
																								v406 = orr_r(v393, v404);
																								(v357, v358) = (v405, v406);
																								break 'b67;
																							} else {
																								(v357, v358) = (v394, v393);
																								break 'b67;
																							}
																						} else {
																							(v357, v358) = (v367, v366);
																							break 'b67;
																						}
																					} else {
																						(v357, v358) = (v330, v331);
																						break 'b67;
																					}
																				}
																				v359 = any(&v337);
																				if v359 {
																					'b79: {
																						v410 = ceq_r(v306, splat(27u32 as u32));
																						v411 = and_r(v337, v410);
																						v412 = bic_r(v337, v410);
																						v413 = any(&v411);
																						if v413 {
																							'b81: {
																								v416 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v411, a0, v271, 35u32);
																								v418 = ceq_r(v416, splat(4294967295u32 as u32));
																								v419 = and_r(v411, v418);
																								v420 = any(&v419);
																								if v420 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v271)[last(&v419)] as u32));
																									v430 = bsl_r(v419, splat(11u32 as u32), v357);
																									v431 = orr_r(v358, v419);
																									(v434, v435) = (v431, v430);
																									break 'b81;
																								} else {
																									(v434, v435) = (v358, v357);
																									break 'b81;
																								}
																							}
																							v436 = bic_r(v411, v291);
																							v437 = bic_r(v436, v434);
																							v438 = any(&v437);
																							if v438 {
																								'b90: {
																									v440 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v437, a0, v271, 36u32);
																									v442 = ceq_r(v440, splat(4294967295u32 as u32));
																									v443 = bic_r(v437, v442);
																									v444 = any(&v443);
																									if v444 {
																										v447 = (((v61 as u64)) as *const u64).read_unaligned();
																										v448 = (((v63 as u64)) as *const u64).read_unaligned();
																										v449 = (((v63 as u64)) as *const u64).read_unaligned();
																										v450 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v443, v448, v65, v449, v440);
																										v452 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v450));
																										v455 = ld_u32((0u64.wrapping_add((v447 as u64))) as *const u8, ix_on(v443, v452), 1);
																										v457 = bsl_r(v443, and_r(v455, splat(65535u32 as u32)), splat(0u32 as u32));
																										v460 = v457;
																										break 'b90;
																									} else {
																										v460 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v461 = ceq_r(v460, splat(31u32 as u32));
																									v463 = orr_r(v461, ceq_r(v460, splat(32u32 as u32)));
																									v464 = v463;
																									v465 = and_r(v437, v464);
																									v466 = any(&v465);
																									if v466 {
																										v469 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																										v471 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v416));
																										v474 = ld_u32((0u64.wrapping_add((v469 as u64))) as *const u8, ix_on(v465, v471), 1);
																										v475 = cat_w(v474, R([vdupq_n_u32(0); 2]));
																										v477 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v479 = bsl_r(v465, eq64(v475, splat64(v477 as u64)), v463);
																										v482 = v479;
																										break 'b93;
																									} else {
																										v482 = v463;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v483 = v482;
																									v484 = and_r(v437, v483);
																									v485 = any(&v484);
																									if v485 {
																										'b99: {
																											v487 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v271, 34u32);
																											v489 = ceq_r(v487, splat(4294967295u32 as u32));
																											v490 = and_r(v484, v489);
																											v491 = any(&v490);
																											if v491 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v271)[last(&v490)] as u32));
																												v503 = bsl_r(v490, splat(12u32 as u32), v435);
																												v504 = orr_r(v434, v490);
																												(v507, v508) = (v504, v503);
																												break 'b99;
																											} else {
																												(v507, v508) = (v434, v435);
																												break 'b99;
																											}
																										}
																										v509 = bic_r(v484, v291);
																										v510 = bic_r(v509, v507);
																										v511 = any(&v510);
																										if v511 {
																											'b111: {
																												v513 = v461;
																												v514 = and_r(v510, v513);
																												v515 = bic_r(v510, v513);
																												v516 = any(&v514);
																												if v516 {
																													'b114: {
																														v519 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v514, a0, v440, 39u32);
																														v521 = ceq_r(v519, splat(4294967295u32 as u32));
																														v522 = and_r(v514, v521);
																														v523 = any(&v522);
																														if v523 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v440)[last(&v522)] as u32));
																															v531 = bsl_r(v522, splat(16u32 as u32), v508);
																															v532 = orr_r(v507, v522);
																															(v535, v536) = (v532, v531);
																															break 'b114;
																														} else {
																															(v535, v536) = (v507, v508);
																															break 'b114;
																														}
																													}
																													v537 = bic_r(v514, v291);
																													v538 = bic_r(v537, v535);
																													v539 = any(&v538);
																													if v539 {
																														v541 = (((v204 as u64)) as *const i64).read_unaligned();
																														v542 = sx64(v273);
																														v543 = ((-1i64 as i32) as i64);
																														v545 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v547 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																														v549 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v519));
																														v552 = ld_u32((0u64.wrapping_add((v547 as u64))) as *const u8, ix_on(v538, v549), 1);
																														i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a1, 1u32, splat64(v541 as u64), splat64(v206 as u64), v542, splat64(v543 as u64), splat64(v545 as u64), cat_w(v552, R([vdupq_n_u32(0); 2])));
																														v555 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a0, v440, 30u32);
																														v557 = cne_r(v555, splat(4294967295u32 as u32));
																														v558 = and_r(v538, v557);
																														v559 = any(&v558);
																														if v559 {
																															v562 = i8d97d407599e51db(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v558, a0, a1, splat(a2 as u32), v273, v555, a3);
																															v564 = cne_r(v562, splat(4294967295u32 as u32));
																															v565 = and_r(v558, v564);
																															v566 = bsl_r(v565, v562, v536);
																															v567 = orr_r(v535, v565);
																															(v526, v527) = (v566, v567);
																															break 'b111;
																														} else {
																															(v526, v527) = (v536, v535);
																															break 'b111;
																														}
																													} else {
																														(v526, v527) = (v536, v535);
																														break 'b111;
																													}
																												} else {
																													(v526, v527) = (v508, v507);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v528 = any(&v515);
																												if v528 {
																													'b127: {
																														v570 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v515, a0, v440, 35u32);
																														v572 = ceq_r(v570, splat(4294967295u32 as u32));
																														v573 = and_r(v515, v572);
																														v574 = any(&v573);
																														if v574 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v440)[last(&v573)] as u32));
																															v584 = bsl_r(v573, splat(17u32 as u32), v526);
																															v585 = orr_r(v527, v573);
																															(v588, v589) = (v585, v584);
																															break 'b127;
																														} else {
																															(v588, v589) = (v527, v526);
																															break 'b127;
																														}
																													}
																													v590 = bic_r(v515, v291);
																													v591 = bic_r(v590, v588);
																													v592 = any(&v591);
																													if v592 {
																														v594 = (((v204 as u64)) as *const i64).read_unaligned();
																														v595 = sx64(v273);
																														v596 = ((-1i64 as i32) as i64);
																														v598 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v600 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																														v602 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v570));
																														v605 = ld_u32((0u64.wrapping_add((v600 as u64))) as *const u8, ix_on(v591, v602), 1);
																														i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v591, a1, 1u32, splat64(v594 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v598 as u64), cat_w(v605, R([vdupq_n_u32(0); 2])));
																														if v592 {
																															(v610, v611, v612, v613) = (v591, 0u32, v589, v588);
																															'l138: loop {
																																'b145: {
																																	if ((v611 == 0u32)) {
																																		v620 = 34u32;
																																		break 'b145;
																																	} else {
																																		v620 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v621 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v610, a0, v440, v620);
																																	v623 = ceq_r(v621, splat(4294967295u32 as u32));
																																	v624 = and_r(v610, v623);
																																	v625 = any(&v624);
																																	if v625 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words2(v440)[last(&v624)] as u32));
																																		v628 = bsl_r(v624, splat(18u32 as u32), v612);
																																		v629 = orr_r(v613, v624);
																																		(v632, v633) = (v629, v628);
																																		break 'b150;
																																	} else {
																																		(v632, v633) = (v613, v612);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v634 = bic_r(v610, v632);
																																	v635 = any(&v634);
																																	if v635 {
																																		v637 = (((v204 as u64)) as *const i64).read_unaligned();
																																		v638 = (v611 as i64);
																																		i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a1, 2u32, splat64(v637 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v638 as u64), cat_w(v621, R([vdupq_n_u32(0); 2])));
																																		v641 = i330f4bb30b44a2fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a0, a1, v621, a3);
																																		v643 = cne_r(v641, splat(4294967295u32 as u32));
																																		v644 = and_r(v634, v643);
																																		v645 = bsl_r(v644, v641, v633);
																																		v646 = orr_r(v632, v644);
																																		(v649, v650) = (v646, v645);
																																		break 'b153;
																																	} else {
																																		(v649, v650) = (v632, v633);
																																		break 'b153;
																																	}
																																}
																																v651 = bic_r(v610, v649);
																																v652 = any(&v651);
																																if v652 {
																																	v654 = v611.wrapping_add(1u32);
																																	if v652 {
																																		if ((v654 < 2u32)) {
																																			(v610, v611, v612, v613) = (v651, v654, v650, v649);
																																			continue 'l138;
																																		} else {
																																			(v577, v578) = (v649, v650);
																																			break 'b122;
																																		}
																																	} else {
																																		(v577, v578) = (v649, v650);
																																		break 'b122;
																																	}
																																} else {
																																	(v577, v578) = (v649, v650);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v577, v578) = (v588, v589);
																															break 'b122;
																														}
																													} else {
																														(v577, v578) = (v588, v589);
																														break 'b122;
																													}
																												} else {
																													(v577, v578) = (v527, v526);
																													break 'b122;
																												}
																											}
																											v579 = bic_r(v510, v291);
																											v580 = bic_r(v579, v577);
																											v581 = any(&v580);
																											if v581 {
																												v662 = (((v204 as u64)) as *const i64).read_unaligned();
																												v663 = sx64(v273);
																												v664 = ((-1i64 as i32) as i64);
																												i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a1, 2u32, splat64(v662 as u64), splat64(v206 as u64), v663, splat64(v664 as u64), splat64(v664 as u64), cat_w(v487, R([vdupq_n_u32(0); 2])));
																												v667 = i330f4bb30b44a2fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a0, a1, v487, a3);
																												v669 = cne_r(v667, splat(4294967295u32 as u32));
																												v670 = and_r(v580, v669);
																												v671 = bsl_r(v670, v667, v578);
																												v672 = orr_r(v577, v670);
																												v673 = bic_r(v580, v672);
																												v675 = bsl_r(v673, add_r(v273, splat((1i64 as i32) as u32)), v273);
																												v676 = orr_r(v291, v673);
																												(v494, v495, v496, v497) = (v676, v672, v675, v671);
																												break 'b98;
																											} else {
																												(v494, v495, v496, v497) = (v291, v577, v273, v578);
																												break 'b98;
																											}
																										} else {
																											(v494, v495, v496, v497) = (v291, v507, v273, v508);
																											break 'b98;
																										}
																									} else {
																										(v494, v495, v496, v497) = (v291, v434, v273, v435);
																										break 'b98;
																									}
																								}
																								v498 = bic_r(v437, v494);
																								v499 = bic_r(v498, v495);
																								v500 = any(&v499);
																								if v500 {
																									v679 = (((v204 as u64)) as *const i64).read_unaligned();
																									v680 = sx64(v496);
																									v681 = ((-1i64 as i32) as i64);
																									v683 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v685 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																									v687 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v416));
																									v690 = ld_u32((0u64.wrapping_add((v685 as u64))) as *const u8, ix_on(v499, v687), 1);
																									i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v499, a1, 1u32, splat64(v679 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v683 as u64), cat_w(v690, R([vdupq_n_u32(0); 2])));
																									if v500 {
																										(v695, v696, v697, v698) = (v499, 0u32, v497, v495);
																										'l108: loop {
																											'b117: {
																												if ((v696 == 0u32)) {
																													v705 = 34u32;
																													break 'b117;
																												} else {
																													v705 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v706 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v695, a0, v271, v705);
																												v708 = ceq_r(v706, splat(4294967295u32 as u32));
																												v709 = and_r(v695, v708);
																												v710 = any(&v709);
																												if v710 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words2(v271)[last(&v709)] as u32));
																													v713 = bsl_r(v709, splat(12u32 as u32), v697);
																													v714 = orr_r(v698, v709);
																													(v717, v718) = (v714, v713);
																													break 'b130;
																												} else {
																													(v717, v718) = (v698, v697);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v719 = bic_r(v695, v717);
																												v720 = any(&v719);
																												if v720 {
																													v722 = (((v204 as u64)) as *const i64).read_unaligned();
																													v723 = (v696 as i64);
																													i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a1, 2u32, splat64(v722 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v723 as u64), cat_w(v706, R([vdupq_n_u32(0); 2])));
																													v726 = i330f4bb30b44a2fa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a0, a1, v706, a3);
																													v728 = cne_r(v726, splat(4294967295u32 as u32));
																													v729 = and_r(v719, v728);
																													v730 = bsl_r(v729, v726, v718);
																													v731 = orr_r(v717, v729);
																													(v734, v735) = (v731, v730);
																													break 'b137;
																												} else {
																													(v734, v735) = (v717, v718);
																													break 'b137;
																												}
																											}
																											v736 = bic_r(v695, v734);
																											v737 = any(&v736);
																											if v737 {
																												v739 = v696.wrapping_add(1u32);
																												if v737 {
																													if ((v739 < 2u32)) {
																														(v695, v696, v697, v698) = (v736, v739, v735, v734);
																														continue 'l108;
																													} else {
																														(v423, v424, v425, v426) = (v494, v735, v734, v496);
																														break 'b79;
																													}
																												} else {
																													(v423, v424, v425, v426) = (v494, v735, v734, v496);
																													break 'b79;
																												}
																											} else {
																												(v423, v424, v425, v426) = (v494, v735, v734, v496);
																												break 'b79;
																											}
																										}
																									} else {
																										(v423, v424, v425, v426) = (v494, v497, v495, v496);
																										break 'b79;
																									}
																								} else {
																									(v423, v424, v425, v426) = (v494, v497, v495, v496);
																									break 'b79;
																								}
																							} else {
																								(v423, v424, v425, v426) = (v291, v435, v434, v273);
																								break 'b79;
																							}
																						} else {
																							(v423, v424, v425, v426) = (v291, v357, v358, v273);
																							break 'b79;
																						}
																					}
																					v427 = any(&v412);
																					if v427 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words2(v271)[last(&v412)] as u32));
																						v748 = bsl_r(v412, splat(13u32 as u32), v424);
																						v749 = orr_r(v425, v412);
																						(v341, v342, v343, v344) = (v423, v749, v426, v748);
																						break 'b64;
																					} else {
																						(v341, v342, v343, v344) = (v423, v425, v426, v424);
																						break 'b64;
																					}
																				} else {
																					(v341, v342, v343, v344) = (v291, v358, v273, v357);
																					break 'b64;
																				}
																			} else {
																				(v341, v342, v343, v344) = (v291, v331, v273, v330);
																				break 'b64;
																			}
																		}
																		v345 = bic_r(v293, v341);
																		v346 = bic_r(v345, v342);
																		v348 = bsl_r(v346, add_r(v343, splat((1i64 as i32) as u32)), v343);
																		(v314, v315, v316) = (v342, v348, v344);
																		break 'b56;
																	} else {
																		(v314, v315, v316) = (v272, v273, v274);
																		break 'b56;
																	}
																}
																v317 = bic_r(v284, v314);
																v318 = any(&v317);
																if v318 {
																	v752 = (((v63 as u64)) as *const u64).read_unaligned();
																	v753 = (((v63 as u64)) as *const u64).read_unaligned();
																	v754 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v752, v65, v753, v271);
																	v755 = (((v63 as u64)) as *const u64).read_unaligned();
																	v756 = (((v63 as u64)) as *const u64).read_unaligned();
																	v757 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v755, v65, v756, v229);
																	v759 = clt_r(v754, v757);
																	v760 = bic_r(v317, v759);
																	v761 = bsl_r(v760, splat(4294967295u32 as u32), v754);
																	(v270, v271, v272, v273, v274) = (v317, v761, v314, v315, v316);
																	continue 'l46;
																} else {
																	(v277, v278) = (v314, v316);
																	break 'b51;
																}
															} else {
																(v277, v278) = (v272, v274);
																break 'b51;
															}
														} else {
															(v277, v278) = (v272, v274);
															break 'b51;
														}
													}
													v279 = bic_r(v262, v277);
													v280 = bsl_r(v279, splat(4294967295u32 as u32), v278);
													v76 = v280;
													break 'b3;
												}
											} else {
												v76 = v261;
												break 'b3;
											}
										} else {
											v76 = v233;
											break 'b3;
										}
									} else {
										v76 = v225;
										break 'b3;
									}
								} else {
									v76 = v198;
									break 'b3;
								}
							} else {
								v76 = v189;
								break 'b3;
							}
						} else {
							v76 = v172;
							break 'b3;
						}
					} else {
						v76 = v155;
						break 'b3;
					}
				}
			} else {
				v76 = splat(v83 as u32);
				break 'b3;
			}
		}
	}
	return v76;
}

/// `wave_head_clear_inner`, called.
pub(super) unsafe fn i27bd6a823002e543(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<2>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<2>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words2(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_free_count`, called.
pub(super) unsafe fn i2811403eeb556e3d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `ic_lower_bound`, called.
pub(super) unsafe fn i282f60a35053db8f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i3c4f8265be5a379c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `ord_a0`, called.
pub(super) unsafe fn i29048e5198a71787(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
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
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `wave_seed_open_items`'s chunk of every lane.
pub(super) unsafe fn i29154f58104ed2ff(cx: Cx) {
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
	id81da92b5031f02b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe fn i2923293e75fe40e3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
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
			i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			idff5dd5c1f0c041b(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v115, v76);
			return ;
		} else {
			return ;
		}
	}
}

