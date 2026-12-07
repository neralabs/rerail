//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i60c0c6968f8e17c3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v180: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: u32;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v202: R<4>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(82944);
	ifda0216f638d56dc(cx, fp.wrapping_add(66048), v5, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = ic2c17aa8155b9af3(cx, fp.wrapping_add(66048), v5, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = ib9bd12cf59c960a7(cx, fp.wrapping_add(66048), v5, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v5, v103);
			v105 = bic_r(v5, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(86016);
					ibee455cb5e74e79b(cx, fp.wrapping_add(66048), v105, v55, v70, v73, true, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = if4efe24dd03617c6(cx, fp.wrapping_add(66048), v105, v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(69120);
					i7c01ab7a53887ba9(cx, fp.wrapping_add(66048), v105, v117, v114, v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = if4efe24dd03617c6(cx, fp.wrapping_add(66048), v105, v55, v129);
					v132 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v133 = if4efe24dd03617c6(cx, fp.wrapping_add(66048), v105, v55, v132);
					v134 = fla((fp as u64).wrapping_add(66048), 64);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79872);
					ic5e057b97ffab36b(cx, fp.wrapping_add(66048), v105, splat64(v133 as u64), v108, v138, v140.wrapping_sub(v141));
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v153 = lda_u32_o(add64(v151, splat64(0u64 as u64)), v105);
					v155 = lda_u32_o(add64(v124, splat64(24u64 as u64)), v105);
					v157 = clt_r(v155, v153);
					v158 = bic_r(v105, v157);
					v159 = bsl_r(v158, splat(0u32 as u32), v153);
					v161 = clt_r(v96, v159);
					v162 = and_r(v105, v161);
					v163 = bic_r(v105, v161);
					v164 = any(&v162);
					if v164 {
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(66072), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(66072)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(66092), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(66092)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(68608), 16);
						stj_u64(v162, v168, |j| (((fp as u64).wrapping_add(68608).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v170, |j| (((fp as u64).wrapping_add(68608).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v172, |j| (((fp as u64).wrapping_add(68608).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(45056), 16);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(68608), &v162, 16);
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						i2c15be4cfbd0d171(cx, fp.wrapping_add(66048), v162, v180, v124, 24u32, v124, v186, v128, v185, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 288);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(91136);
					ie3a98a2bd22c32d0(cx, fp.wrapping_add(66048), v163, v108, splat64(v130 as u64), v193.wrapping_sub(v194));
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(88064);
					i0e273c376c559a29(cx, fp.wrapping_add(66048), v163, v139, v192, splat64(v130 as u64), v198.wrapping_sub(v199));
					v202 = fla((fp as u64).wrapping_add(64000), 20);
					v203 = (fp as u64).wrapping_add(64000);
					v204 = (fp as u64).wrapping_add(75776);
					i37c2d5f43ea20e27(cx, fp.wrapping_add(66048), v163, v108, v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 20);
					v208 = fla((fp as u64).wrapping_add(64768), 20);
					v209 = (fp as u64).wrapping_add(64768);
					i37c2d5f43ea20e27(cx, fp.wrapping_add(66048), v163, v108, v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(64768).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					i444270122700e4c1(cx, fp.wrapping_add(66048), v163, v197, v124, 32u32, v145, v147, v149, v219, sub_r(v96, v159));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `delta_tab`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i60d905f70f4b240b(cx: &Cx, fp: *mut u8, k: R<2>, a22: u64) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(3) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a3: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a4: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let mut v0: R<2>;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	v0 = k;
	v26 = (fp as u64).wrapping_add(5632);
	v27 = v26.wrapping_add(8u64);
	v28 = (fp as u64).wrapping_add(11264);
	v29 = (fp as u64).wrapping_add(33280);
	ifbbccf6a6fb51be8(cx, fp.wrapping_add(22528), v0, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	v33 = (fp as u64).wrapping_add(16896);
	v34 = a22.wrapping_add(v33);
	v35 = v34.wrapping_add(8u64);
	core::ptr::copy((v28 as u64) as *const u8, (v35 as u64) as *mut u8, 168);
	(((v34.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `layer_kept`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i60dea7a45ffa72a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u64, a3: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	'b5: {
		v5 = k;
		v82 = fla((fp as u64).wrapping_add(0), 4);
		v83 = (fp as u64).wrapping_add(0);
		v84 = a2.wrapping_sub(v83);
		v85 = add64(v82, splat64(v84 as u64));
		v86 = fla((fp as u64).wrapping_add(0), 4);
		v87 = (fp as u64).wrapping_add(0);
		v88 = a3.wrapping_sub(v87);
		v89 = add64(v86, splat64(v88 as u64));
		v17 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 2]));
		v18 = v17;
		v19 = and_r(v5, v18);
		v20 = bic_r(v5, v19);
		v21 = any(&v20);
		if v21 {
			v23 = lda_u64(a0, v20);
			v25 = lda_u32_o(add64(v23, splat64(220u64 as u64)), v20);
			v26 = ceq_r(v25, splat(0u32 as u32));
			v31 = orr_r(v26, cgt_r(splat(8u32.wrapping_mul(a1.wrapping_add(1u32)) as u32), v25));
			v32 = and_r(v20, v31);
			v33 = orr_r(v19, v32);
			v34 = bic_r(v20, v33);
			v35 = any(&v34);
			if v35 {
				v40 = lda_u64(a0, v34);
				v41 = (!0u32);
				v43 = (((216u32 & v41)) as i64);
				v45 = lda_u32_o(add64(v40, splat64(216u64 as u64)), v34);
				v49 = lo::<2, 4>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((1i64 as i64) as u64))));
				v51 = add_r(v49, splat(8u32.wrapping_mul(a1) as u32));
				v52 = lda_u64(a0, v34);
				v56 = lda_u32_o(add64(v52, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
				v58 = ceq_r(v56, splat(0u32 as u32));
				v59 = and_r(v34, v58);
				v60 = orr_r(v33, v59);
				v61 = bic_r(v34, v60);
				v62 = any(&v61);
				if v62 {
					v65 = lda_u64(a0, v61);
					v67 = cat_w(and_r(v51, splat(v41 as u32)), R([vdupq_n_u32(0); 2]));
					v70 = lda_u32_o(add64(v65, cat_w(v51, R([vdupq_n_u32(0); 2]))), v61);
					{ let v = (lo::<2, 4>(add64(v67, mul64(sx64(v70), splat64((1i64 as i64) as u64))))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = add_r(v76, v56); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v79 = bsl_r(v61, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v38 = v79;
					break 'b5;
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v38;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i60f0c53ab0a6953c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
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
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `chg_parts`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i60fb9c5fcfb8d846(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v0: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v27: u32;
	let mut v28: u32;
	let mut v53: bool;
	let mut v58: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: bool;
	let mut v125: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: bool;
	let mut v78: bool;
	let mut v108: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v154: u32;
	let mut v195: u32;
	let mut v196: u32;
	let mut v197: u32;
	let mut v129: bool;
	let mut v164: u64;
	let mut v165: u32;
	let mut v198: u32;
	let mut v206: u32;
	let mut v185: u32;
	let mut v213: u32;
	let mut v214: u32;
	let mut v224: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v229: u32;
	let mut v234: u64;
	let mut v235: u32;
	let mut v550: u32;
	let mut v242: u32;
	let mut v249: u32;
	let mut v250: u32;
	let mut v252: u32;
	let mut v260: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v270: u32;
	let mut v297: u32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v300: u32;
	let mut v301: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v314: u64;
	let mut v315: u32;
	let mut v317: u64;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: u64;
	let mut v332: u64;
	let mut v333: u32;
	let mut v335: u32;
	let mut v336: u32;
	let mut v338: u32;
	let mut v340: u32;
	let mut v357: u64;
	let mut v358: u32;
	let mut v451: u64;
	let mut v452: u32;
	let mut v458: u32;
	let mut v346: u32;
	let mut v347: u32;
	let mut v348: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v467: u32;
	let mut v468: u32;
	let mut v464: u32;
	let mut v378: u32;
	let mut v379: u32;
	let mut v390: u64;
	let mut v391: u32;
	let mut v394: u32;
	let mut v422: u32;
	let mut v429: u32;
	let mut v469: u32;
	let mut v475: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v493: u32;
	let mut v433: u32;
	let mut v438: u64;
	let mut v439: u32;
	let mut v530: u32;
	let mut v531: u32;
	let mut v536: u64;
	let mut v537: u32;
	let mut v443: u32;
	let mut v541: u32;
	let mut v517: u32;
	let mut v506: u64;
	let mut v507: u32;
	'b4: {
		v0 = k;
		v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v25 = (0u32 < v19);
		if v25 {
			v27 = 0u32;
			'l3: loop {
				v28 = 2u32.wrapping_mul(v22);
				(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v28.wrapping_add(v19.wrapping_mul(2u32)).wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v28.wrapping_add(v19.wrapping_mul(3u32)).wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
				(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v28.wrapping_add(v19.wrapping_mul(6u32)).wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v53 = any(&v0);
				if v53 {
					v58 = v27.wrapping_add(1u32);
					if v53 {
						if ((v58 < v19)) {
							v27 = v58;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'b12: {
		if v25 {
			v66 = 0u32;
			'l11: loop {
				'b19: {
					v68 = 2784u32.wrapping_add(16u32.wrapping_mul(v66));
					v72 = (((v20.wrapping_add(((v68.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v72 == 0u32);
					if v73 {
						v83 = (((v20.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v84 = (v83 > 0u32);
						v87 = v84;
						break 'b19;
					} else {
						v87 = v73;
						break 'b19;
					}
				}
				'b28: {
					if v87 {
						v89 = 2u32.wrapping_mul(v22);
						v97 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v89.wrapping_add(v19.wrapping_mul(0u32)).wrapping_add(v66))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v89.wrapping_add(v19.wrapping_mul(2u32)).wrapping_add(v97))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v78 = any(&v0);
				if v78 {
					v108 = v66.wrapping_add(1u32);
					if v78 {
						if ((v108 < v19)) {
							v66 = v108;
							continue 'l11;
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
	}
	'b21: {
		if v25 {
			v116 = 0u32;
			'l20: loop {
				'b29: {
					v118 = 2784u32.wrapping_add(16u32.wrapping_mul(v116));
					v122 = (((v20.wrapping_add(((v118.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v123 = (v122 == 0u32);
					if v123 {
						v134 = (((v20.wrapping_add(((v118.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v135 = (v134 > 0u32);
						v138 = v135;
						break 'b29;
					} else {
						v138 = v123;
						break 'b29;
					}
				}
				'b40: {
					if ((!v138)) {
						break 'b40;
					} else {
						'b48: {
							v142 = 2u32.wrapping_mul(v22);
							v150 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(v19.wrapping_mul(0u32)).wrapping_add(v116))) as u64))) as u64)) as *const u32).read_unaligned();
							v154 = (((v20.wrapping_add(((v118.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v154 & 2u32)) != 0u32)) {
								v164 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(v19.wrapping_mul(6u32)).wrapping_add(v150))) as u64)));
								v165 = (((v164 as u64)) as *const u32).read_unaligned();
								(((v164 as u64)) as *mut u32).write_unaligned(((v165 | 8u32)));
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if ((((v154 & 1u32)) != 0u32)) {
							v179 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(v19.wrapping_mul(6u32)).wrapping_add(v150))) as u64)));
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							(((v179 as u64)) as *mut u32).write_unaligned(((v180 | 16u32)));
							break 'b40;
						} else {
							break 'b40;
						}
					}
				}
				v129 = any(&v0);
				if v129 {
					v185 = v116.wrapping_add(1u32);
					if v129 {
						if ((v185 < v19)) {
							v116 = v185;
							continue 'l20;
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				} else {
					break 'b21;
				}
			}
		} else {
			break 'b21;
		}
	}
	v125 = any(&v0);
	if v125 {
		if v125 {
			if v25 {
				(v195, v196, v197) = (0u32, 0u32, 0u32);
				'l43: loop {
					'b55: {
						v198 = 2u32.wrapping_mul(v22);
						v206 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v198.wrapping_add(v19.wrapping_mul(0u32)).wrapping_add(v195))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v206 != v195)) {
							(v213, v214) = (v196, v197);
							break 'b55;
						} else {
							v224 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v198.wrapping_add(v19.wrapping_mul(2u32)).wrapping_add(v195))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v224 == 0u32)) {
								(v213, v214) = (v196, v197);
								break 'b55;
							} else {
								v229 = v198.wrapping_add(v19.wrapping_mul(3u32));
								v234 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v229.wrapping_add(v195))) as u64)));
								v235 = (((v234 as u64)) as *const u32).read_unaligned();
								if ((v235 != 4294967295u32)) {
									(v213, v214) = (v196, v197);
									break 'b55;
								} else {
									if v125 {
										(((v234 as u64)) as *mut u32).write_unaligned(v196);
										v242 = v198.wrapping_add(v19.wrapping_mul(4u32));
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v195))) as u64))) as u64)) as *mut u32).write_unaligned(v196);
										v249 = v196.wrapping_add(1u32);
										v250 = v197.wrapping_add(1u32);
										v252 = v198.wrapping_add(v19.wrapping_mul(7u32));
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v252.wrapping_add(v197))) as u64))) as u64)) as *mut u32).write_unaligned(v195);
										v260 = v198.wrapping_add(v19.wrapping_mul(6u32));
										v265 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v195))) as u64)));
										v266 = (((v265 as u64)) as *const u32).read_unaligned();
										(((v265 as u64)) as *mut u32).write_unaligned(((v266 | 1u32)));
										v270 = v198.wrapping_add(v19.wrapping_mul(8u32));
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v195);
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(1u32))) as u64))) as u64)) as *mut u32).write_unaligned(v195);
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(2u32))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
										if v125 {
											(v297, v298, v299) = (1u32, v249, v250);
											'l72: loop {
												'b82: {
													v300 = v297.wrapping_sub(1u32);
													v301 = 4u32.wrapping_mul(v300);
													v307 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301))) as u64))) as u64)) as *const u32).read_unaligned();
													v308 = (fp as u64).wrapping_add(2304);
													v314 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301.wrapping_add(1u32)))) as u64)));
													v315 = (((v314 as u64)) as *const u32).read_unaligned();
													(((v308 as u64)) as *mut u32).write_unaligned(v315);
													v317 = (fp as u64).wrapping_add(2560);
													v323 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301.wrapping_add(2u32)))) as u64)));
													v324 = (((v323 as u64)) as *const u32).read_unaligned();
													(((v317 as u64)) as *mut u32).write_unaligned(v324);
													v326 = (fp as u64).wrapping_add(2816);
													v332 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301.wrapping_add(3u32)))) as u64)));
													v333 = (((v332 as u64)) as *const u32).read_unaligned();
													(((v326 as u64)) as *mut u32).write_unaligned(v333);
													v335 = i1824eff1b31f7efd(cx, fp.wrapping_add(4608), v0, a0, v308, v317, v326);
													v336 = (((v308 as u64)) as *const u32).read_unaligned();
													(((v314 as u64)) as *mut u32).write_unaligned(v336);
													v338 = (((v317 as u64)) as *const u32).read_unaligned();
													(((v323 as u64)) as *mut u32).write_unaligned(v338);
													v340 = (((v326 as u64)) as *const u32).read_unaligned();
													(((v332 as u64)) as *mut u32).write_unaligned(v340);
													if ((v335 != 4294967295u32)) {
														'b79: {
															if ((v335 == v307)) {
																v357 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v307))) as u64)));
																v358 = (((v357 as u64)) as *const u32).read_unaligned();
																(((v357 as u64)) as *mut u32).write_unaligned(((v358 | 2u32)));
																break 'b79;
															} else {
																break 'b79;
															}
														}
														v367 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v229.wrapping_add(v335))) as u64)));
														v368 = (((v367 as u64)) as *const u32).read_unaligned();
														if ((v368 == 4294967295u32)) {
															(((v367 as u64)) as *mut u32).write_unaligned(v298);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v335))) as u64))) as u64)) as *mut u32).write_unaligned(v298);
															v378 = v298.wrapping_add(1u32);
															v379 = v299.wrapping_add(1u32);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v252.wrapping_add(v299))) as u64))) as u64)) as *mut u32).write_unaligned(v335);
															v390 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v335))) as u64)));
															v391 = (((v390 as u64)) as *const u32).read_unaligned();
															(((v390 as u64)) as *mut u32).write_unaligned(((v391 | 1u32)));
															v394 = 4u32.wrapping_mul(v297);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394))) as u64))) as u64)) as *mut u32).write_unaligned(v335);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394.wrapping_add(1u32)))) as u64))) as u64)) as *mut u32).write_unaligned(v335);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394.wrapping_add(2u32)))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394.wrapping_add(3u32)))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
															v422 = v297.wrapping_add(1u32);
															(v346, v347, v348) = (v422, v378, v379);
															break 'b82;
														} else {
															v429 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v335))) as u64))) as u64)) as *const u32).read_unaligned();
															if ((((v429 & 1u32)) != 0u32)) {
																v433 = (((v367 as u64)) as *const u32).read_unaligned();
																v438 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v307))) as u64)));
																v439 = (((v438 as u64)) as *const u32).read_unaligned();
																if ((v433 < v439)) {
																	v443 = (((v367 as u64)) as *const u32).read_unaligned();
																	(((v438 as u64)) as *mut u32).write_unaligned(v443);
																	(v346, v347, v348) = (v297, v298, v299);
																	break 'b82;
																} else {
																	(v346, v347, v348) = (v297, v298, v299);
																	break 'b82;
																}
															} else {
																(v346, v347, v348) = (v297, v298, v299);
																break 'b82;
															}
														}
													} else {
														if v125 {
															'b86: {
																v451 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v307))) as u64)));
																v452 = (((v451 as u64)) as *const u32).read_unaligned();
																v458 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v229.wrapping_add(v307))) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v452 == v458)) {
																	(v467, v468) = (v299, 0u32);
																	'l85: loop {
																		'b101: {
																			v469 = v467.wrapping_sub(1u32);
																			v475 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v252.wrapping_add(v469))) as u64))) as u64)) as *const u32).read_unaligned();
																			v480 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v475))) as u64)));
																			v481 = (((v480 as u64)) as *const u32).read_unaligned();
																			(((v480 as u64)) as *mut u32).write_unaligned(((v481 & ((!1u32)))));
																			(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v198.wrapping_add(v19.wrapping_mul(5u32)).wrapping_add(v475))) as u64))) as u64)) as *mut u32).write_unaligned(v307);
																			v493 = v468.wrapping_add(1u32);
																			if v125 {
																				if ((v475 != v307)) {
																					(v467, v468) = (v469, v493);
																					continue 'l85;
																				} else {
																					break 'b101;
																				}
																			} else {
																				break 'b101;
																			}
																		}
																		'b106: {
																			if ((v493 > 1u32)) {
																				break 'b106;
																			} else {
																				v517 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v307))) as u64))) as u64)) as *const u32).read_unaligned();
																				if ((((v517 & 2u32)) != 0u32)) {
																					break 'b106;
																				} else {
																					v464 = v469;
																					break 'b86;
																				}
																			}
																		}
																		v506 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v307))) as u64)));
																		v507 = (((v506 as u64)) as *const u32).read_unaligned();
																		(((v506 as u64)) as *mut u32).write_unaligned(((v507 | 4u32)));
																		v464 = v469;
																		break 'b86;
																	}
																} else {
																	v464 = v299;
																	break 'b86;
																}
															}
															if ((v300 > 0u32)) {
																v530 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(4u32.wrapping_mul(v300.wrapping_sub(1u32))))) as u64))) as u64)) as *const u32).read_unaligned();
																v531 = (((v451 as u64)) as *const u32).read_unaligned();
																v536 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v530))) as u64)));
																v537 = (((v536 as u64)) as *const u32).read_unaligned();
																if ((v531 < v537)) {
																	v541 = (((v451 as u64)) as *const u32).read_unaligned();
																	(((v536 as u64)) as *mut u32).write_unaligned(v541);
																	(v346, v347, v348) = (v300, v298, v464);
																	break 'b82;
																} else {
																	(v346, v347, v348) = (v300, v298, v464);
																	break 'b82;
																}
															} else {
																(v346, v347, v348) = (v300, v298, v464);
																break 'b82;
															}
														} else {
															(v346, v347, v348) = (v297, v298, v299);
															break 'b82;
														}
													}
												}
												if v125 {
													if ((v346 > 0u32)) {
														(v297, v298, v299) = (v346, v347, v348);
														continue 'l72;
													} else {
														(v213, v214) = (v347, v348);
														break 'b55;
													}
												} else {
													(v213, v214) = (v347, v348);
													break 'b55;
												}
											}
										} else {
											(v213, v214) = (v249, v250);
											break 'b55;
										}
									} else {
										(v213, v214) = (v196, v197);
										break 'b55;
									}
								}
							}
						}
					}
					if v125 {
						v550 = v195.wrapping_add(1u32);
						if v125 {
							if ((v550 < v19)) {
								(v195, v196, v197) = (v550, v213, v214);
								continue 'l43;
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
		return ;
	}
}

/// `rx_class`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i614113b8f0499154(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: u64;
	let mut v33: u32;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v62: u32;
	let mut v58: bool;
	'b3: {
		v3 = k;
		v14 = ceq_r(a1, splat(92u32 as u32));
		v15 = and_r(v3, v14);
		v16 = bic_r(v3, v14);
		v17 = any(&v15);
		if v17 {
			(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(10u32);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v23 = any(&v16);
	if v23 {
		'b8: {
			v26 = ceq_r(a1, splat(91u32 as u32));
			v27 = and_r(v16, v26);
			v28 = bic_r(v16, v26);
			v29 = any(&v27);
			if v29 {
				v32 = a0.wrapping_add(44u64);
				v33 = (((v32 as u64)) as *const u32).read_unaligned();
				(((v32 as u64)) as *mut u32).write_unaligned(v33.wrapping_add(1u32));
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(7u32);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v40 = any(&v28);
		if v40 {
			'b15: {
				v43 = ceq_r(a1, splat(93u32 as u32));
				v44 = and_r(v28, v43);
				v45 = bic_r(v28, v43);
				v46 = any(&v44);
				if v46 {
					'b16: {
						v49 = a0.wrapping_add(44u64);
						v50 = (((v49 as u64)) as *const u32).read_unaligned();
						(((v49 as u64)) as *mut u32).write_unaligned(v50.wrapping_sub(1u32));
						v53 = a0.wrapping_add(40u64);
						v54 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v54 == 0u32)) {
							v62 = 0u32;
							break 'b16;
						} else {
							v62 = 9u32;
							break 'b16;
						}
					}
					(((v53 as u64)) as *mut u32).write_unaligned(v62);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v58 = any(&v45);
			if v58 {
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(9u32);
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

/// `ch_derived`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i61436a5e1ee3fdbe(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v64: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u32;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(176u64 as u64));
			v18 = lda_u32(v17, v2);
			v20 = ceq_r(v18, splat(4294967295u32 as u32));
			v21 = and_r(v2, v20);
			v22 = bic_r(v2, v21);
			v23 = any(&v22);
			if v23 {
				'b10: {
					v29 = lda_u32(v17, v22);
					v31 = ceq_r(v29, splat(4294967295u32 as u32));
					v32 = bic_r(v22, v31);
					v33 = any(&v32);
					if v33 {
						'b11: {
							v36 = fla((fp as u64).wrapping_add(14080), 80);
							v37 = (l64(a0)[first(&v32) & 7] as u64);
							v39 = eq64(a0, splat64(v37 as u64));
							v40 = bic_r(v32, v39);
							v41 = any(&v40);
							if v41 {
								v46 = (fp as u64).wrapping_add(14080);
								v47 = (fp as u64).wrapping_add(26112);
								ifc1d43d8dda39799(cx, fp.wrapping_add(17408), v32, a0, v29, v46.wrapping_sub(v47));
								break 'b11;
							} else {
								v51 = (fp as u64).wrapping_add(14080);
								v52 = (fp as u64).wrapping_add(26112);
								ic4e8e1a5f2f5117e(cx, fp.wrapping_add(17408), v32, v37, v29, v51.wrapping_sub(v52));
								break 'b11;
							}
						}
						v57 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v58 = bsl_r(v32, v57, splat(0u32 as u32));
						v44 = v58;
						break 'b10;
					} else {
						v44 = splat(0u32 as u32);
						break 'b10;
					}
				}
				(v60, v61, v62, v63) = (v22, 0u32, splat(if false { u32::MAX } else { 0 }), v21);
				'l12: loop {
					'b17: {
						v64 = any(&v60);
						if v64 {
							v72 = clt_r(splat(v61 as u32), v44);
							v73 = and_r(v60, v72);
							v74 = any(&v73);
							if v74 {
								'b20: {
									v77 = lda_u32(v17, v73);
									v78 = i649e1e2122fa085c(cx, fp.wrapping_add(8192), v73, a0, v77, splat(v61 as u32));
									v79 = v78;
									v80 = and_r(v73, v79);
									v81 = any(&v80);
									if v81 {
										v84 = lda_u32(v17, v80);
										v85 = i22882db191c11df5(cx, fp.wrapping_add(8192), v80, a0, v84, splat(v61 as u32), splat(2u32 as u32));
										v87 = bsl_r(v80, eq64(v85, a1), v78);
										v90 = v87;
										break 'b20;
									} else {
										v90 = v78;
										break 'b20;
									}
								}
								v91 = v90;
								v92 = and_r(v73, v91);
								v93 = bsl_r(v92, splat(if true { u32::MAX } else { 0 }), v62);
								v94 = orr_r(v63, v92);
								v95 = bic_r(v73, v94);
								v96 = any(&v95);
								if v96 {
									v98 = v61.wrapping_add(1u32);
									(v60, v61, v62, v63) = (v95, v98, v93, v94);
									continue 'l12;
								} else {
									(v66, v67) = (v94, v93);
									break 'b17;
								}
							} else {
								(v66, v67) = (v63, v62);
								break 'b17;
							}
						} else {
							(v66, v67) = (v63, v62);
							break 'b17;
						}
					}
					v68 = bic_r(v22, v66);
					v69 = bsl_r(v68, splat(if false { u32::MAX } else { 0 }), v67);
					v27 = v69;
					break 'b5;
				}
			} else {
				v27 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = i0060421ee2a6f1a6(cx, fp.wrapping_add(0), v2, v11, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i61566c7a6d687a45(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ie93930053fc35cd0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `unheld_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i615e5e96c9b7662e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = i4cb558f9553caf6a(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i42e89271ff32c68a(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = i32db7a720fc10e7f(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i42e89271ff32c68a(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											id97c77068fe33fd1(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v109 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v108 as u64)).wrapping_add((a6 as u64))) as *mut u8, v109, 1, v47, splat((-1i64 as i32) as u32));
							ice2d2debfc5c7dff(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `src_diff`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i61714b762b059738(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
	let mut v82: u64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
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
			v22 = lda_u64_o(add64(v20, splat64(600u64 as u64)), v17);
			v28 = lda_u32_o(add64(v20, add64(v22, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v17);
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
				v36 = fla((fp as u64).wrapping_add(7168), 4);
				v82 = (fp as u64).wrapping_add(7168);
				v37 = fla((fp as u64).wrapping_add(7424), 1);
				v38 = fla((fp as u64).wrapping_add(10240), 80);
				v39 = (fp as u64).wrapping_add(10240);
				v40 = (fp as u64).wrapping_add(29696);
				i0a6a132a0af35e10(cx, fp.wrapping_add(13312), v33, a0, a1, v82, v37, v39.wrapping_sub(v40));
				v44 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v46 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v48 = cne_r(ld_u8(((fp as u64).wrapping_add(10240).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v49 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v50 = v49;
				v51 = bic_r(v33, v50);
				v52 = any(&v51);
				if v52 {
					'b12: {
						v57 = v48;
						v58 = and_r(v51, v57);
						v59 = bic_r(v51, v57);
						v60 = any(&v58);
						if v60 {
							v66 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v67 = sub_r(v66, v46);
							v69 = lda_u64_o(add64(v44, splat64(600u64 as u64)), v58);
							v75 = lda_u32_o(add64(v44, add64(v69, cat_w(mul_r(splat(4u32 as u32), v67), R([vdupq_n_u32(0); 2])))), v58);
							v78 = v75;
							break 'b12;
						} else {
							v78 = splat(v7 as u32);
							break 'b12;
						}
					}
					v80 = bsl_r(v51, bsl_r(v59, splat((1i64 as i32) as u32), v78), splat((-1i64 as i32) as u32));
					v63 = v80;
					break 'b11;
				} else {
					v63 = splat((-1i64 as i32) as u32);
					break 'b11;
				}
			}
			v64 = bsl_r(v33, v63, v32);
			v55 = v64;
			break 'b8;
		} else {
			v55 = v32;
			break 'b8;
		}
	}
	return v55;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6191feb5811faf74(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	}
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6194d5a8d7c08d65(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v60: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(57856);
		ic4b0088e2dc91b26(cx, fp.wrapping_add(37888), v2, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4efe24dd03617c6(cx, fp.wrapping_add(37888), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(21248);
		v25 = (fp as u64).wrapping_add(40960);
		i19f34fa7df511e7d(cx, fp.wrapping_add(37888), v2, v23, v20, v24.wrapping_sub(v25));
		v28 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = if4efe24dd03617c6(cx, fp.wrapping_add(37888), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(37888);
		core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v39 = (((v30 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v42 = (fp as u64).wrapping_add(25600);
				v43 = (fp as u64).wrapping_add(47616);
				i2fcce086e193c7fe(cx, fp.wrapping_add(37888), v2, v13, v42.wrapping_sub(v43));
				v46 = (((v42 as u64)) as *const u32).read_unaligned();
				v47 = (fp as u64).wrapping_add(26368);
				i2fcce086e193c7fe(cx, fp.wrapping_add(37888), v2, v13, v47.wrapping_sub(v43));
				v51 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v52 = v46.wrapping_add(v51);
				core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v54 = (((v30 as u64)) as *const u64).read_unaligned();
				v56 = (((v54.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v57 = v52.wrapping_mul(v56);
				if ((v41 > v57)) {
					v64 = v41;
					break 'b6;
				} else {
					v64 = v57;
					break 'b6;
				}
			}
			'b9: {
				v65 = (fp as u64).wrapping_add(27136);
				i2fcce086e193c7fe(cx, fp.wrapping_add(37888), v2, v13, v65.wrapping_sub(v43));
				v68 = (((v65 as u64)) as *const u32).read_unaligned();
				v69 = (fp as u64).wrapping_add(27904);
				v70 = (fp as u64).wrapping_add(62976);
				i67c00659b6859fa9(cx, fp.wrapping_add(37888), v2, v13, v29, v69.wrapping_sub(v70));
				v74 = (((v69.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				v76 = v68.wrapping_mul(v74.wrapping_add(1u32));
				if ((v64 > v76)) {
					v81 = v64;
					break 'b9;
				} else {
					v81 = v76;
					break 'b9;
				}
			}
			v82 = iec0140816193778f(cx, fp.wrapping_add(37888), v2, v18);
			core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v84 = (((v30 as u64)) as *const u64).read_unaligned();
			v86 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v87 = v82.wrapping_mul(v86);
			if ((v81 > v87)) {
				v60 = v81;
				break 'b3;
			} else {
				v60 = v87;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i619b592873e28e85(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `phase_digests`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i61a790fb15946d31(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v88: R<4>;
	let mut v89: bool;
	let mut v91: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v1 = k;
	v19 = lda_u64(a1, v1);
	v21 = lda_u32_o(add64(v19, splat64(0u64 as u64)), v1);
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
				v48 = lda_u32(add64(v41, cat_w(add_r(v43, v44), R([vdupq_n_u32(0); 2]))), v33);
				v49 = if7b64b57b755d660(cx, fp.wrapping_add(16384), v33, a0, v48);
				v50 = bsl_w(v33, v49, splat64(0u64 as u64));
				v51 = lda_u64(a1, v33);
				v53 = lda_u32(add64(a1, splat64(40u64 as u64)), v33);
				v57 = lda_u32(add64(v51, cat_w(add_r(v53, v44), R([vdupq_n_u32(0); 2]))), v33);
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
			v67 = fla((fp as u64).wrapping_add(15360), 16);
			v68 = (fp as u64).wrapping_add(15360);
			v69 = (fp as u64).wrapping_add(19456);
			i6bd758050b78704e(cx, fp.wrapping_add(16384), v1, v66, a4, a5, a6, v68.wrapping_sub(v69));
			v73 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v75 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(8u64)) as *const u8, iota(0), 16);
			if v34 {
				v77 = lda_u64(a2, v33);
				v79 = lda_u32(add64(a2, splat64(8u64 as u64)), v33);
				v83 = add64(v77, cat_w(add_r(v79, mul_r(splat(8u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
				sta_u64(v83, v33, add64(v24, v73));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v88 = add64(v24, v75);
			v89 = any(&v1);
			if v89 {
				v91 = v23.wrapping_add(a5);
				if v89 {
					if ((v91 < 64u32)) {
						(v23, v24) = (v91, v88);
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
			v99 = lda_u64(a2, v38);
			v101 = lda_u32(add64(a2, splat64(12u64 as u64)), v38);
			sta_u64_o(add64(v99, cat_w(add_r(v101, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 2]))), v38, v88);
			return ;
		} else {
			return ;
		}
	}
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i61bcfa55701745d2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v37: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v38: u32;
	let mut v55: R<2>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v10, 4, v19, splat(v16 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v43, v33), 4);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(8u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words2(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `live_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i61be4c88e7661181(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v16: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = (fp as u64).wrapping_add(7680);
						v27 = (fp as u64).wrapping_add(22528);
						ic4e8e1a5f2f5117e(cx, fp.wrapping_add(13824), v21, a0, v10, v26.wrapping_sub(v27));
						v31 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v32 = bsl_r(v21, v31, v11);
						v33 = i14337183b2db85a3(cx, fp.wrapping_add(13824), v21, splat64(a0 as u64), v25, a2);
						v34 = cne_r(v33, splat(4294967295u32 as u32));
						v35 = v34;
						v36 = and_r(v21, v35);
						v37 = any(&v36);
						if v37 {
							v40 = i4cb558f9553caf6a(cx, fp.wrapping_add(13824), v36, a0, a1, v33);
							v41 = bsl_r(v36, v40, v34);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v34;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = and_r(v21, v45);
					v47 = bsl_r(v46, v33, v12);
					v48 = orr_r(v13, v46);
					v49 = bic_r(v21, v48);
					v50 = bsl_r(v49, v32, v10);
					(v9, v10, v11, v12, v13) = (v49, v50, v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

