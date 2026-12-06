//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_item`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80abd90c95759957(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v15: R<2>;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v97: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v164: u32;
	v15 = k;
	v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = i658f86c8e68d155d(cx, fp.wrapping_add(14336), v15, a0, v46);
	v48 = (((a2 as u64)) as *const u64).read_unaligned();
	v50 = i658f86c8e68d155d(cx, fp.wrapping_add(20992), v15, a0, ((v48 as u32)));
	v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v53 = i658f86c8e68d155d(cx, fp.wrapping_add(14336), v15, a0, v52);
	v55 = (((v50.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v56 = (v55 as u32);
	v59 = 436u32.wrapping_add(4u32.wrapping_mul(v56.wrapping_add(1u32)));
	v63 = v47.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v56)) as u64)));
	v64 = (((v63 as u64)) as *const u32).read_unaligned();
	v66 = v59.wrapping_add(36u32.wrapping_mul(v64));
	v67 = 2u32.wrapping_mul(a3);
	v73 = (((v47.wrapping_add(((v66.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v73);
	v75 = (((a5 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	i55b3644901ae7a0f(cx, fp.wrapping_add(14336), v15, a0, v50, v53, v75);
	v78 = (fp as u64).wrapping_add(26624);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (a4 as u64) as *mut u8, 176);
	v81 = a4.wrapping_add(176u64);
	v82 = (((a5 as u64)) as *const u32).read_unaligned();
	v89 = (((v50.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v82).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v81 as u64)) as *mut i64).write_unaligned(((v89 as i64)));
	v92 = a4.wrapping_add(184u64);
	v94 = (((v47.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v92 as u64)) as *mut i64).write_unaligned(((v94 as i64)));
	v97 = a4.wrapping_add(192u64);
	v99 = (((v47.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v97 as u64)) as *mut i64).write_unaligned(((v99 as i64)));
	v102 = a4.wrapping_add(200u64);
	v104 = (((v47.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v102 as u64)) as *mut i64).write_unaligned(((v104 as i64)));
	v107 = a4.wrapping_add(208u64);
	v109 = (((v47.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
	(((v107 as u64)) as *mut i64).write_unaligned(((v109 as i64)));
	v112 = a4.wrapping_add(216u64);
	v114 = (((v47.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
	(((v112 as u64)) as *mut i64).write_unaligned(((v114 as i64)));
	v117 = a4.wrapping_add(224u64);
	v119 = (((v47.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v117 as u64)) as *mut i64).write_unaligned(((v119 as i64)));
	v122 = a4.wrapping_add(232u64);
	v124 = (((v47.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v122 as u64)) as *mut i64).write_unaligned(((v124 as i64)));
	v127 = a4.wrapping_add(240u64);
	v129 = (((v47.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v127 as u64)) as *mut i64).write_unaligned(((v129 as i64)));
	v132 = a4.wrapping_add(248u64);
	v134 = (((v47.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut i64).write_unaligned(((v134 as i64)));
	v137 = a4.wrapping_add(256u64);
	v139 = (((v47.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
	(((v137 as u64)) as *mut i64).write_unaligned(((v139 as i64)));
	v142 = a4.wrapping_add(264u64);
	v144 = (((v47.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
	(((v142 as u64)) as *mut i64).write_unaligned(((v144 as i64)));
	(((a4.wrapping_add(272u64) as u64)) as *mut u64).write_unaligned(v47);
	(((a4.wrapping_add(280u64) as u64)) as *mut u32).write_unaligned(v56);
	(((a4.wrapping_add(284u64) as u64)) as *mut u32).write_unaligned(a3);
	v153 = a4.wrapping_add(288u64);
	v154 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v153 as u64)) as *mut u32).write_unaligned(v154);
	v156 = (((v63 as u64)) as *const u32).read_unaligned();
	v158 = v59.wrapping_add(36u32.wrapping_mul(v156));
	v164 = (((v47.wrapping_add(((v158.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v164;
}

/// `layer_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80cee7536588d98e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v38 = iba69e944bcc699dc(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = i81472c7df5287549(cx, fp.wrapping_add(11264), v16, a0);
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
			v62 = i530cfe43e7145f9b(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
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
		v140 = i879118aea908581e(cx, fp.wrapping_add(11264), v107, v38);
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
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80de3744a205c4d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80de86f417f77b68(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i81472c7df5287549(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i8b5190139842f21d(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80e88584bb0e0842(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i81472c7df5287549(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `delta_work`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81472c7df5287549(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v24: R<2>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8191b28a2ba809d8(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: u32;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v298: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v443: u32;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v352: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v311: R<4>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v367: R<2>;
	let mut v368: u32;
	let mut v361: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v317: u32;
	let mut v320: R<4>;
	let mut v369: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v472: u32;
	let mut v473: u64;
	let mut v474: u64;
	let mut v476: R<2>;
	let mut v479: R<2>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v493: R<2>;
	let mut v499: R<2>;
	let mut v505: R<2>;
	let mut v511: R<2>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v519: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<4>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v404: R<2>;
	let mut v405: u32;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<4>;
	let mut v535: R<4>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v391: R<4>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v371: R<2>;
	let mut v374: R<4>;
	let mut v383: R<2>;
	let mut v406: bool;
	let mut v402: R<2>;
	let mut v546: R<2>;
	let mut v548: R<4>;
	let mut v553: R<2>;
	let mut v559: R<2>;
	let mut v576: R<2>;
	let mut v580: R<2>;
	let mut v581: R<4>;
	let mut v584: R<2>;
	let mut v585: u32;
	let mut v397: u32;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v564: u32;
	let mut v565: u64;
	let mut v566: R<4>;
	let mut v568: R<2>;
	let mut v586: bool;
	let mut v426: R<4>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v574: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v432: u32;
	let mut v598: R<4>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v604: u32;
	let mut v610: R<2>;
	let mut v613: R<2>;
	let mut v620: R<4>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v631: u32;
	let mut v632: u64;
	let mut v633: R<4>;
	let mut v634: u64;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v657: u32;
	let mut v658: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v662: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (fp as u64).wrapping_add(7936);
	v79 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(33280), v14);
	v81 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = ic2c17aa8155b9af3(cx, fp.wrapping_add(33280), v14, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = ib9bd12cf59c960a7(cx, fp.wrapping_add(33280), v14, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v14, v125);
			v127 = bic_r(v14, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v127, v78, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v127, v78, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v127, v78, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v127, v78, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v127, v78, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v127, v78, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					v166 = (((v95 as u64)) as *const u32).read_unaligned();
					v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166);
					v170 = i3fd3b671a410cc94(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166, v168);
					v171 = cne_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v171, cne_r(v170, splat(4294967294u32 as u32)));
					v175 = and_r(v173, cne_r(v170, splat(4294967293u32 as u32)));
					v179 = ceq_r(and_r(v175, cne_r(v170, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v180 = and_r(v162, v179);
					v181 = orr_r(v161, v180);
					v182 = bic_r(v162, v181);
					v183 = any(&v182);
					if v183 {
						'b18: {
							v186 = (((v148 as u64)) as *const u32).read_unaligned();
							v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), v118), splat(0u32 as u32))));
							v193 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v182, v190), 1);
							v194 = ie50afa1099bab5a1(cx, fp.wrapping_add(33280), v182, v132, v193, v166);
							v195 = and_r(v156, splat(268435455u32 as u32));
							v196 = add_r(v194, splat(8u32 as u32));
							v199 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v182, v196), 1);
							v200 = (fp as u64).wrapping_add(23552);
							v201 = v92.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v182, v78, v202);
							v204 = v92.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v182, v78, v205);
							v208 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v209 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v182, v78, v208);
							v210 = (fp as u64).wrapping_add(25344);
							ib4e65cb38e3db20f(cx, fp.wrapping_add(33280), v182, v92, v203, v206, 5u32, v168, 2u32, v209);
							v212 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 56);
							core::ptr::copy((v210 as u64) as *const u8, (v200 as u64) as *mut u8, 56);
							v216 = (((v210.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v218 = add_r(splat(v168.wrapping_mul(8u32) as u32), v170);
							v220 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
							v226 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v182, v223), 1);
							v227 = cne_r(v226, splat(0u32 as u32));
							v228 = i02622702679181ed(cx, fp.wrapping_add(33280), v182, v132, v141, v144, v118, v166);
							v230 = cne_r(v228, splat(4294967295u32 as u32));
							v231 = and_r(v182, v230);
							v232 = any(&v231);
							if v232 {
								v235 = id2bd6ef301554d6c(cx, fp.wrapping_add(33280), v231, splat64(v78 as u64), v132, v135, v138, v141, v200, v144, v147, v118, v166, v168);
								v237 = ceq_r(v235, splat(4294967295u32 as u32));
								v238 = and_r(v231, v237);
								v239 = orr_r(v181, v238);
								v240 = bic_r(v231, v239);
								v241 = any(&v240);
								if v241 {
									'b24: {
										v248 = mul_r(splat(4u32 as u32), v235);
										v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
										v254 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v251), 1);
										v255 = cat_w(v254, R([vdupq_n_u32(0); 2]));
										v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
										v261 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v258), 1);
										v264 = add64(v255, sx64(v261));
										v265 = cne_r(v195, splat(268435455u32 as u32));
										v268 = and_r(v265, cne_r(v195, splat(268435454u32 as u32)));
										v269 = and_r(v240, v268);
										v270 = any(&v269);
										if v270 {
											v273 = add_r(splat(5u32 as u32), v170);
											v277 = ldg_u32_o((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v269, v273), 4);
											v278 = iba69e944bcc699dc(cx, fp.wrapping_add(33280), v269, v78, v277);
											(v296, v297) = (v269, 0u32);
											'l23: loop {
												'b35: {
													v298 = any(&v296);
													if v298 {
														v306 = clt_r(splat(v297 as u32), v199);
														v307 = and_r(v296, v306);
														v308 = any(&v307);
														if v308 {
															v311 = i95423ba066acff30(cx, fp.wrapping_add(33280), v307, v78, v132, v135, v138, v141, v200, v144, v118, v194, v297);
															i113db805c5cf9535(cx, fp.wrapping_add(33280), v307, v278, v195, splat(v297 as u32), v311);
															v313 = bic_r(v307, v239);
															v314 = any(&v313);
															if v314 {
																v317 = v297.wrapping_add(1u32);
																(v296, v297) = (v313, v317);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v300 = bic_r(v269, v239);
													v301 = v227;
													v302 = and_r(v300, v301);
													v303 = any(&v302);
													if v303 {
														v320 = i8ee788bd4e8ad62b(cx, fp.wrapping_add(33280), v302, v78, v132, v141, v200, v144, v118);
														i113db805c5cf9535(cx, fp.wrapping_add(33280), v302, v278, v195, v199, v320);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v325 = eq64(v255, splat64((0i64 as i64) as u64));
												v326 = bic_r(v300, v325);
												v327 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v329 = lda_u64_o(add64(v278, splat64(600u64 as u64)), v300);
												sta_u32_o(add64(v278, add64(v329, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 2])))), v300, v327);
												i8a68876935dd52f5(cx, fp.wrapping_add(34816), v300, v278, v195, v327);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
									v286 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v283), 1);
									v287 = eq64(v255, v264);
									v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
									v291 = and_r(v240, v290);
									v292 = orr_r(v239, v291);
									v293 = bic_r(v240, v292);
									v294 = any(&v293);
									if v294 {
										'b44: {
											v338 = i02622702679181ed(cx, fp.wrapping_add(35328), v293, v132, v141, v144, v118, v166);
											v342 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v338), splat(4u32 as u32))));
											v345 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v293, v342), 1);
											v347 = add_r(splat(5u32 as u32), and_r(v345, splat(7)));
											v351 = ldg_u32_o((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v293, v347), 4);
											v352 = iba69e944bcc699dc(cx, fp.wrapping_add(33280), v293, v78, v351);
											v354 = lt64s(splat64((0i64 as i64) as u64), v255);
											v355 = and_r(v293, v354);
											v356 = any(&v355);
											if v356 {
												(v367, v368) = (v355, 0u32);
												'l43: loop {
													'b57: {
														v369 = any(&v367);
														if v369 {
															v386 = clt_r(splat(v368 as u32), v199);
															v387 = and_r(v367, v386);
															v388 = any(&v387);
															if v388 {
																v391 = i95423ba066acff30(cx, fp.wrapping_add(33280), v387, v78, v132, v135, v138, v141, v200, v144, v118, v194, v368);
																i113db805c5cf9535(cx, fp.wrapping_add(33280), v387, v352, v286, splat(v368 as u32), v391);
																v393 = bic_r(v387, v292);
																v394 = any(&v393);
																if v394 {
																	v397 = v368.wrapping_add(1u32);
																	(v367, v368) = (v393, v397);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v371 = bic_r(v355, v292);
													i113db805c5cf9535(cx, fp.wrapping_add(33280), v371, v352, v286, v199, v255);
													v374 = lda_u64(add64(v352, splat64(600u64 as u64)), v371);
													sta_u32_o(add64(v352, add64(v374, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2])))), v371, splat((-1i64 as i32) as u32));
													i8a68876935dd52f5(cx, fp.wrapping_add(34816), v371, v352, v286, splat((-1i64 as i32) as u32));
													v383 = bsl_r(v371, add_r(v286, splat(1u32 as u32)), v286);
													v361 = v383;
													break 'b44;
												}
											} else {
												v361 = v286;
												break 'b44;
											}
										}
										'b59: {
											v363 = lt64s(splat64((0i64 as i64) as u64), v264);
											v364 = and_r(v293, v363);
											v365 = any(&v364);
											if v365 {
												(v404, v405) = (v364, 0u32);
												'l58: loop {
													'b72: {
														v406 = any(&v404);
														if v406 {
															v421 = clt_r(splat(v405 as u32), v199);
															v422 = and_r(v404, v421);
															v423 = any(&v422);
															if v423 {
																v426 = i95423ba066acff30(cx, fp.wrapping_add(33280), v422, v78, v132, v135, v138, v141, v200, v144, v118, v194, v405);
																i113db805c5cf9535(cx, fp.wrapping_add(33280), v422, v352, v361, splat(v405 as u32), v426);
																v428 = bic_r(v422, v292);
																v429 = any(&v428);
																if v429 {
																	v432 = v405.wrapping_add(1u32);
																	(v404, v405) = (v428, v432);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v408 = bic_r(v364, v292);
													i113db805c5cf9535(cx, fp.wrapping_add(33280), v408, v352, v361, v199, v264);
													v411 = lda_u64(add64(v352, splat64(600u64 as u64)), v408);
													sta_u32_o(add64(v352, add64(v411, cat_w(mul_r(splat(4u32 as u32), v361), R([vdupq_n_u32(0); 2])))), v408, splat((1i64 as i32) as u32));
													i8a68876935dd52f5(cx, fp.wrapping_add(34816), v408, v352, v361, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v402 = orr_r(v292, v293);
										v244 = v402;
										break 'b18;
									} else {
										v244 = v292;
										break 'b18;
									}
								} else {
									v244 = v239;
									break 'b18;
								}
							} else {
								v244 = v181;
								break 'b18;
							}
						}
						v245 = bic_r(v182, v244);
						v246 = any(&v245);
						if v246 {
							v436 = ceq_r(v195, splat(268435455u32 as u32));
							v437 = and_r(v245, v436);
							v438 = orr_r(v244, v437);
							v439 = bic_r(v245, v438);
							v440 = any(&v439);
							if v440 {
								'b38: {
									v443 = (((v148 as u64)) as *const u32).read_unaligned();
									v447 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v443 as u32), v118), splat(2u32 as u32))));
									v450 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v439, v447), 1);
									v452 = v450;
									v453 = i172f62397ca2ff36(cx, fp.wrapping_add(33280), v439, v132, v141, v144, v118, v166, v168);
									v454 = idd936e27ddb29b5f(cx, fp.wrapping_add(33280), v439, v78, v132, v135, v138, v141, v200, v144, v147, v118, v194, v453, v166, v168);
									v456 = and_r(v227, splat(if ((v216 != 0u32)) { u32::MAX } else { 0 }));
									v457 = v456;
									v458 = and_r(v439, v457);
									v459 = any(&v458);
									if v459 {
										v462 = fla((fp as u64).wrapping_add(28160), 128);
										v463 = if9a0a7b2b21e3e82(cx, fp.wrapping_add(33280), v458, splat64(v78 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v144 as u64), v118, v194, v462);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v466 = v452;
									v468 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v466.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v469 = and_r(v439, v468);
									v470 = any(&v469);
									if v470 {
										'b60: {
											v472 = (((v201 as u64)) as *const u32).read_unaligned();
											v473 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v469, v78, v472);
											v474 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v78 as u64) as *const u8, (v474 as u64) as *mut u8, 176);
											v476 = mul_r(splat(8u32 as u32), v169);
											v479 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(2u32 as u32))));
											v481 = add64(splat64(v141 as u64), cat_w(v479, R([vdupq_n_u32(0); 2])));
											v482 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v469, v479), 1);
											v483 = i7244c370c52f6d54(cx, fp.wrapping_add(40960), v469, v474, v147, v454, v199, v482);
											v484 = mul_r(splat(8u32 as u32), v195);
											v487 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v487, 1, v469, v169);
											v493 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v493, 1, v469, v483);
											v499 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v499, 1, v469, splat(0u32 as u32));
											v505 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v505, 1, v469, splat(268435455u32 as u32));
											v511 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(4u32 as u32))));
											v513 = add64(splat64(v473 as u64), cat_w(v511, R([vdupq_n_u32(0); 2])));
											v514 = and_r(v469, v457);
											v515 = bic_r(v469, v457);
											v516 = any(&v514);
											if v516 {
												v523 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v514, v479), 1);
												v526 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(1u32 as u32))));
												v529 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v514, v526), 1);
												v530 = sub_r(v529, splat(1u32 as u32));
												core::ptr::copy((v78 as u64) as *const u8, (v474 as u64) as *mut u8, 176);
												v532 = i524a7ec76b00e513(cx, fp.wrapping_add(43008), v514, v474, v523, v483);
												v533 = fla((fp as u64).wrapping_add(39680), 80);
												i80cee7536588d98e(cx, fp.wrapping_add(43008), v514, v474, v532);
												v535 = fla((fp as u64).wrapping_add(51712), 80);
												cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(51712), &v514, 80);
												v537 = i4ca4a3de8ce972be(cx, fp.wrapping_add(43008), v514, v533, v483, v530);
												v538 = lo::<2, 4>(v537);
												v541 = v538;
												break 'b60;
											} else {
												v541 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v511, 1, v469, bsl_r(v515, splat(0u32 as u32), v541));
											v546 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(5u32 as u32))));
											v548 = add64(splat64(v473 as u64), cat_w(v546, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v546, 1, v469, bsl_r(v515, splat(0u32 as u32), splat(1u32 as u32)));
											v553 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v553, 1, v469, splat(0u32 as u32));
											v559 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v473 as u64))) as *mut u8, v559, 1, v469, splat(0u32 as u32));
											if v516 {
												v564 = (((v204 as u64)) as *const u32).read_unaligned();
												v565 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v514, v78, v564);
												v566 = fla((fp as u64).wrapping_add(28160), 128);
												v568 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i428b15bfb57ef0a4(cx, fp.wrapping_add(33280), v514, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v565 as u64), v170, v566, v199, splat(if false { u32::MAX } else { 0 }), orr_r(v568, add_r(v195, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v574 = orr_r(v438, v469);
										v519 = v574;
										break 'b54;
									} else {
										v519 = v438;
										break 'b54;
									}
								}
								v520 = bic_r(v439, v519);
								v521 = any(&v520);
								if v521 {
									v576 = add_r(splat(5u32 as u32), v170);
									v580 = ldg_u32_o((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v520, v576), 4);
									v581 = iba69e944bcc699dc(cx, fp.wrapping_add(33280), v520, v78, v580);
									(v584, v585) = (v520, 0u32);
									'l69: loop {
										'b80: {
											v586 = any(&v584);
											if v586 {
												v593 = clt_r(splat(v585 as u32), v199);
												v594 = and_r(v584, v593);
												v595 = any(&v594);
												if v595 {
													v598 = i95423ba066acff30(cx, fp.wrapping_add(33280), v594, v78, v132, v135, v138, v141, v200, v144, v118, v194, v585);
													i113db805c5cf9535(cx, fp.wrapping_add(33280), v594, v581, v195, splat(v585 as u32), v598);
													v600 = bic_r(v594, v519);
													v601 = any(&v600);
													if v601 {
														v604 = v585.wrapping_add(1u32);
														(v584, v585) = (v600, v604);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v588 = v227;
											v589 = and_r(v520, v588);
											v590 = any(&v589);
											if v590 {
												v610 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v454), splat(2u32 as u32))));
												v613 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v589, v610), 1);
												i113db805c5cf9535(cx, fp.wrapping_add(33280), v589, v581, v195, v199, cat_w(sub_r(splat(4294967295u32 as u32), v613), R([vdupq_n_u32(0); 2])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v620 = lda_u64_o(add64(v581, splat64(600u64 as u64)), v520);
											sta_u32_o(add64(v581, add64(v620, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 2])))), v520, v466);
											i8a68876935dd52f5(cx, fp.wrapping_add(34816), v520, v581, v195, v466);
											v628 = and_r(v520, v457);
											v629 = any(&v628);
											if v629 {
												v631 = (((v204 as u64)) as *const u32).read_unaligned();
												v632 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v628, v78, v631);
												v633 = fla((fp as u64).wrapping_add(28160), 128);
												v634 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v78 as u64) as *const u8, (v634 as u64) as *mut u8, 176);
												v639 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
												v642 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v628, v639), 1);
												v643 = i7244c370c52f6d54(cx, fp.wrapping_add(40960), v628, v634, v147, v454, v199, v642);
												v644 = cne_r(v643, splat(4294967295u32 as u32));
												v645 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i428b15bfb57ef0a4(cx, fp.wrapping_add(33280), v628, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v632 as u64), v170, v633, v199, v644, orr_r(v645, add_r(v195, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v653 = and_r(v456, R(core::array::from_fn::<_, 2, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(v466.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v654 = and_r(v520, v653);
										v655 = any(&v654);
										if v655 {
											v657 = (((v204 as u64)) as *const u32).read_unaligned();
											v658 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v654, v78, v657);
											v659 = (((v201 as u64)) as *const u32).read_unaligned();
											v660 = i658f86c8e68d155d(cx, fp.wrapping_add(33280), v654, v78, v659);
											v662 = (((v660.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i43764990443d78d8(cx, fp.wrapping_add(33280), v654, splat64(v658 as u64), splat(v662 as u32), v170, v581, v195);
											return ;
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

/// `pl_fold`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8198f0918fd86154(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v48: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v135: R<4>;
	let mut v314: R<2>;
	let mut v315: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v316: bool;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v202: R<2>;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v189: R<4>;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v205: bool;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v345: u32;
	let mut v348: R<2>;
	let mut v352: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v207: R<2>;
	let mut v311: u32;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v374: R<2>;
	let mut v235: R<4>;
	let mut v239: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v284: u32;
	let mut v377: R<4>;
	let mut v600: u64;
	let mut v378: R<4>;
	let mut v601: u64;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v375: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v296: R<4>;
	let mut v396: R<4>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: u64;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v297: R<4>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v401: bool;
	let mut v460: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<4>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v265: R<4>;
	let mut v269: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v403: R<2>;
	let mut v490: bool;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: u32;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v512: R<2>;
	let mut v513: u32;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v435: R<2>;
	let mut v436: u32;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v533: R<4>;
	let mut v535: R<4>;
	let mut v538: R<4>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v578: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: u32;
	let mut v589: R<4>;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v447: R<2>;
	let mut v595: R<2>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ldg_u32_o(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		'b5: {
			v92 = fla((fp as u64).wrapping_add(9472), 64);
			v93 = fla((fp as u64).wrapping_add(11520), 64);
			v94 = (l64(a0)[first(&v89) & 7] as u64);
			v96 = eq64(a0, splat64(v94 as u64));
			v97 = bic_r(v89, v96);
			v98 = any(&v97);
			if v98 {
				i30cbe67dfd75bc2a(cx, fp.wrapping_add(17920), v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55);
				v102 = fla((fp as u64).wrapping_add(28672), 64);
				cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(28672), &v89, 64);
				break 'b5;
			} else {
				i59bb260bcb13ed37(cx, fp.wrapping_add(17920), v89, v94, a1, a2, a3, a4, v55);
				v106 = fla((fp as u64).wrapping_add(28672), 64);
				cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(28672), &v89, 64);
				break 'b5;
			}
		}
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(11520), &v89, 64);
		v111 = ld_u64(((fp as u64).wrapping_add(11520).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v113 = ld_u64(((fp as u64).wrapping_add(11520).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v115 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v116 = add_r(v48, splat(424u32 as u32));
		v117 = add_r(v116, splat(0u32 as u32));
		v120 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v117), 1);
		v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v123 = add_r(v116, splat(4u32 as u32));
		v126 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v123), 1);
		v127 = add_r(v55, splat(48u32 as u32));
		(v129, v130, v131, v132) = (v89, 0u32, splat64(0u64 as u64), v127);
		'l6: loop {
			'b11: {
				v133 = any(&v129);
				if v133 {
					v137 = clt_r(splat(v130 as u32), v75);
					v138 = (v130 < 64u32);
					v140 = and_r(v137, splat(if v138 { u32::MAX } else { 0 }));
					v141 = and_r(v129, v140);
					v142 = any(&v141);
					if v142 {
						'b15: {
							if v138 {
								v147 = 4u32.wrapping_mul(v130);
								v148 = add_r(v116, splat(v147 as u32));
								v151 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v148), 1);
								v152 = cat_w(v151, R([vdupq_n_u32(0); 2]));
								v155 = v152;
								break 'b15;
							} else {
								v155 = splat64(0u64 as u64);
								break 'b15;
							}
						}
						'b24: {
							v156 = add_r(v48, splat(680u32 as u32));
							v157 = 4u32.wrapping_mul(v130);
							v158 = add_r(v156, splat(v157 as u32));
							v161 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v158), 1);
							v162 = cat_w(v161, R([vdupq_n_u32(0); 2]));
							v164 = lt64(splat64(0u64 as u64), v155);
							v165 = and_r(v141, v164);
							v166 = any(&v165);
							if v166 {
								v169 = add64(v131, add64(v155, v162));
								v171 = lt64(v169, v131);
								v172 = bic_r(v165, v171);
								v174 = bsl_w(v165, bsl_w(v172, v169, splat64(18446744073709551615u64 as u64)), v131);
								v175 = add_r(v132, splat(16u32 as u32));
								v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v175), 1);
								v180 = sx64(v178);
								v181 = add_r(v132, splat(20u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v181), 1);
								v186 = sx64(v184);
								(v202, v203, v204) = (v165, 0u32, splat(4294967295u32 as u32));
								'l23: loop {
									'b36: {
										v205 = any(&v202);
										if v205 {
											v214 = clt_r(splat(v203 as u32), v115);
											v217 = and_r(v214, ceq_r(v204, splat(4294967295u32 as u32)));
											v218 = and_r(v202, v217);
											v219 = any(&v218);
											if v219 {
												'b46: {
													v222 = ia9266ba1857a5497(cx, fp.wrapping_add(17920), v218, a0, v111, v113, splat(v203 as u32));
													v223 = add64(a0, splat64(180u64 as u64));
													v224 = lda_u32(v223, v218);
													v225 = ice5c53a057b9ff1e(cx, fp.wrapping_add(35328), v218, a0, v224, v222);
													v226 = fla((fp as u64).wrapping_add(32000), 80);
													v227 = (l64(a0)[first(&v218) & 7] as u64);
													v229 = eq64(a0, splat64(v227 as u64));
													v230 = bic_r(v218, v229);
													v231 = any(&v230);
													if v231 {
														ie17eb43b034c4e90(cx, fp.wrapping_add(35328), v218, a0, v225);
														v235 = fla((fp as u64).wrapping_add(44032), 80);
														cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v218, 80);
														break 'b46;
													} else {
														i80cee7536588d98e(cx, fp.wrapping_add(35328), v218, v227, v225);
														v239 = fla((fp as u64).wrapping_add(44032), 80);
														cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v218, 80);
														break 'b46;
													}
												}
												'b61: {
													v242 = i4ca4a3de8ce972be(cx, fp.wrapping_add(35328), v218, v226, v222, splat(2u32 as u32));
													v243 = eq64(v242, v180);
													v244 = v243;
													v245 = and_r(v218, v244);
													v246 = any(&v245);
													if v246 {
														'b67: {
															v248 = lda_u32(v223, v245);
															v249 = ice5c53a057b9ff1e(cx, fp.wrapping_add(35328), v245, a0, v248, v222);
															v250 = (l64(a0)[first(&v245) & 7] as u64);
															v252 = eq64(a0, splat64(v250 as u64));
															v253 = bic_r(v245, v252);
															v254 = any(&v253);
															if v254 {
																ie17eb43b034c4e90(cx, fp.wrapping_add(35328), v245, a0, v249);
																v265 = fla((fp as u64).wrapping_add(44032), 80);
																cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v245, 80);
																break 'b67;
															} else {
																i80cee7536588d98e(cx, fp.wrapping_add(35328), v245, v250, v249);
																v269 = fla((fp as u64).wrapping_add(44032), 80);
																cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v245, 80);
																break 'b67;
															}
														}
														v272 = i4ca4a3de8ce972be(cx, fp.wrapping_add(35328), v245, v226, v222, splat(3u32 as u32));
														v274 = bsl_r(v245, eq64(v272, v186), v243);
														v257 = v274;
														break 'b61;
													} else {
														v257 = v243;
														break 'b61;
													}
												}
												v258 = v257;
												v259 = and_r(v218, v258);
												v260 = bsl_r(v259, splat(v203 as u32), v204);
												v261 = bic_r(v218, v88);
												v262 = any(&v261);
												if v262 {
													v276 = v203.wrapping_add(1u32);
													(v202, v203, v204) = (v261, v276, v260);
													continue 'l23;
												} else {
													v207 = v260;
													break 'b36;
												}
											} else {
												v207 = v204;
												break 'b36;
											}
										} else {
											v207 = v204;
											break 'b36;
										}
									}
									v208 = bic_r(v165, v88);
									v210 = cne_r(v207, splat(4294967295u32 as u32));
									v211 = and_r(v208, v210);
									v212 = any(&v211);
									if v212 {
										'b54: {
											v279 = add_r(v48, splat(936u32 as u32));
											v281 = add_r(v279, mul_r(splat(8u32 as u32), v207));
											v283 = add64(splat64(a3 as u64), cat_w(v281, R([vdupq_n_u32(0); 2])));
											v284 = v130.wrapping_add(1u32);
											if ((v284 < 64u32)) {
												v288 = 4u32.wrapping_mul(v284);
												v289 = add_r(v116, splat(v288 as u32));
												v292 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v211, v289), 1);
												v293 = cat_w(v292, R([vdupq_n_u32(0); 2]));
												v296 = v293;
												break 'b54;
											} else {
												v296 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v297 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(17920), v211, v296, 65536u64);
										{ let i = words2(v281); stj_u64(v211, bsl_w(v211, { let w0 = l64(v297); let w1 = l64(v155); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v300 = add_r(v48, splat(1448u32 as u32));
										v302 = add_r(v300, mul_r(splat(4u32 as u32), v207));
										v304 = add64(splat64(a3 as u64), cat_w(v302, R([vdupq_n_u32(0); 2])));
										v305 = add_r(v132, splat(28u32 as u32));
										v308 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v211, v305), 1);
										{ let i = words2(v302); stj_u32(v211, v308, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v189 = v174;
										break 'b24;
									} else {
										v189 = v174;
										break 'b24;
									}
								}
							} else {
								v189 = v131;
								break 'b24;
							}
						}
						v190 = add_r(v132, splat(8u32 as u32));
						v193 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v190), 1);
						v198 = bsl_r(v141, add_r(v132, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v193)))), v132);
						v199 = bic_r(v141, v88);
						v200 = any(&v199);
						if v200 {
							v311 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v199, v311, v189, v198);
							continue 'l6;
						} else {
							v135 = v189;
							break 'b11;
						}
					} else {
						v135 = v131;
						break 'b11;
					}
				} else {
					v135 = v131;
					break 'b11;
				}
			}
			(v314, v315) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v316 = any(&v314);
					if v316 {
						v323 = clt_r(splat(v315 as u32), add_r(v75, splat(1u32 as u32)));
						v326 = and_r(v323, splat(if ((v315 < 64u32)) { u32::MAX } else { 0 }));
						v327 = and_r(v314, v326);
						v328 = any(&v327);
						if v328 {
							v331 = 4u32.wrapping_mul(v315);
							v332 = add_r(v116, splat(v331 as u32));
							{ let i = words2(v332); stj_u32(v327, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v337 = add_r(add_r(v48, splat(680u32 as u32)), splat(v331 as u32));
							{ let i = words2(v337); stj_u32(v327, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v341 = bic_r(v327, v88);
							v342 = any(&v341);
							if v342 {
								v345 = v315.wrapping_add(1u32);
								(v314, v315) = (v341, v345);
								continue 'l14;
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
				'b33: {
					v318 = v122;
					v319 = and_r(v89, v318);
					v320 = any(&v319);
					if v320 {
						v348 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v348, 1, v319, v126);
						v352 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v352, 1, v319, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v358 = add_r(v48, splat(16u32 as u32));
					v361 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v358), 1);
					v363 = ceq_r(v361, splat(0u32 as u32));
					v364 = and_r(v89, v363);
					v365 = bic_r(v89, v363);
					v366 = any(&v364);
					if v366 {
						'b49: {
							v369 = cne_r(v63, splat(4294967295u32 as u32));
							v370 = and_r(v364, v369);
							v371 = any(&v370);
							if v371 {
								v377 = fla((fp as u64).wrapping_add(15360), 4);
								v600 = (fp as u64).wrapping_add(15360);
								v378 = fla((fp as u64).wrapping_add(15616), 4);
								v601 = (fp as u64).wrapping_add(15616);
								v379 = ia34a3b6477020d0d(cx, fp.wrapping_add(17920), v370, a0, v92, v63, v600, v601);
								v380 = cne_r(v379, splat(4294967295u32 as u32));
								v381 = v380;
								v382 = and_r(v370, v381);
								v383 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
								v385 = and_r(v380, cne_r(v383, splat(4294967295u32 as u32)));
								v386 = v385;
								v387 = and_r(v370, v386);
								v388 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
								v389 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
								v392 = bsl_r(v370, and_r(v385, cne_r(v388, v389)), splat(if false { u32::MAX } else { 0 }));
								v395 = v392;
								break 'b49;
							} else {
								v395 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v396 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v364, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v399, v400) = (v364, v395);
						'l55: loop {
							'b72: {
								v401 = any(&v399);
								if v401 {
									v409 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
									v410 = clt_r(v409, v115);
									v413 = and_r(v410, ceq_r(v400, R([vdupq_n_u32(0); 2])));
									v414 = and_r(v399, v413);
									v415 = any(&v414);
									if v415 {
										'b80: {
											v418 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
											v419 = cne_r(v418, v63);
											v420 = v419;
											v421 = and_r(v414, v420);
											v422 = any(&v421);
											if v422 {
												v425 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
												v426 = i8a31d6bcafedc466(cx, fp.wrapping_add(17920), v421, a0, v92, v425);
												v427 = bsl_r(v421, v426, v419);
												v430 = v427;
												break 'b80;
											} else {
												v430 = v419;
												break 'b80;
											}
										}
										'b92: {
											v431 = v430;
											v432 = and_r(v414, v431);
											v433 = any(&v432);
											if v433 {
												v435 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
												v436 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v432) as u64 * 4)) as *const u32).read_unaligned();
												v437 = i19919604b982f59a(cx, fp.wrapping_add(17920), v432, a0, v92, v436);
												v439 = bsl_r(v432, lt64(splat64(0u64 as u64), v437), v430);
												v442 = v439;
												break 'b92;
											} else {
												v442 = v430;
												break 'b92;
											}
										}
										v443 = bsl_r(v414, v442, v400);
										v444 = bic_r(v414, v88);
										v445 = any(&v444);
										if v445 {
											v447 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
											{ let v = add_r(v447, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											(v399, v400) = (v444, v443);
											continue 'l55;
										} else {
											v403 = v443;
											break 'b72;
										}
									} else {
										v403 = v400;
										break 'b72;
									}
								} else {
									v403 = v400;
									break 'b72;
								}
							}
							v404 = bic_r(v364, v88);
							v405 = v403;
							v406 = and_r(v404, v405);
							v407 = bsl_r(v406, splat(1u32 as u32), splat(0u32 as u32));
							v374 = v407;
							break 'b45;
						}
					} else {
						v374 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v375 = any(&v365);
					if v375 {
						v453 = cne_r(v361, splat(4u32 as u32));
						v454 = and_r(v365, v453);
						v455 = any(&v454);
						if v455 {
							v460 = add_r(v48, splat(408u32 as u32));
							v463 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v454, v460), 1);
							v464 = add_r(v48, splat(0u32 as u32));
							v467 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v454, v464), 1);
							v468 = v467;
							v469 = add_r(v48, splat(420u32 as u32));
							v472 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v454, v469), 1);
							v473 = cat_w(v472, R([vdupq_n_u32(0); 2]));
							v474 = v468;
							v476 = lt64(splat64(1u64 as u64), v473);
							v477 = bic_r(v454, v476);
							v479 = ia535c5f3056ad31d(cx, fp.wrapping_add(17920), v454, v474, bsl_w(v477, splat64(1u64 as u64), v473));
							v481 = lt64(splat64(1u64 as u64), v463);
							v482 = bic_r(v454, v481);
							v483 = bsl_w(v482, splat64(1u64 as u64), v463);
							(v486, v487, v488, v489) = (v454, 0u32, v483, splat(if false { u32::MAX } else { 0 }));
							'l64: loop {
								'b79: {
									v490 = any(&v486);
									if v490 {
										v498 = clt_r(splat(v487 as u32), v115);
										v499 = and_r(v486, v498);
										v500 = any(&v499);
										if v500 {
											'b89: {
												v503 = i8a31d6bcafedc466(cx, fp.wrapping_add(17920), v499, a0, v92, splat(v487 as u32));
												v505 = ceq_r(v503, R([vdupq_n_u32(0); 2]));
												v506 = and_r(v499, v505);
												v507 = bic_r(v499, v506);
												v508 = bic_r(v507, v88);
												v509 = any(&v508);
												if v509 {
													'b93: {
														v512 = add_r(v48, splat(152u32 as u32));
														v513 = 4u32.wrapping_mul(v487);
														v514 = add_r(v512, splat(v513 as u32));
														v517 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v508, v514), 1);
														v518 = cat_w(v517, R([vdupq_n_u32(0); 2]));
														v519 = i19919604b982f59a(cx, fp.wrapping_add(17920), v508, a0, v92, v487);
														v520 = lt64(splat64(0u64 as u64), v518);
														v523 = and_r(v520, lt64(v518, v519));
														v524 = and_r(v508, v523);
														v525 = any(&v524);
														if v525 {
															v533 = ia535c5f3056ad31d(cx, fp.wrapping_add(17920), v524, v488, v519);
															v535 = bsl_w(v524, bsl_w(v524, { let w0 = l64(v533); let w1 = l64(v518); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v488);
															v538 = v535;
															break 'b93;
														} else {
															v538 = v488;
															break 'b93;
														}
													}
													v539 = eq64(v463, splat64(0u64 as u64));
													v540 = v539;
													v541 = and_r(v508, v540);
													v543 = add_r(add_r(v48, splat(88u32 as u32)), splat(v487 as u32));
													v546 = ld_u8(base_on(&v541, 0u64.wrapping_add((a3 as u64))), ix_on(v541, v543), 1);
													v549 = and_r(v539, cne_r(v546, splat(0u32 as u32)));
													v550 = v549;
													v551 = and_r(v508, v550);
													v553 = lt64(splat64(1u64 as u64), v518);
													v554 = bic_r(v551, v553);
													v559 = and_r(v549, ge64(v519, mul64(splat64(2u64 as u64), bsl_w(v554, splat64(1u64 as u64), v518))));
													v560 = and_r(v508, v559);
													v561 = bsl_r(v560, splat(if true { u32::MAX } else { 0 }), v489);
													(v528, v529) = (v538, v561);
													break 'b89;
												} else {
													(v528, v529) = (v488, v489);
													break 'b89;
												}
											}
											v530 = bic_r(v499, v88);
											v531 = any(&v530);
											if v531 {
												v563 = v487.wrapping_add(1u32);
												(v486, v487, v488, v489) = (v530, v563, v528, v529);
												continue 'l64;
											} else {
												(v492, v493) = (v528, v529);
												break 'b79;
											}
										} else {
											(v492, v493) = (v488, v489);
											break 'b79;
										}
									} else {
										(v492, v493) = (v488, v489);
										break 'b79;
									}
								}
								v494 = bic_r(v454, v88);
								v495 = any(&v494);
								if v495 {
									'b98: {
										v566 = and_r(v494, v318);
										v567 = any(&v566);
										if v567 {
											'b101: {
												v570 = lt64(v479, splat64(250u64 as u64));
												v572 = and_r(v570, ge64(v463, splat64(250u64 as u64)));
												v573 = v572;
												v574 = bic_r(v566, v573);
												v575 = any(&v574);
												if v575 {
													v589 = icfe87910c8937a94(cx, fp.wrapping_add(17920), v574, 8u64, v479);
													v591 = bsl_r(v574, lt64(v589, v463), v572);
													v594 = v591;
													break 'b101;
												} else {
													v594 = v572;
													break 'b101;
												}
											}
											v595 = bsl_r(v566, v594, v122);
											v578 = v595;
											break 'b98;
										} else {
											v578 = v122;
											break 'b98;
										}
									}
									v579 = v578;
									v580 = and_r(v494, v579);
									v581 = bic_r(v494, v579);
									v582 = bsl_r(v580, splat(2u32 as u32), v374);
									v585 = orr_r(ge64(v492, splat64(250u64 as u64)), v493);
									v586 = and_r(v581, v585);
									v587 = bsl_r(v586, splat(1u32 as u32), v582);
									v458 = v587;
									break 'b58;
								} else {
									v458 = v374;
									break 'b58;
								}
							}
						} else {
							v458 = v374;
							break 'b58;
						}
					} else {
						v458 = v374;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words2(v56); stj_u32(v89, v458, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

