//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `clif_f16_side`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica10cb946863b361(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v94: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v165: R<2>;
	let mut v168: u64;
	let mut v175: u64;
	let mut v173: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, add_r(v37, splat(4u32 as u32)), 4u32);
		v42 = lo::<2, 4>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v59, a0, v29, bsl_r(v67, v42, v64), 2u32);
			v71 = bsl_r(v59, (lo::<2, 4>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v79, v42, v76), 2u32);
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v125, a0, v29, bsl_r(v132, v42, v129), 8u32);
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<2, 4>(v159))), v91);
					if v126 {
						v165 = add_r(v90, splat(8u32 as u32));
						(v89, v90, v91) = (v125, v165, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v109, v42, v106), 2u32);
			v113 = add_r(v84, (lo::<2, 4>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v118, v42, v115), 8u32);
			if ((v103 >= 8u32)) {
				v168 = (!0u64);
				v175 = v168;
				break 'b14;
			} else {
				v173 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v175 = v173;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v175 as u64));
	}
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica6b2f3466dbc855(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i32 {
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

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica986a8300e040fb(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: u64;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v14 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v15 = a0.wrapping_add(8u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v17 = a0.wrapping_add(32u64);
		v18 = (((v15 as u64)) as *const u64).read_unaligned();
		v19 = ice38525a99021318(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v1, v16, v17, v18, a1);
		v21 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v19));
		v24 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v1, v21), 1);
		v25 = and_r(v24, splat(65535u32 as u32));
		v26 = fla((cx.fp as u64).wrapping_add(768), 56);
		v27 = fla((cx.fp as u64).wrapping_add(6144), 24);
		zrob((cx.fp as u64).wrapping_add(6144), &v1, 24);
		v29 = (((a0 as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v1, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v31 = fla((cx.fp as u64).wrapping_add(6152), 24);
		v32 = (((v15 as u64)) as *const u64).read_unaligned();
		v33 = (((v15 as u64)) as *const u64).read_unaligned();
		v34 = ib82a2f60989276a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v32, v17, v33, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v34, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(6156), 24);
		v37 = (((v15 as u64)) as *const u64).read_unaligned();
		v38 = (((v15 as u64)) as *const u64).read_unaligned();
		v39 = ibab55ca5b5d3b5fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v37, v17, v38, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(6156)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(6160), 24);
		{ let i = words2(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(6144), &v1, 24);
		v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v48 = fla((cx.fp as u64).wrapping_add(817), 56);
		v49 = ceq_r(v25, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v1, and_r(orr_r(v49, ceq_r(v25, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(816), 56);
		v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v55 = v54;
		v56 = bic_r(v1, v55);
		v57 = any(&v56);
		if v57 {
			'b6: {
				v59 = cge_r(v25, splat(51u32 as u32));
				v60 = v59;
				v61 = and_r(v56, v60);
				v62 = any(&v61);
				if v62 {
					v74 = i2d9acfa204f6cf14(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v61, a0, a1);
					v75 = bsl_r(v61, v74, v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = bsl_r(v56, v78, v54);
			v65 = v79;
			break 'b5;
		} else {
			v65 = v54;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v65, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(818), 56);
	v69 = ie9d2dce2610b77a3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, splat64(a0 as u64), a1, add64(v26, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v69, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v71 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icaa072a1b7565b82(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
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
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v168: R<4>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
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
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			v116 = (((v70.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v117 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v116);
			v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v120 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v119);
			v121 = v70.wrapping_add(20u64);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v123 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v122);
			v124 = (((v73 as u64)) as *const u32).read_unaligned();
			v125 = i4f5177a6cce24784(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v117, v123, v120, v84, v124, 3u32);
			v127 = ceq_r(v125, splat(4294967295u32 as u32));
			v128 = and_r(v103, v127);
			v129 = orr_r(v102, v128);
			v130 = bic_r(v103, v129);
			v131 = any(&v130);
			if v131 {
				v134 = (cx.fp as u64).wrapping_add(20736);
				v135 = v70.wrapping_add(24u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v136);
				v139 = (((v70.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v140 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v139);
				v142 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = (cx.fp as u64).wrapping_add(22272);
				i2403111aea3db20f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v70, v137, v140, 8u32, v142, v144);
				v147 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 48);
				core::ptr::copy((v145 as u64) as *const u8, (v134 as u64) as *mut u8, 48);
				v151 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v152 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v151);
				v154 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v155 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v154);
				v156 = (((v121 as u64)) as *const u32).read_unaligned();
				v157 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v156);
				v158 = (((v135 as u64)) as *const u32).read_unaligned();
				v159 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v158);
				v160 = i36ee2553206f6885(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v117, v152, v155, v157, v159, v134, v120, v84, v125, 3u32, 0u64, 0u32);
				v162 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v84), splat(3u32 as u32))));
				v168 = add64(splat64(v120 as u64), cat_w(v166, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v166); stj_u32(v130, orr_r(splat(805306368u32 as u32), v160), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icaaa79d7efd037b0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v75 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `xctx`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icabe78ff5b763801(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18688), 280);
	v16 = lda_u64(a0, v2);
	{ let i = words2(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18696), 280);
	{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18704), 280);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18704)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18708), 280);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18708)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18712), 280);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18712)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18716), 280);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18716)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18720), 280);
	v38 = lda_u32(a1, v2);
	{ let i = words2(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18720)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18724), 280);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 2]))), v2);
	{ let i = words2(iota(0)); stj_u32(v2, (lo::<2, 4>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18724)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v58 = fla((cx.fp as u64).wrapping_add(27648), 280);
	cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(18688), &v2, 280);
	return ;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icae5ba535b30882c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v32: R<2>;
	let mut v41: bool;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v165: bool;
	let mut v114: bool;
	let mut v127: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v125: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v195: R<2>;
	let mut v302: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v236: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: R<2>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v272: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v282: bool;
	let mut v299: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	'b4: {
		v4 = k;
		v25 = ceq_r(a5, splat(4294967295u32 as u32));
		v26 = and_r(v4, v25);
		v27 = bic_r(v4, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39, v40) = (v27, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v34);
					if v41 {
						v49 = add64(a0, splat64(176u64 as u64));
						v50 = lda_u64(v49, v34);
						v54 = lda_u32(add64(v50, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
						v55 = clt_r(splat(v35 as u32), v54);
						v58 = and_r(v55, clt_r(v36, splat(2u32 as u32)));
						v59 = and_r(v34, v58);
						v60 = any(&v59);
						if v60 {
							'b14: {
								v63 = add64(a0, splat64(184u64 as u64));
								v64 = lda_u64(v63, v59);
								v65 = idca24a367738dd89(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v59, v64, a2, splat(v35 as u32));
								v66 = ceq_r(v65, splat(4294967295u32 as u32));
								v67 = v66;
								v68 = bic_r(v59, v67);
								v69 = any(&v68);
								if v69 {
									v72 = lda_u64(v49, v68);
									v79 = lda_u32(add64(v72, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v35))) as u32)), R([vdupq_n_u32(0); 2]))), v68);
									v81 = bsl_r(v68, cne_r(v79, splat(1u32 as u32)), v66);
									v84 = v81;
									break 'b14;
								} else {
									v84 = v66;
									break 'b14;
								}
							}
							'b22: {
								v85 = v84;
								v86 = and_r(v59, v85);
								v87 = bic_r(v59, v86);
								v88 = bic_r(v87, v26);
								v89 = any(&v88);
								if v89 {
									'b24: {
										v92 = ceq_r(v36, splat(0u32 as u32));
										v93 = and_r(v88, v92);
										v94 = bic_r(v88, v92);
										v95 = any(&v93);
										if v95 {
											v106 = bsl_r(v93, v65, v37);
											v107 = lda_u64(v63, v93);
											v108 = i3237961b6da08942(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v93, a0, v107, a2, a3, a4, splat(v35 as u32));
											v109 = bsl_w(v93, v108, v38);
											(v112, v113) = (v106, v109);
											break 'b24;
										} else {
											(v112, v113) = (v37, v38);
											break 'b24;
										}
									}
									'b34: {
										v114 = any(&v94);
										if v114 {
											v116 = bsl_r(v94, v65, v39);
											v117 = lda_u64(v63, v94);
											v118 = i3237961b6da08942(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, a0, v117, a2, a3, a4, splat(v35 as u32));
											v119 = bsl_w(v94, v118, v40);
											(v122, v123) = (v116, v119);
											break 'b34;
										} else {
											(v122, v123) = (v39, v40);
											break 'b34;
										}
									}
									v125 = bsl_r(v88, add_r(v36, splat(1u32 as u32)), v36);
									(v98, v99, v100, v101, v102) = (v125, v112, v113, v122, v123);
									break 'b22;
								} else {
									(v98, v99, v100, v101, v102) = (v36, v37, v38, v39, v40);
									break 'b22;
								}
							}
							v103 = bic_r(v59, v26);
							v104 = any(&v103);
							if v104 {
								v127 = v35.wrapping_add(1u32);
								(v34, v35, v36, v37, v38, v39, v40) = (v103, v127, v98, v99, v100, v101, v102);
								continue 'l3;
							} else {
								(v43, v44, v45, v46, v47) = (v98, v99, v101, v100, v102);
								break 'b9;
							}
						} else {
							(v43, v44, v45, v46, v47) = (v36, v37, v39, v38, v40);
							break 'b9;
						}
					} else {
						(v43, v44, v45, v46, v47) = (v36, v37, v39, v38, v40);
						break 'b9;
					}
				}
				if v28 {
					'b19: {
						v130 = fla((cx.fp as u64).wrapping_add(10752), 352);
						v131 = fla((cx.fp as u64).wrapping_add(22016), 352);
						v132 = (l64(a0)[first(&v27) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v27, v134);
						v136 = any(&v135);
						if v136 {
							i85f02a83d0049fbc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v27, a0, a5);
							v140 = fla((cx.fp as u64).wrapping_add(52736), 352);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v27, 352);
							break 'b19;
						} else {
							i86837df4309fd14b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v27, v132, a5);
							v144 = fla((cx.fp as u64).wrapping_add(52736), 352);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v27, 352);
							break 'b19;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v27, 352);
					v148 = fla((cx.fp as u64).wrapping_add(11052), 352);
					{ let i = words2(iota(0)); stj_u32(v27, v43, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v150 = fla((cx.fp as u64).wrapping_add(11032), 352);
					v151 = cat_w(v44, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v27, orr_r(v151, shl64(cat_w(v45, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v156 = fla((cx.fp as u64).wrapping_add(11016), 352);
					{ let i = words2(iota(0)); stj_u64(v27, v46, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v158 = fla((cx.fp as u64).wrapping_add(11024), 352);
					{ let i = words2(iota(0)); stj_u64(v27, v47, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v160 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v27, v130);
					(v162, v163, v164) = (v27, v160, splat(4294967295u32 as u32));
					'l23: loop {
						'b33: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b38: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v26);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l37: loop {
												'b45: {
													v193 = any(&v190);
													if v193 {
														v200 = add64(a0, splat64(176u64 as u64));
														v201 = lda_u64(v200, v190);
														v205 = lda_u32(add64(v201, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v190);
														v208 = and_r(clt_r(splat(v191 as u32), v205), v192);
														v209 = and_r(v190, v208);
														v210 = any(&v209);
														if v210 {
															'b48: {
																v216 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191))) as u32));
																v217 = lda_u64(v200, v209);
																v220 = lda_u32(add64(v217, cat_w(v216, R([vdupq_n_u32(0); 2]))), v209);
																v222 = ceq_r(v220, splat(3u32 as u32));
																v223 = and_r(v209, v222);
																v224 = bic_r(v209, v222);
																v225 = any(&v223);
																if v225 {
																	v228 = add64(a0, splat64(184u64 as u64));
																	v229 = lda_u64(v228, v223);
																	v230 = i3237961b6da08942(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, v229, a2, a5, v163, splat(v191 as u32));
																	v231 = lda_u64(v228, v223);
																	v232 = lda_u64(v200, v223);
																	v236 = lda_u32(add64(v232, cat_w(add_r(v216, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v223);
																	v239 = i3237961b6da08942(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, v231, a2, a5, v163, and_r(R(core::array::from_fn(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v241 = bsl_r(v223, eq64(v230, v239), v192);
																	v244 = v241;
																	break 'b48;
																} else {
																	v244 = v192;
																	break 'b48;
																}
															}
															'b53: {
																v245 = any(&v224);
																if v245 {
																	'b54: {
																		v247 = ceq_r(v220, splat(4u32 as u32));
																		v250 = orr_r(v247, ceq_r(v220, splat(5u32 as u32)));
																		v251 = and_r(v224, v250);
																		v252 = bic_r(v224, v250);
																		v253 = any(&v251);
																		if v253 {
																			v261 = lda_u64(add64(a0, splat64(184u64 as u64)), v251);
																			v262 = i3237961b6da08942(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v251, a0, v261, a2, a5, v163, splat(v191 as u32));
																			v263 = lda_u64(v200, v251);
																			v267 = lda_u32(add64(v263, cat_w(add_r(v216, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v251);
																			v268 = cat_w(v267, R([vdupq_n_u32(0); 2]));
																			v272 = lda_u32(add64(v263, cat_w(add_r(v216, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v251);
																			v278 = bsl_r(v251, eq64(v262, orr_r(v268, shl64(cat_w(v272, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v244);
																			v281 = v278;
																			break 'b54;
																		} else {
																			v281 = v244;
																			break 'b54;
																		}
																	}
																	v282 = any(&v252);
																	if v282 {
																		v285 = ceq_r(v220, splat(1u32 as u32));
																		v286 = and_r(v252, v285);
																		v287 = any(&v286);
																		if v287 {
																			v290 = add64(a0, splat64(184u64 as u64));
																			v291 = lda_u64(v290, v286);
																			v292 = i3237961b6da08942(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v286, a0, v291, a2, a5, v163, splat(v191 as u32));
																			v293 = lda_u64(v290, v286);
																			v294 = i3237961b6da08942(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v286, a0, v293, a2, a3, a4, splat(v191 as u32));
																			v296 = bsl_r(v286, eq64(v292, v294), v281);
																			v256 = v296;
																			break 'b53;
																		} else {
																			v256 = v281;
																			break 'b53;
																		}
																	} else {
																		v256 = v281;
																		break 'b53;
																	}
																} else {
																	v256 = v244;
																	break 'b53;
																}
															}
															v257 = bic_r(v209, v26);
															v258 = any(&v257);
															if v258 {
																v299 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v257, v299, v256);
																continue 'l37;
															} else {
																v195 = v256;
																break 'b45;
															}
														} else {
															v195 = v192;
															break 'b45;
														}
													} else {
														v195 = v192;
														break 'b45;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b38;
											}
										} else {
											v186 = v164;
											break 'b38;
										}
									}
									v187 = bic_r(v172, v26);
									v188 = any(&v187);
									if v188 {
										v302 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v187, v130);
										(v162, v163, v164) = (v187, v302, v186);
										continue 'l23;
									} else {
										v167 = v186;
										break 'b33;
									}
								} else {
									v167 = v164;
									break 'b33;
								}
							} else {
								v167 = v164;
								break 'b33;
							}
						}
						v168 = bsl_r(v27, v167, splat(4294967295u32 as u32));
						v32 = v168;
						break 'b4;
					}
				} else {
					v32 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v32 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

/// `k0_index_for`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb16a222587bcba3(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb1989e2c3f124ff(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v110: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 2])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words2(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb32d3c0a9002d05(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ibc82a387ef6aaad8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb814e5615dd624d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v363: R<4>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v373: R<4>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v393: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v402: R<2>;
	let mut v403: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v411: bool;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v175: R<4>;
	let mut v179: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v501: R<4>;
	let mut v502: u64;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v436: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v531: R<4>;
	let mut v535: R<4>;
	let mut v510: R<4>;
	let mut v512: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v457: R<2>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v560: u64;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v228: bool;
	let mut v568: R<4>;
	let mut v572: R<4>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v644: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v583: bool;
	let mut v647: R<4>;
	let mut v648: u64;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v645: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v656: R<4>;
	let mut v660: R<4>;
	let mut v672: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v269: R<4>;
	let mut v270: u64;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: R<2>;
	let mut v267: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v282: R<4>;
	let mut v286: R<4>;
	let mut v279: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v693: R<4>;
	let mut v694: u64;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v701: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v336: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v708: R<4>;
	let mut v712: R<4>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v723: R<2>;
	let mut v771: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v631: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v728: R<2>;
	let mut v730: R<2>;
	let mut v733: R<2>;
	let mut v786: R<4>;
	let mut v787: u64;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: bool;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v795: R<4>;
	let mut v799: R<4>;
	let mut v807: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v821: bool;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v961: R<2>;
	let mut v962: u32;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v754: R<2>;
	let mut v833: R<4>;
	let mut v834: R<4>;
	let mut v835: u64;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: bool;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v966: bool;
	let mut v843: R<4>;
	let mut v847: R<4>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v851: R<2>;
	let mut v853: R<2>;
	let mut v854: u32;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v858: bool;
	let mut v987: R<4>;
	let mut v988: u64;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: bool;
	let mut v995: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v1002: R<4>;
	let mut v1006: R<4>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v863: R<2>;
	let mut v864: R<4>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1019: R<2>;
	let mut v883: R<4>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: bool;
	let mut v892: R<2>;
	let mut v1024: R<4>;
	let mut v1025: u64;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: bool;
	let mut v1032: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v897: R<4>;
	let mut v898: u64;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v905: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v1036: R<4>;
	let mut v1040: R<4>;
	let mut v1033: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1051: R<2>;
	let mut v910: R<4>;
	let mut v914: R<4>;
	let mut v907: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v925: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: bool;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v1056: R<2>;
	let mut v1058: R<2>;
	let mut v1061: R<2>;
	let mut v930: R<2>;
	let mut v932: R<2>;
	let mut v935: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: bool;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: bool;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1075: R<2>;
	let mut v1076: bool;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v949: R<2>;
	let mut v950: bool;
	let mut v1082: u32;
	let mut v956: u32;
	'b5: {
		v2 = k;
		v13 = 0u32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v39 = i24d97a396c04279d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v69 = add64(a0, splat64(200u64 as u64));
						v70 = lda_u32(v69, v55);
						v72 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v79 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v72, v70), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v55);
						v81 = i65624a45bcb631aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = i3e723a6f6cfadeab(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
						v86 = ceq_r(v81, splat(4294967295u32 as u32));
						v87 = and_r(v55, v86);
						v88 = any(&v87);
						if v88 {
							'b14: {
								v98 = cne_r(v84, splat(4294967295u32 as u32));
								v99 = and_r(v87, v98);
								v100 = bic_r(v87, v98);
								v101 = any(&v99);
								if v101 {
									v109 = ia32d39f58ee159dc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
									v112 = v109;
									break 'b14;
								} else {
									v112 = splat(v13 as u32);
									break 'b14;
								}
							}
							v114 = bsl_r(v87, bsl_r(v100, splat(0u32 as u32), v112), splat(0u32 as u32));
							v115 = orr_r(v42, v87);
							(v104, v105) = (v115, v114);
							break 'b11;
						} else {
							(v104, v105) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v106 = bic_r(v55, v104);
					v107 = any(&v106);
					if v107 {
						v117 = lda_u64(v33, v106);
						v119 = lda_u32(add64(v117, v48), v106);
						v122 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v123 = lda_u64(v31, v106);
						v130 = lda_u32(add64(v123, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v106);
						v131 = ceq_r(v130, splat(4294967295u32 as u32));
						v133 = and_r(v122, v131);
						v134 = and_r(v106, v133);
						v135 = bsl_r(v134, splat(0u32 as u32), v105);
						v136 = orr_r(v104, v134);
						v137 = bic_r(v106, v136);
						v138 = any(&v137);
						if v138 {
							'b31: {
								v141 = v122;
								v142 = and_r(v137, v141);
								v143 = bic_r(v137, v141);
								v144 = any(&v142);
								if v144 {
									v147 = v131;
									v148 = bic_r(v142, v147);
									v149 = any(&v148);
									if v149 {
										'b45: {
											v166 = fla((cx.fp as u64).wrapping_add(41216), 80);
											v167 = (l64(a0)[first(&v148) & 7] as u64);
											v169 = eq64(a0, splat64(v167 as u64));
											v170 = bic_r(v148, v169);
											v171 = any(&v170);
											if v171 {
												idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, a0, v130);
												v175 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v148, 80);
												break 'b45;
											} else {
												i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, v167, v130);
												v179 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v148, 80);
												break 'b45;
											}
										}
										v183 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v184 = bsl_r(v148, v183, splat(0u32 as u32));
										v152 = v184;
										break 'b31;
									} else {
										v152 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v152 = splat(v13 as u32);
									break 'b31;
								}
							}
							'b46: {
								v153 = bsl_r(v143, splat(0u32 as u32), v152);
								v154 = lda_u64(v31, v137);
								v155 = i3e723a6f6cfadeab(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v154, v83, v39);
								v156 = lda_u64(v33, v137);
								v158 = lda_u32(add64(v156, v48), v137);
								v161 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v158.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v162 = v161;
								v163 = and_r(v137, v162);
								v164 = any(&v163);
								if v164 {
									v186 = lda_u64(v66, v163);
									v187 = lda_u64(v66, v163);
									v188 = lda_u32(v69, v163);
									v190 = lda_u32(add64(v187, splat64(324u64 as u64)), v163);
									v197 = lda_u32(add64(v186, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, v188), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v163);
									v200 = bsl_r(v163, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v161);
									v203 = v200;
									break 'b46;
								} else {
									v203 = v161;
									break 'b46;
								}
							}
							'b60: {
								v204 = fla((cx.fp as u64).wrapping_add(11520), 352);
								v205 = fla((cx.fp as u64).wrapping_add(22784), 352);
								v206 = (l64(a0)[first(&v137) & 7] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v137, v208);
								v210 = any(&v209);
								if v210 {
									id1956ddcecd518c7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
									v213 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								} else {
									i4bb912750d74fc6f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v206, a1, v39, v81);
									v217 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v221 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v204);
							(v223, v224, v225, v226, v227) = (v137, v221, v136, splat(0u32 as u32), v135);
							'l66: loop {
								'b78: {
									v228 = any(&v223);
									if v228 {
										v237 = cne_r(v224, splat(4294967295u32 as u32));
										v238 = and_r(v223, v237);
										v239 = any(&v238);
										if v239 {
											'b94: {
												v242 = and_r(v238, v141);
												v243 = any(&v242);
												if v243 {
													'b105: {
														v246 = cge_r(v224, v153);
														v247 = v246;
														v248 = bic_r(v242, v247);
														v249 = any(&v248);
														if v249 {
															'b116: {
																v259 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v248, a0, v130, v224);
																v260 = cne_r(v259, splat(4294967295u32 as u32));
																v261 = v260;
																v262 = and_r(v248, v261);
																v263 = any(&v262);
																if v263 {
																	'b125: {
																		v269 = fla((cx.fp as u64).wrapping_add(41728), 80);
																		v270 = (l64(a0)[first(&v262) & 7] as u64);
																		v272 = eq64(a0, splat64(v270 as u64));
																		v273 = bic_r(v262, v272);
																		v274 = any(&v273);
																		if v274 {
																			idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v259);
																			v282 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		} else {
																			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, v270, v259);
																			v286 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		}
																	}
																	v289 = ie6d9e3f1d44bc9c8(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v130, v259, v269, v224);
																	v290 = bsl_r(v262, v289, v260);
																	v277 = v290;
																	break 'b116;
																} else {
																	v277 = v260;
																	break 'b116;
																}
															}
															v279 = bsl_r(v248, ceq_r(v277, R([vdupq_n_u32(0); 2])), v246);
															v266 = v279;
															break 'b105;
														} else {
															v266 = v246;
															break 'b105;
														}
													}
													v267 = bsl_r(v242, v266, v122);
													v252 = v267;
													break 'b94;
												} else {
													v252 = v122;
													break 'b94;
												}
											}
											'b119: {
												v253 = v252;
												v254 = and_r(v238, v253);
												v255 = bic_r(v238, v254);
												v256 = bic_r(v255, v225);
												v257 = any(&v256);
												if v257 {
													v292 = ia485f4b6842b5905(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v256, a0, a1, v39, v81, v224);
													v294 = ceq_r(v292, R([vdupq_n_u32(0); 2]));
													v295 = and_r(v256, v294);
													v296 = orr_r(v254, v295);
													v297 = bic_r(v256, v296);
													v298 = bic_r(v297, v225);
													v299 = any(&v298);
													if v299 {
														'b137: {
															v308 = cne_r(v155, splat(4294967295u32 as u32));
															v309 = v308;
															v310 = and_r(v298, v309);
															v311 = any(&v310);
															if v311 {
																v314 = lda_u64(v31, v310);
																v315 = i2ac5bccf251baebf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v310, a0, v314, v83, v39, v155, v81, v224, v203);
																v317 = bsl_r(v310, ceq_r(v315, R([vdupq_n_u32(0); 2])), v308);
																v320 = v317;
																break 'b137;
															} else {
																v320 = v308;
																break 'b137;
															}
														}
														v321 = v320;
														v322 = and_r(v298, v321);
														v323 = orr_r(v296, v322);
														v324 = bic_r(v298, v323);
														v325 = bic_r(v324, v225);
														v326 = any(&v325);
														if v326 {
															v328 = i536d58f4fa4763a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v325, a0, a1, v224, splat((1i64 as i32) as u32), a3, a4, v226);
															v329 = bsl_r(v325, v328, v226);
															if a2 {
																v332 = bsl_r(v325, v328, v227);
																v333 = orr_r(v225, v325);
																(v302, v303, v304) = (v333, v329, v332);
																break 'b119;
															} else {
																(v302, v303, v304) = (v225, v329, v227);
																break 'b119;
															}
														} else {
															(v302, v303, v304) = (v225, v226, v227);
															break 'b119;
														}
													} else {
														(v302, v303, v304) = (v225, v226, v227);
														break 'b119;
													}
												} else {
													(v302, v303, v304) = (v225, v226, v227);
													break 'b119;
												}
											}
											v305 = bic_r(v238, v302);
											v306 = any(&v305);
											if v306 {
												v336 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v305, v204);
												(v223, v224, v225, v226, v227) = (v305, v336, v302, v303, v304);
												continue 'l66;
											} else {
												(v230, v231, v232) = (v302, v303, v304);
												break 'b78;
											}
										} else {
											(v230, v231, v232) = (v225, v226, v227);
											break 'b78;
										}
									} else {
										(v230, v231, v232) = (v225, v226, v227);
										break 'b78;
									}
								}
								v233 = bic_r(v137, v230);
								v234 = any(&v233);
								if v234 {
									'b108: {
										v340 = cne_r(v155, splat(4294967295u32 as u32));
										v341 = and_r(v233, v340);
										v342 = bic_r(v233, v340);
										v343 = any(&v341);
										if v343 {
											v346 = ia32d39f58ee159dc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v341, a0, a1, v155, a2, a3, a4, v231);
											v349 = v346;
											break 'b108;
										} else {
											v349 = splat(v13 as u32);
											break 'b108;
										}
									}
									v351 = bsl_r(v233, bsl_r(v342, v231, v349), v232);
									v352 = orr_r(v230, v233);
									(v91, v92, v93) = (v352, v351, v231);
									break 'b8;
								} else {
									(v91, v92, v93) = (v230, v232, v231);
									break 'b8;
								}
							}
						} else {
							(v91, v92, v93) = (v136, v135, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v91, v92, v93) = (v104, v105, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v91, v92, v93) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v94 = bic_r(v43, v91);
			v95 = any(&v94);
			if v95 {
				'b23: {
					v354 = lda_u64(v31, v94);
					v355 = add64(a0, splat64(208u64 as u64));
					v356 = i22944b7240ff82d3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v354, v355, v39);
					v358 = cne_r(v356, splat(4294967295u32 as u32));
					v359 = and_r(v94, v358);
					v360 = any(&v359);
					if v360 {
						v363 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v359, 48);
						v365 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v366 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v368 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v356));
						v371 = lda_u32(add64(v366, cat_w(v368, R([vdupq_n_u32(0); 2]))), v359);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v359, 48);
						v373 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v377 = lda_u32(add64(v373, cat_w(add_r(v368, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v359);
						v379 = cge_r(v371, v377);
						v380 = and_r(v359, v379);
						v381 = bsl_r(v380, splat(0u32 as u32), v92);
						v382 = orr_r(v91, v380);
						v383 = bic_r(v359, v382);
						v384 = any(&v383);
						if v384 {
							v393 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v355), &v383, 48);
							v395 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v396 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v397 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v402 = lda_u32(add64(v395, mul64(cat_w(add_r(v397, v356), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v383);
							v403 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v383, a0, v402);
							(v406, v407, v408, v409, v410) = (v383, v371, v382, v93, v381);
							'l26: loop {
								'b42: {
									v411 = any(&v406);
									if v411 {
										v421 = clt_r(v407, v377);
										v422 = and_r(v406, v421);
										v423 = any(&v422);
										if v423 {
											'b56: {
												v426 = i499e7f617d6c12cc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v422, a0, a1, v403, v407);
												v428 = ceq_r(v426, R([vdupq_n_u32(0); 2]));
												v429 = and_r(v422, v428);
												v430 = bic_r(v422, v429);
												v431 = bic_r(v430, v408);
												v432 = any(&v431);
												if v432 {
													v436 = lda_u64(add64(v403, splat64(600u64 as u64)), v431);
													v442 = lda_u32(add64(v403, add64(v436, cat_w(mul_r(splat(4u32 as u32), v407), R([vdupq_n_u32(0); 2])))), v431);
													v443 = i536d58f4fa4763a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v431, a0, a1, v407, v442, a3, a4, v409);
													v444 = bsl_r(v431, v443, v409);
													if a2 {
														v453 = bsl_r(v431, v443, v410);
														v454 = orr_r(v408, v431);
														(v447, v448, v449) = (v454, v444, v453);
														break 'b56;
													} else {
														(v447, v448, v449) = (v408, v444, v410);
														break 'b56;
													}
												} else {
													(v447, v448, v449) = (v408, v409, v410);
													break 'b56;
												}
											}
											v450 = bic_r(v422, v447);
											v451 = any(&v450);
											if v451 {
												v457 = add_r(v407, splat(1u32 as u32));
												(v406, v407, v408, v409, v410) = (v450, v457, v447, v448, v449);
												continue 'l26;
											} else {
												(v413, v414, v415) = (v447, v448, v449);
												break 'b42;
											}
										} else {
											(v413, v414, v415) = (v408, v409, v410);
											break 'b42;
										}
									} else {
										(v413, v414, v415) = (v408, v409, v410);
										break 'b42;
									}
								}
								v416 = bic_r(v383, v413);
								v417 = bsl_r(v416, v414, v415);
								v418 = orr_r(v413, v416);
								(v387, v388, v389) = (v418, v417, v414);
								break 'b23;
							}
						} else {
							(v387, v388, v389) = (v382, v381, v93);
							break 'b23;
						}
					} else {
						(v387, v388, v389) = (v91, v92, v93);
						break 'b23;
					}
				}
				v390 = bic_r(v94, v387);
				v391 = any(&v390);
				if v391 {
					v460 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v390, 48);
					v462 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v463 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v464 = cle_r(v463, splat(1u32 as u32));
					v465 = v464;
					v466 = bic_r(v390, v465);
					v467 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v468 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v472 = ceq_r(orr_r(v464, ceq_r(v468, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v473 = and_r(v390, v472);
					v474 = bsl_r(v473, splat(0u32 as u32), v388);
					v475 = orr_r(v387, v473);
					v476 = bic_r(v390, v475);
					v477 = any(&v476);
					if v477 {
						'b51: {
							v480 = lda_u64(v31, v476);
							v481 = mul_r(splat(8u32 as u32), v39);
							v487 = lda_u32(add64(v480, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v481, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v476);
							v488 = lda_u64(v31, v476);
							v494 = lda_u32(add64(v488, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v481, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v476);
							v495 = ceq_r(v487, splat(4294967295u32 as u32));
							v496 = v495;
							v497 = bic_r(v476, v496);
							v498 = any(&v497);
							if v498 {
								'b57: {
									v501 = fla((cx.fp as u64).wrapping_add(41216), 80);
									v502 = (l64(a0)[first(&v497) & 7] as u64);
									v504 = eq64(a0, splat64(v502 as u64));
									v505 = bic_r(v497, v504);
									v506 = any(&v505);
									if v506 {
										idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, a0, v487);
										v531 = fla((cx.fp as u64).wrapping_add(53248), 80);
										cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v497, 80);
										break 'b57;
									} else {
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, v502, v487);
										v535 = fla((cx.fp as u64).wrapping_add(53248), 80);
										cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v497, 80);
										break 'b57;
									}
								}
								v539 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v540 = bsl_r(v497, v539, splat(0u32 as u32));
								v509 = v540;
								break 'b51;
							} else {
								v509 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b65: {
							v510 = lda_u64(v33, v476);
							v512 = lda_u32(add64(v510, v48), v476);
							v516 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v512.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v517 = bic_r(v476, v516);
							v519 = bsl_r(v517, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v520 = ic7e70a716d76c597(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, a0);
							v521 = v519;
							v522 = i1334b39319cf35e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v521, v520);
							v523 = sub_r(R([vdupq_n_u32(0); 2]), v521);
							v524 = i1334b39319cf35e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v523, v520);
							v526 = ceq_r(v494, splat(4294967295u32 as u32));
							v527 = and_r(v476, v526);
							v528 = any(&v527);
							if v528 {
								v544 = orr_r(v495, ceq_r(v524, R([vdupq_n_u32(0); 2])));
								v545 = and_r(v527, v544);
								v546 = bsl_r(v545, splat(0u32 as u32), v474);
								v547 = orr_r(v475, v545);
								v548 = bic_r(v527, v547);
								v549 = any(&v548);
								if v549 {
									'b73: {
										v558 = fla((cx.fp as u64).wrapping_add(11776), 352);
										v559 = fla((cx.fp as u64).wrapping_add(23040), 352);
										v560 = (l64(a0)[first(&v548) & 7] as u64);
										v562 = eq64(a0, splat64(v560 as u64));
										v563 = bic_r(v548, v562);
										v564 = any(&v563);
										if v564 {
											i85f02a83d0049fbc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, v487);
											v568 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										} else {
											i86837df4309fd14b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v560, v487);
											v572 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										}
									}
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v548, 352);
									v576 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v558);
									(v578, v579, v580, v581, v582) = (v548, v576, v547, v389, v546);
									'l79: loop {
										'b99: {
											v583 = any(&v578);
											if v583 {
												v593 = cne_r(v579, splat(4294967295u32 as u32));
												v594 = and_r(v578, v593);
												v595 = any(&v594);
												if v595 {
													'b120: {
														v598 = ia485f4b6842b5905(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v594, a0, a1, v39, v487, v579);
														v599 = ceq_r(v598, R([vdupq_n_u32(0); 2]));
														v600 = v599;
														v601 = bic_r(v594, v600);
														v602 = any(&v601);
														if v602 {
															v605 = i27aa580ffa91e257(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v601, a0, a1, v39, v579, (-1i64 as i32));
															v607 = bsl_r(v601, ceq_r(v605, R([vdupq_n_u32(0); 2])), v599);
															v610 = v607;
															break 'b120;
														} else {
															v610 = v599;
															break 'b120;
														}
													}
													'b140: {
														v611 = v610;
														v612 = and_r(v594, v611);
														v613 = bic_r(v594, v612);
														v614 = bic_r(v613, v580);
														v615 = any(&v614);
														if v615 {
															v617 = i536d58f4fa4763a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v614, a0, a1, v579, v523, a3, a4, v581);
															v618 = bsl_r(v614, v617, v581);
															if a2 {
																v627 = bsl_r(v614, v617, v582);
																v628 = orr_r(v580, v614);
																(v621, v622, v623) = (v628, v618, v627);
																break 'b140;
															} else {
																(v621, v622, v623) = (v580, v618, v582);
																break 'b140;
															}
														} else {
															(v621, v622, v623) = (v580, v581, v582);
															break 'b140;
														}
													}
													v624 = bic_r(v594, v621);
													v625 = any(&v624);
													if v625 {
														v631 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v624, v558);
														(v578, v579, v580, v581, v582) = (v624, v631, v621, v622, v623);
														continue 'l79;
													} else {
														(v585, v586, v587) = (v621, v622, v623);
														break 'b99;
													}
												} else {
													(v585, v586, v587) = (v580, v581, v582);
													break 'b99;
												}
											} else {
												(v585, v586, v587) = (v580, v581, v582);
												break 'b99;
											}
										}
										v588 = bic_r(v548, v585);
										v589 = bsl_r(v588, v586, v587);
										v590 = orr_r(v585, v588);
										(v552, v553, v554) = (v590, v586, v589);
										break 'b65;
									}
								} else {
									(v552, v553, v554) = (v547, v389, v546);
									break 'b65;
								}
							} else {
								(v552, v553, v554) = (v475, v389, v474);
								break 'b65;
							}
						}
						v555 = bic_r(v476, v552);
						v556 = any(&v555);
						if v556 {
							'b82: {
								v634 = v522;
								v635 = and_r(v555, v634);
								v636 = bic_r(v555, v634);
								v637 = any(&v635);
								if v637 {
									v640 = bic_r(v635, v526);
									v641 = any(&v640);
									if v641 {
										'b100: {
											v647 = fla((cx.fp as u64).wrapping_add(41216), 80);
											v648 = (l64(a0)[first(&v640) & 7] as u64);
											v650 = eq64(a0, splat64(v648 as u64));
											v651 = bic_r(v640, v650);
											v652 = any(&v651);
											if v652 {
												idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, a0, v494);
												v656 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v640, 80);
												break 'b100;
											} else {
												i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, v648, v494);
												v660 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v640, 80);
												break 'b100;
											}
										}
										v664 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v665 = bsl_r(v640, v664, splat(0u32 as u32));
										v644 = v665;
										break 'b82;
									} else {
										v644 = splat(0u32 as u32);
										break 'b82;
									}
								} else {
									v644 = splat(v13 as u32);
									break 'b82;
								}
							}
							v645 = bsl_r(v636, v509, v644);
							(v667, v668, v669, v670, v671) = (v555, v509, v552, v553, v554);
							'l91: loop {
								'b113: {
									v672 = any(&v667);
									if v672 {
										v681 = clt_r(v668, v645);
										v682 = and_r(v667, v681);
										v683 = any(&v682);
										if v683 {
											'b134: {
												v686 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v682, a0, v494, v668);
												v687 = cne_r(v686, splat(4294967295u32 as u32));
												v688 = v687;
												v689 = and_r(v682, v688);
												v690 = any(&v689);
												if v690 {
													'b141: {
														v693 = fla((cx.fp as u64).wrapping_add(41728), 80);
														v694 = (l64(a0)[first(&v689) & 7] as u64);
														v696 = eq64(a0, splat64(v694 as u64));
														v697 = bic_r(v689, v696);
														v698 = any(&v697);
														if v698 {
															idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v686);
															v708 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														} else {
															i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, v694, v686);
															v712 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														}
													}
													v715 = ie6d9e3f1d44bc9c8(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v494, v686, v693, v668);
													v716 = bsl_r(v689, v715, v687);
													v701 = v716;
													break 'b134;
												} else {
													v701 = v687;
													break 'b134;
												}
											}
											'b149: {
												v702 = ceq_r(v701, R([vdupq_n_u32(0); 2]));
												v703 = v702;
												v704 = bic_r(v682, v703);
												v705 = any(&v704);
												if v705 {
													v718 = ia485f4b6842b5905(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v704, a0, a1, v39, v494, v668);
													v720 = bsl_r(v704, ceq_r(v718, R([vdupq_n_u32(0); 2])), v702);
													v723 = v720;
													break 'b149;
												} else {
													v723 = v702;
													break 'b149;
												}
											}
											'b159: {
												v724 = v723;
												v725 = bic_r(v682, v724);
												v726 = any(&v725);
												if v726 {
													v728 = i27aa580ffa91e257(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v725, a0, a1, v39, v668, (1i64 as i32));
													v730 = bsl_r(v725, ceq_r(v728, R([vdupq_n_u32(0); 2])), v723);
													v733 = v730;
													break 'b159;
												} else {
													v733 = v723;
													break 'b159;
												}
											}
											'b171: {
												v734 = v733;
												v735 = and_r(v682, v734);
												v736 = bic_r(v682, v735);
												v737 = bic_r(v736, v669);
												v738 = any(&v737);
												if v738 {
													v740 = i536d58f4fa4763a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v737, a0, a1, v668, v521, a3, a4, v670);
													v741 = bsl_r(v737, v740, v670);
													if a2 {
														v750 = bsl_r(v737, v740, v671);
														v751 = orr_r(v669, v737);
														(v744, v745, v746) = (v751, v741, v750);
														break 'b171;
													} else {
														(v744, v745, v746) = (v669, v741, v671);
														break 'b171;
													}
												} else {
													(v744, v745, v746) = (v669, v670, v671);
													break 'b171;
												}
											}
											v747 = bic_r(v682, v744);
											v748 = any(&v747);
											if v748 {
												v754 = add_r(v668, splat(1u32 as u32));
												(v667, v668, v669, v670, v671) = (v747, v754, v744, v745, v746);
												continue 'l91;
											} else {
												(v674, v675, v676) = (v744, v745, v746);
												break 'b113;
											}
										} else {
											(v674, v675, v676) = (v669, v670, v671);
											break 'b113;
										}
									} else {
										(v674, v675, v676) = (v669, v670, v671);
										break 'b113;
									}
								}
								v677 = bic_r(v555, v674);
								v678 = any(&v677);
								if v678 {
									v759 = orr_r(v495, ceq_r(v524, R([vdupq_n_u32(0); 2])));
									v760 = and_r(v677, v759);
									v761 = bsl_r(v760, v675, v676);
									v762 = orr_r(v674, v760);
									v763 = bic_r(v677, v762);
									v764 = any(&v763);
									if v764 {
										(v769, v770) = (v763, v494);
										'l144: loop {
											'b158: {
												v771 = any(&v769);
												if v771 {
													v778 = cne_r(v770, splat(4294967295u32 as u32));
													v781 = and_r(v778, cne_r(v770, v487));
													v782 = and_r(v769, v781);
													v783 = any(&v782);
													if v783 {
														'b166: {
															v786 = fla((cx.fp as u64).wrapping_add(12032), 80);
															v787 = (l64(a0)[first(&v782) & 7] as u64);
															v789 = eq64(a0, splat64(v787 as u64));
															v790 = bic_r(v782, v789);
															v791 = any(&v790);
															if v791 {
																idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, a0, v770);
																v795 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v782, 80);
																break 'b166;
															} else {
																i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, v787, v770);
																v799 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v782, 80);
																break 'b166;
															}
														}
														v803 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v804 = bsl_r(v782, v803, v770);
														v805 = bic_r(v782, v762);
														(v769, v770) = (v805, v804);
														continue 'l144;
													} else {
														break 'b158;
													}
												} else {
													break 'b158;
												}
											}
											'b168: {
												v774 = ceq_r(v770, v487);
												v775 = and_r(v763, v774);
												v776 = any(&v775);
												if v776 {
													v807 = bsl_r(v775, v494, v770);
													(v816, v817, v818, v819, v820) = (v775, v807, v762, v675, v761);
													'l167: loop {
														'b180: {
															v821 = any(&v816);
															if v821 {
																v828 = cne_r(v817, v487);
																v829 = and_r(v816, v828);
																v830 = any(&v829);
																if v830 {
																	'b186: {
																		v833 = fla((cx.fp as u64).wrapping_add(12032), 80);
																		v834 = fla((cx.fp as u64).wrapping_add(14592), 80);
																		v835 = (l64(a0)[first(&v829) & 7] as u64);
																		v837 = eq64(a0, splat64(v835 as u64));
																		v838 = bic_r(v829, v837);
																		v839 = any(&v838);
																		if v839 {
																			idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, a0, v817);
																			v843 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		} else {
																			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v835, v817);
																			v847 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v829, 80);
																	v851 = ib5c2441d277f905c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v833);
																	(v853, v854, v855, v856, v857) = (v829, 0u32, v818, v819, v820);
																	'l190: loop {
																		'b200: {
																			v858 = any(&v853);
																			if v858 {
																				v869 = clt_r(splat(v854 as u32), v851);
																				v870 = and_r(v853, v869);
																				v871 = any(&v870);
																				if v871 {
																					'b211: {
																						v874 = i79bbea888788699e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v870, a0, v833, splat(v854 as u32));
																						v875 = ceq_r(v874, splat(4294967295u32 as u32));
																						v877 = orr_r(v875, cge_r(v874, v509));
																						v878 = v877;
																						v879 = bic_r(v870, v878);
																						v880 = any(&v879);
																						if v880 {
																							'b219: {
																								v883 = fla((cx.fp as u64).wrapping_add(12084), 80);
																								v884 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																								v885 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v879, a0, v884, v874);
																								v886 = cne_r(v885, splat(4294967295u32 as u32));
																								v887 = v886;
																								v888 = and_r(v879, v887);
																								v889 = any(&v888);
																								if v889 {
																									'b224: {
																										v897 = fla((cx.fp as u64).wrapping_add(41728), 80);
																										v898 = (l64(a0)[first(&v888) & 7] as u64);
																										v900 = eq64(a0, splat64(v898 as u64));
																										v901 = bic_r(v888, v900);
																										v902 = any(&v901);
																										if v902 {
																											idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v885);
																											v910 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										} else {
																											i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, v898, v885);
																											v914 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										}
																									}
																									v917 = ie6d9e3f1d44bc9c8(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v884, v885, v897, v874);
																									v918 = bsl_r(v888, v917, v886);
																									v905 = v918;
																									break 'b219;
																								} else {
																									v905 = v886;
																									break 'b219;
																								}
																							}
																							v907 = bsl_r(v879, ceq_r(v905, R([vdupq_n_u32(0); 2])), v877);
																							v892 = v907;
																							break 'b211;
																						} else {
																							v892 = v877;
																							break 'b211;
																						}
																					}
																					'b225: {
																						v893 = v892;
																						v894 = bic_r(v870, v893);
																						v895 = any(&v894);
																						if v895 {
																							v920 = ia485f4b6842b5905(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v894, a0, a1, v39, v487, v874);
																							v922 = bsl_r(v894, ceq_r(v920, R([vdupq_n_u32(0); 2])), v892);
																							v925 = v922;
																							break 'b225;
																						} else {
																							v925 = v892;
																							break 'b225;
																						}
																					}
																					'b231: {
																						v926 = v925;
																						v927 = bic_r(v870, v926);
																						v928 = any(&v927);
																						if v928 {
																							v930 = i27aa580ffa91e257(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v927, a0, a1, v39, v874, (-1i64 as i32));
																							v932 = bsl_r(v927, ceq_r(v930, R([vdupq_n_u32(0); 2])), v925);
																							v935 = v932;
																							break 'b231;
																						} else {
																							v935 = v925;
																							break 'b231;
																						}
																					}
																					'b241: {
																						v936 = v935;
																						v937 = and_r(v870, v936);
																						v938 = bic_r(v870, v937);
																						v939 = bic_r(v938, v855);
																						v940 = any(&v939);
																						if v940 {
																							v942 = i536d58f4fa4763a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v939, a0, a1, v874, v523, a3, a4, v856);
																							v943 = bsl_r(v939, v942, v856);
																							if a2 {
																								v952 = bsl_r(v939, v942, v857);
																								v953 = orr_r(v855, v939);
																								(v946, v947, v948) = (v953, v943, v952);
																								break 'b241;
																							} else {
																								(v946, v947, v948) = (v855, v943, v857);
																								break 'b241;
																							}
																						} else {
																							(v946, v947, v948) = (v855, v856, v857);
																							break 'b241;
																						}
																					}
																					v949 = bic_r(v870, v946);
																					v950 = any(&v949);
																					if v950 {
																						v956 = v854.wrapping_add(1u32);
																						(v853, v854, v855, v856, v857) = (v949, v956, v946, v947, v948);
																						continue 'l190;
																					} else {
																						(v860, v861, v862) = (v946, v947, v948);
																						break 'b200;
																					}
																				} else {
																					(v860, v861, v862) = (v855, v856, v857);
																					break 'b200;
																				}
																			} else {
																				(v860, v861, v862) = (v855, v856, v857);
																				break 'b200;
																			}
																		}
																		v863 = bic_r(v829, v860);
																		v864 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v865 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v866 = bsl_r(v863, v865, v817);
																		(v816, v817, v818, v819, v820) = (v863, v866, v860, v861, v862);
																		continue 'l167;
																	}
																} else {
																	break 'b180;
																}
															} else {
																break 'b180;
															}
														}
														v823 = bic_r(v775, v818);
														v824 = bsl_r(v823, v819, v820);
														v825 = orr_r(v818, v823);
														(v810, v811, v812) = (v825, v819, v824);
														break 'b168;
													}
												} else {
													(v810, v811, v812) = (v762, v675, v761);
													break 'b168;
												}
											}
											v813 = bic_r(v763, v810);
											v814 = any(&v813);
											if v814 {
												(v961, v962, v963, v964, v965) = (v813, 0u32, v810, v811, v812);
												'l181: loop {
													'b189: {
														v966 = any(&v961);
														if v966 {
															v975 = clt_r(splat(v962 as u32), v509);
															v976 = and_r(v961, v975);
															v977 = any(&v976);
															if v977 {
																'b197: {
																	v980 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v976, a0, v487, splat(v962 as u32));
																	v981 = cne_r(v980, splat(4294967295u32 as u32));
																	v982 = v981;
																	v983 = and_r(v976, v982);
																	v984 = any(&v983);
																	if v984 {
																		'b201: {
																			v987 = fla((cx.fp as u64).wrapping_add(41728), 80);
																			v988 = (l64(a0)[first(&v983) & 7] as u64);
																			v990 = eq64(a0, splat64(v988 as u64));
																			v991 = bic_r(v983, v990);
																			v992 = any(&v991);
																			if v992 {
																				idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v980);
																				v1002 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			} else {
																				i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, v988, v980);
																				v1006 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			}
																		}
																		v1009 = ie6d9e3f1d44bc9c8(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v487, v980, v987, splat(v962 as u32));
																		v1010 = bsl_r(v983, v1009, v981);
																		v995 = v1010;
																		break 'b197;
																	} else {
																		v995 = v981;
																		break 'b197;
																	}
																}
																'b208: {
																	v996 = ceq_r(v995, R([vdupq_n_u32(0); 2]));
																	v997 = v996;
																	v998 = bic_r(v976, v997);
																	v999 = any(&v998);
																	if v999 {
																		'b214: {
																			v1012 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v998, a0, v494, splat(v962 as u32));
																			v1013 = cne_r(v1012, splat(4294967295u32 as u32));
																			v1014 = v1013;
																			v1015 = and_r(v998, v1014);
																			v1016 = any(&v1015);
																			if v1016 {
																				'b222: {
																					v1024 = fla((cx.fp as u64).wrapping_add(41728), 80);
																					v1025 = (l64(a0)[first(&v1015) & 7] as u64);
																					v1027 = eq64(a0, splat64(v1025 as u64));
																					v1028 = bic_r(v1015, v1027);
																					v1029 = any(&v1028);
																					if v1029 {
																						idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v1012);
																						v1036 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					} else {
																						i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, v1025, v1012);
																						v1040 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					}
																				}
																				v1043 = ie6d9e3f1d44bc9c8(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v494, v1012, v1024, splat(v962 as u32));
																				v1044 = bsl_r(v1015, v1043, v1013);
																				v1032 = v1044;
																				break 'b214;
																			} else {
																				v1032 = v1013;
																				break 'b214;
																			}
																		}
																		v1033 = bsl_r(v998, v1032, v996);
																		v1019 = v1033;
																		break 'b208;
																	} else {
																		v1019 = v996;
																		break 'b208;
																	}
																}
																'b223: {
																	v1020 = v1019;
																	v1021 = bic_r(v976, v1020);
																	v1022 = any(&v1021);
																	if v1022 {
																		v1046 = ia485f4b6842b5905(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1021, a0, a1, v39, v487, splat(v962 as u32));
																		v1048 = bsl_r(v1021, ceq_r(v1046, R([vdupq_n_u32(0); 2])), v1019);
																		v1051 = v1048;
																		break 'b223;
																	} else {
																		v1051 = v1019;
																		break 'b223;
																	}
																}
																'b230: {
																	v1052 = v1051;
																	v1053 = bic_r(v976, v1052);
																	v1054 = any(&v1053);
																	if v1054 {
																		v1056 = i27aa580ffa91e257(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1053, a0, a1, v39, splat(v962 as u32), (-1i64 as i32));
																		v1058 = bsl_r(v1053, ceq_r(v1056, R([vdupq_n_u32(0); 2])), v1051);
																		v1061 = v1058;
																		break 'b230;
																	} else {
																		v1061 = v1051;
																		break 'b230;
																	}
																}
																'b238: {
																	v1062 = v1061;
																	v1063 = and_r(v976, v1062);
																	v1064 = bic_r(v976, v1063);
																	v1065 = bic_r(v1064, v963);
																	v1066 = any(&v1065);
																	if v1066 {
																		v1068 = i536d58f4fa4763a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1065, a0, a1, splat(v962 as u32), v523, a3, a4, v964);
																		v1069 = bsl_r(v1065, v1068, v964);
																		if a2 {
																			v1078 = bsl_r(v1065, v1068, v965);
																			v1079 = orr_r(v963, v1065);
																			(v1072, v1073, v1074) = (v1079, v1069, v1078);
																			break 'b238;
																		} else {
																			(v1072, v1073, v1074) = (v963, v1069, v965);
																			break 'b238;
																		}
																	} else {
																		(v1072, v1073, v1074) = (v963, v964, v965);
																		break 'b238;
																	}
																}
																v1075 = bic_r(v976, v1072);
																v1076 = any(&v1075);
																if v1076 {
																	v1082 = v962.wrapping_add(1u32);
																	(v961, v962, v963, v964, v965) = (v1075, v1082, v1072, v1073, v1074);
																	continue 'l181;
																} else {
																	(v968, v969, v970) = (v1072, v1073, v1074);
																	break 'b189;
																}
															} else {
																(v968, v969, v970) = (v963, v964, v965);
																break 'b189;
															}
														} else {
															(v968, v969, v970) = (v963, v964, v965);
															break 'b189;
														}
													}
													v971 = bic_r(v813, v968);
													v972 = bsl_r(v971, v969, v970);
													v59 = v972;
													break 'b5;
												}
											} else {
												v59 = v812;
												break 'b5;
											}
										}
									} else {
										v59 = v761;
										break 'b5;
									}
								} else {
									v59 = v676;
									break 'b5;
								}
							}
						} else {
							v59 = v554;
							break 'b5;
						}
					} else {
						v59 = v474;
						break 'b5;
					}
				} else {
					v59 = v388;
					break 'b5;
				}
			} else {
				v59 = v92;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb885b01436ee5ee(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	id3341a55e0e16895(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

