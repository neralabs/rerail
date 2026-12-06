//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if830dab4ac5bb0b5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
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
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v174: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v194: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v222: R<2>;
	let mut v223: u64;
	v12 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(43008);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v12, v99);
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
		v110 = and_r(v12, v109);
		v111 = bic_r(v12, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v128 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v130);
				v133 = (((v78.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v133);
				v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v81 as u64)) as *const u32).read_unaligned();
				v138 = i06d22705c61b37e8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v131, v134, v125, v92, v137, v136);
				v139 = v125.wrapping_add(324u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v140 as u32), v92), splat(3u32 as u32))));
				v146 = add64(splat64(v125 as u64), cat_w(v144, R([vdupq_n_u32(0); 2])));
				v147 = cne_r(v138, splat(4294967295u32 as u32));
				v149 = and_r(v147, cne_r(v138, splat(4294967294u32 as u32)));
				v151 = and_r(v149, cne_r(v138, splat(4294967293u32 as u32)));
				v154 = and_r(v151, cne_r(v138, splat(4294967292u32 as u32)));
				v155 = bic_r(v111, v154);
				{ let i = words2(v144); stj_u32(v111, bsl_r(v155, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v125 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v159 = ceq_r(v138, splat(4294967294u32 as u32));
				v160 = and_r(v111, v159);
				v161 = bic_r(v111, v159);
				v162 = any(&v160);
				if v162 {
					v165 = fla((cx.fp as u64).wrapping_add(21504), 56);
					v167 = (((v78.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v64, v167);
					v170 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v171 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v64, v170);
					v172 = fla((cx.fp as u64).wrapping_add(23296), 56);
					i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v78, v128, v168, 5u32, v136, 2u32, v171);
					v174 = (cx.fp as u64).wrapping_add(29696);
					cpy(at((cx.fp as u64).wrapping_add(23296), iota(0), 56), [(v174 as u64); 8], &v160, 56);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23296), &v160, 56);
					v177 = v128.wrapping_add(480u64);
					v178 = (((v139 as u64)) as *const u32).read_unaligned();
					v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v92), splat(1u32 as u32))));
					v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v160, v182), 1);
					v188 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v185), splat(2u32 as u32)));
					v190 = add64(splat64(v177 as u64), cat_w(v188, R([vdupq_n_u32(0); 2])));
					v191 = i6db9c64c7a0b024a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, splat64(v64 as u64), splat64(v131 as u64), splat64(v134 as u64), v165, splat64(v125 as u64), v92);
					{ let a = at(0u64.wrapping_add((v177 as u64)), v188, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v191)))); let ys = [0; 8]; let b = bits(&v160); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v197 = any(&v161);
			if v197 {
				'b18: {
					v200 = ceq_r(v138, splat(4294967293u32 as u32));
					v201 = and_r(v161, v200);
					v202 = bic_r(v161, v200);
					v203 = any(&v201);
					if v203 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v201); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v208 = v89.wrapping_add(360u64);
						(((v208 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v213 = any(&v202);
				if v213 {
					v216 = ceq_r(v138, splat(4294967292u32 as u32));
					v217 = and_r(v202, v216);
					v218 = any(&v217);
					if v218 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v217); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v223 = v89.wrapping_add(360u64);
						(((v223 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8544f28f0a7fcf3(cx: Cx) {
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
	i09618ab893861cda(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if856fe44cf9693f7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `phase_stats`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if861680ebcdcec63(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((cx.fp as u64).wrapping_add(3584), 288);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v37); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v39); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = i59d8b5744049e18f(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32(add64(v25, v35), v44);
				v84 = lda_u32(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = idc6b3a96e1f973d9(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i87b852765ea5d421(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = i8160bd73ae402145(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = i8160bd73ae402145(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 2]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `stats_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if86596f9379fb62b(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v60: u32;
	let mut v70: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: u64;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(7168);
	v23 = v22.wrapping_add(40u64);
	v24 = (cx.fp as u64).wrapping_add(16640);
	i67d194840beac96b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
	v26 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 248);
	core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 248);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v22 as u64)) as *mut u32).write_unaligned(((v30 as u32)));
	v33 = (cx.fp as u64).wrapping_add(7172);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(((v35 as u32)));
	v38 = (cx.fp as u64).wrapping_add(7176);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
	v43 = (cx.fp as u64).wrapping_add(7180);
	(((v43 as u64)) as *mut u32).write_unaligned(v21);
	v45 = (cx.fp as u64).wrapping_add(7184);
	(((v45 as u64)) as *mut u32).write_unaligned(6u32);
	v47 = (cx.fp as u64).wrapping_add(7188);
	(((v47 as u64)) as *mut u32).write_unaligned(2u32);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = v22.wrapping_add(24u64);
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = v51.wrapping_add(v53);
			if ((v50 == 0u32)) {
				v60 = i8fd133074f427cd2(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = (((v22.wrapping_add(v53) as u64)) as *const u32).read_unaligned();
				v68 = (((a1.wrapping_add(((v63.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			(((v54 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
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
		v57 = (cx.fp as u64).wrapping_add(25088);
		core::ptr::copy((v22 as u64) as *const u8, (v57 as u64) as *mut u8, 288);
		return ;
	}
}

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if871e1dc14167e5f(cx: Cx) {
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
	i4ecd079a4b161e76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `i128_min`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if87dea05cb4c7871(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v10;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v6;
			break 'b11;
		} else {
			v27 = v8;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8bbf44c7b413be9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8e4a09d00c7b00a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = ib5cfa055212c5d71(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = i4862526078395e82(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i04837238d2353f8a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8fed270a270e67e(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let v = words2(v4); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words2(v12); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if92bae00337ffae3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v161: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: R<2>;
	let mut v185: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(53760);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let p = ((cx.fp as u64).wrapping_add(29696)) as *mut u32; let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v104.0[r], v.0[r], o)); } }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v119 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v120 = i2eced6410d56d9e9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(36864);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(31232), 152);
				zrob((cx.fp as u64).wrapping_add(31232), &v104, 152);
				zro(at((cx.fp as u64).wrapping_add(31232), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(31268), 152);
				zro(at((cx.fp as u64).wrapping_add(31268), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31268)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(31304), 152);
				zro(at((cx.fp as u64).wrapping_add(31304), iota(0), 152), &v104, 72);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(31304)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(31376), 152);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(31376)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(31380), 152);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(31380)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v105 {
					v154 = 0u32;
					'l13: loop {
						v155 = add64(v135, splat64(36u64 as u64));
						v156 = (v154 as u64);
						v157 = v156.wrapping_mul(4u64);
						v158 = add64(v155, splat64(v157 as u64));
						v161 = 436u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32)));
						v165 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v85), splat(v154 as u32))));
						v168 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v165), 1);
						{ let i = words2(iota(0)); stj_u32(v104, v168, |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(36u64).wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v170 = add64(v135, splat64(72u64 as u64));
						v171 = v156.wrapping_mul(8u64);
						v172 = add64(v170, splat64(v171 as u64));
						v177 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v178 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v177);
						{ let i = words2(iota(0)); stj_u64(v104, splat64(v178 as u64), |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(72u64).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						if v105 {
							v185 = v154.wrapping_add(1u32);
							if v105 {
								if ((v185 < 9u32)) {
									v154 = v185;
									continue 'l13;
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
			}
			v181 = i8cb19b9be40d74b8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_ends_here`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9575a5c5830a4eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `own_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa1963921d891bf9(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v24: R<4>;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: u32;
	let mut v44: R<4>;
	v3 = k;
	v13 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = fla((cx.fp as u64).wrapping_add(7168), 248);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(7176), 248);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(7184), 248);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v3, splat(((v26 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(7188), 248);
	v30 = fla((cx.fp as u64).wrapping_add(15104), 64);
	i474c12108793593e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, splat(v13 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
	v35 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words2(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(7192), 248);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if ((v39 != 0u32)) { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), [(a0 as u64); 8], &v3, 216);
	v44 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa53989b21418ac2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v19); stj_u8(v2, splat(((v20 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return v21;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa7a2ae7aa6aeee7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa7c731a43dc70a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `wv_xbound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa8ee339b0e9203b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v67: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v161: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v255: R<4>;
	let mut v259: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v191: R<4>;
	let mut v195: R<4>;
	let mut v291: R<4>;
	let mut v295: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v324: R<4>;
	let mut v325: u64;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v333: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v351: bool;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<4>;
	let mut v371: u64;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v379: R<4>;
	let mut v383: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v396: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: u64;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v398: R<2>;
	let mut v416: R<4>;
	let mut v420: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32(add64(v28, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v33 = i24d97a396c04279d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v38 = lda_u32(add64(v34, v36), v1);
		v40 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(208u64 as u64));
						v58 = i523c60862b95c836(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((cx.fp as u64).wrapping_add(35848), 56);
							v72 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v77 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v61);
							v78 = i021643b640cda452(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((cx.fp as u64).wrapping_add(35840), 56);
						cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((cx.fp as u64).wrapping_add(35880), 56);
						v96 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((cx.fp as u64).wrapping_add(35884), 56);
						v101 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
						v117 = lda_u32(add64(v113, splat64(324u64 as u64)), v50);
						v124 = lda_u32(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v117, v115), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
						v126 = i43ec742fb9e50543(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v50, a0, v33, v40, v124);
						v127 = lda_u64(v25, v50);
						v129 = i9a8020198f614d91(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v50, v127, add64(a0, splat64(208u64 as u64)), v33);
						v131 = cne_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v50, v131);
						v133 = bic_r(v50, v131);
						v134 = any(&v132);
						if v134 {
							v142 = i0e06b8068b7d5072(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v132, a0, a1, v129);
							v145 = v142;
							break 'b17;
						} else {
							v145 = splat(v12 as u32);
							break 'b17;
						}
					}
					v146 = bsl_r(v133, splat(0u32 as u32), v145);
					v148 = ceq_r(v126, splat(4294967295u32 as u32));
					v149 = and_r(v50, v148);
					v150 = bsl_r(v149, v146, v65);
					v151 = orr_r(v66, v149);
					v152 = bic_r(v50, v151);
					v153 = any(&v152);
					if v153 {
						'b29: {
							v155 = ceq_r(v40, splat(4u32 as u32));
							v156 = v155;
							v157 = and_r(v152, v156);
							v158 = any(&v157);
							if v158 {
								v161 = lda_u64(v25, v157);
								v168 = lda_u32(add64(v161, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v157);
								v170 = bsl_r(v157, ceq_r(v168, splat(4294967295u32 as u32)), v155);
								v173 = v170;
								break 'b29;
							} else {
								v173 = v155;
								break 'b29;
							}
						}
						v174 = v173;
						v175 = and_r(v152, v174);
						v176 = bsl_r(v175, splat(0u32 as u32), v150);
						v177 = orr_r(v151, v175);
						v178 = bic_r(v152, v177);
						v179 = any(&v178);
						if v179 {
							'b44: {
								v181 = fla((cx.fp as u64).wrapping_add(10752), 368);
								v182 = fla((cx.fp as u64).wrapping_add(22528), 368);
								v183 = (l64(a0)[first(&v178) & 7] as u64);
								v185 = eq64(a0, splat64(v183 as u64));
								v186 = bic_r(v178, v185);
								v187 = any(&v186);
								if v187 {
									i883030b143c01201(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, a0, a1, v33, v126);
									v191 = fla((cx.fp as u64).wrapping_add(70656), 368);
									cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								} else {
									i86d505ba71e9f243(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, v183, a1, v33, v126);
									v195 = fla((cx.fp as u64).wrapping_add(70656), 368);
									cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v178, 368);
							i71ef35866f9acb46(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, a0, v181, v33, v129);
							v200 = i0feac108494e90a0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, v181);
							v202 = bsl_r(v178, add_r(v200, v146), v176);
							v203 = orr_r(v177, v178);
							(v137, v138) = (v203, v202);
							break 'b16;
						} else {
							(v137, v138) = (v177, v176);
							break 'b16;
						}
					} else {
						(v137, v138) = (v151, v150);
						break 'b16;
					}
				} else {
					(v137, v138) = (v66, v65);
					break 'b16;
				}
			}
			v139 = bic_r(v44, v137);
			v140 = any(&v139);
			if v140 {
				'b28: {
					v205 = lda_u64(v25, v139);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v139);
					v213 = lda_u64(v25, v139);
					v219 = lda_u32(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v139);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v139, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((cx.fp as u64).wrapping_add(41728), 80);
							v227 = (l64(a0)[first(&v222) & 7] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v222, a0, v212);
								v255 = fla((cx.fp as u64).wrapping_add(53760), 80);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							} else {
								i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v222, v227, v212);
								v259 = fla((cx.fp as u64).wrapping_add(53760), 80);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							}
						}
						v263 = ld_u32(((cx.fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v264 = bsl_r(v222, v263, splat(0u32 as u32));
						v234 = v264;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v139);
					v237 = lda_u32(add64(v235, v36), v139);
					v241 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v139, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = id98aae459045a8f9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0);
					v245 = add64(a0, splat64(208u64 as u64));
					v246 = ib8c9fdb0c1262980(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, v245, v243, v244);
					v248 = ib8c9fdb0c1262980(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, v245, sub_r(R([vdupq_n_u32(0); 2]), v243), v244);
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v139, v250);
					v252 = any(&v251);
					if v252 {
						v268 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
						v269 = and_r(v251, v268);
						v270 = bsl_r(v269, splat(0u32 as u32), v138);
						v271 = orr_r(v137, v269);
						v272 = bic_r(v251, v271);
						v273 = any(&v272);
						if v273 {
							'b45: {
								v281 = fla((cx.fp as u64).wrapping_add(11776), 368);
								v282 = fla((cx.fp as u64).wrapping_add(23552), 368);
								v283 = (l64(a0)[first(&v272) & 7] as u64);
								v285 = eq64(a0, splat64(v283 as u64));
								v286 = bic_r(v272, v285);
								v287 = any(&v286);
								if v287 {
									i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, a0, v212);
									v291 = fla((cx.fp as u64).wrapping_add(53760), 368);
									cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								} else {
									i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, v283, v212);
									v295 = fla((cx.fp as u64).wrapping_add(53760), 368);
									cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v272, 368);
							v299 = i0feac108494e90a0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, v281);
							v300 = bsl_r(v272, v299, v270);
							v301 = orr_r(v271, v272);
							(v276, v277) = (v301, v300);
							break 'b37;
						} else {
							(v276, v277) = (v271, v270);
							break 'b37;
						}
					} else {
						(v276, v277) = (v137, v138);
						break 'b37;
					}
				}
				v278 = bic_r(v139, v276);
				v279 = any(&v278);
				if v279 {
					'b50: {
						v303 = v246;
						v304 = and_r(v278, v303);
						v305 = bic_r(v278, v303);
						v306 = any(&v304);
						if v306 {
							'b53: {
								v309 = bic_r(v304, v250);
								v310 = any(&v309);
								if v310 {
									'b56: {
										v324 = fla((cx.fp as u64).wrapping_add(41728), 80);
										v325 = (l64(a0)[first(&v309) & 7] as u64);
										v327 = eq64(a0, splat64(v325 as u64));
										v328 = bic_r(v309, v327);
										v329 = any(&v328);
										if v329 {
											i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v309, a0, v219);
											v336 = fla((cx.fp as u64).wrapping_add(53760), 80);
											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										} else {
											i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v309, v325, v219);
											v340 = fla((cx.fp as u64).wrapping_add(53760), 80);
											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										}
									}
									v344 = ld_u32(((cx.fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v345 = bsl_r(v309, v344, splat(0u32 as u32));
									v332 = v345;
									break 'b53;
								} else {
									v332 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v333 = sub_r(v332, v234);
							v313 = v333;
							break 'b50;
						} else {
							v313 = splat(v12 as u32);
							break 'b50;
						}
					}
					v314 = bsl_r(v305, splat(0u32 as u32), v313);
					v317 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
					v318 = and_r(v278, v317);
					v319 = bsl_r(v318, v314, v277);
					v320 = orr_r(v276, v318);
					v321 = bic_r(v278, v320);
					v322 = any(&v321);
					if v322 {
						(v349, v350) = (v321, v219);
						'l57: loop {
							'b62: {
								v351 = any(&v349);
								if v351 {
									v362 = cne_r(v350, splat(4294967295u32 as u32));
									v365 = and_r(v362, cne_r(v350, v212));
									v366 = and_r(v349, v365);
									v367 = any(&v366);
									if v367 {
										'b67: {
											v370 = fla((cx.fp as u64).wrapping_add(12288), 80);
											v371 = (l64(a0)[first(&v366) & 7] as u64);
											v373 = eq64(a0, splat64(v371 as u64));
											v374 = bic_r(v366, v373);
											v375 = any(&v374);
											if v375 {
												i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v366, a0, v350);
												v379 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											} else {
												i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v366, v371, v350);
												v383 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											}
										}
										v387 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v388 = bsl_r(v366, v387, v350);
										v389 = bic_r(v366, v320);
										(v349, v350) = (v389, v388);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v354 = cne_r(v350, v212);
							v355 = and_r(v321, v354);
							v357 = bsl_r(v355, add_r(v314, v234), v319);
							v358 = orr_r(v320, v355);
							v359 = bic_r(v321, v358);
							v360 = any(&v359);
							if v360 {
								(v393, v394, v395) = (v359, v219, v314);
								'l68: loop {
									'b73: {
										v396 = any(&v393);
										if v396 {
											v401 = cne_r(v394, v212);
											v402 = and_r(v393, v401);
											v403 = any(&v402);
											if v403 {
												'b76: {
													v406 = fla((cx.fp as u64).wrapping_add(12288), 80);
													v407 = fla((cx.fp as u64).wrapping_add(14848), 80);
													v408 = (l64(a0)[first(&v402) & 7] as u64);
													v410 = eq64(a0, splat64(v408 as u64));
													v411 = bic_r(v402, v410);
													v412 = any(&v411);
													if v412 {
														i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, a0, v394);
														v416 = fla((cx.fp as u64).wrapping_add(44544), 80);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													} else {
														i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, v408, v394);
														v420 = fla((cx.fp as u64).wrapping_add(44544), 80);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v402, 80);
												v425 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v426 = ib5c2441d277f905c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, v406);
												v428 = bsl_r(v402, add_r(v395, v426), v395);
												v429 = bsl_r(v402, v425, v394);
												v430 = bic_r(v402, v358);
												(v393, v394, v395) = (v430, v429, v428);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v398 = bsl_r(v359, v395, v357);
									v54 = v398;
									break 'b5;
								}
							} else {
								v54 = v357;
								break 'b5;
							}
						}
					} else {
						v54 = v319;
						break 'b5;
					}
				} else {
					v54 = v277;
					break 'b5;
				}
			} else {
				v54 = v138;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifadd7b84a7a7633c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `ord_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb20afb012b8c18c(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v11 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(splat(a3 as u32), v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), splat(a3 as u32));
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i5d1943c97fa4ba86(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, splat(a4 as u32));
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb2a771b65351c72(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 2]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = ia7ec0eccd79eff23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb411185869d0b7c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb8577499b6211d0(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: i64;
	let mut v80: i64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v83: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u32;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i64;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: i32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v135: i32;
	let mut v132: i32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v153: i64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v160: i64;
	'b3: {
		v1 = k;
		v24 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (a1 & 255u32);
		v35 = (a1.wrapping_shr(16u32 as u32) & 255u32);
		if ((((a1.wrapping_shr(8u32 as u32) & 255u32)) == 253u32)) {
			v40 = 4u32.wrapping_add(v33);
			v42 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v49 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v42.wrapping_mul(v28).wrapping_add(v40))) as u64))) as u64)) as *const u32).read_unaligned();
			v54 = (((v24.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v49)) as u64))) as u64)) as *const u64).read_unaligned();
			v55 = (v54 as i64);
			v80 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = v26.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v65 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v58.wrapping_mul(v28).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v66 = iaae3882d4476a140(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v30, v65, v33);
				v70 = (((v30.wrapping_add(((v66.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v71 = i31b05b456dad48e1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v70);
				v74 = v30.wrapping_add(((v66.wrapping_add(12u32) as u64)));
				v75 = (((v74 as u64)) as *const u32).read_unaligned();
				if ((((v75.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v83 = i5c54c8c1e928bde0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, a0.wrapping_add(208u64), v71);
					v86 = v83;
					break 'b6;
				} else {
					v86 = 4294967295u32;
					break 'b6;
				}
			}
			if ((v86 != 4294967295u32)) {
				v89 = a0.wrapping_add(208u64);
				v90 = (cx.fp as u64).wrapping_add(17920);
				core::ptr::copy((v89 as u64) as *const u8, (v90 as u64) as *mut u8, 56);
				v92 = (((v90 as u64)) as *const u64).read_unaligned();
				v93 = (cx.fp as u64).wrapping_add(17952);
				v94 = (((v93 as u64)) as *const u32).read_unaligned();
				v99 = (((v92.wrapping_add((((v94.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v100 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1, a0, v99);
				v101 = 4u32.wrapping_add(v33);
				v102 = (((v57 as u64)) as *const u32).read_unaligned();
				v109 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v28).wrapping_add(v101))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v100, v109, v35);
				v80 = v110;
				break 'b3;
			} else {
				'b13: {
					v112 = (((v57 as u64)) as *const u32).read_unaligned();
					v119 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v112.wrapping_mul(v28).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v119 as i32);
					v121 = (((v74 as u64)) as *const u32).read_unaligned();
					if ((((v121.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v126 = (((v74 as u64)) as *const u32).read_unaligned();
						if ((((v126.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							v132 = v120.wrapping_neg();
							v135 = v132;
							break 'b13;
						} else {
							v135 = v120;
							break 'b13;
						}
					} else {
						v135 = v120;
						break 'b13;
					}
				}
				'b18: {
					v136 = 4u32.wrapping_add(v33);
					v137 = (((v57 as u64)) as *const u32).read_unaligned();
					v144 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v137.wrapping_mul(v28).wrapping_add(v136))) as u64))) as u64)) as *const u32).read_unaligned();
					v145 = a0.wrapping_add(208u64);
					v146 = i243083acee3fa0e3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v145, v71);
					if ((((v144 & 2147483648u32)) != 0u32)) {
						if ((v146 != 4294967295u32)) {
							v153 = iaef36477eae14c7e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v145, v146, v144, v35);
							v80 = v153;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v156 = (((v74 as u64)) as *const u32).read_unaligned();
				v159 = i2c04efaa71897ee7(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v71, ((v156.wrapping_shr(8u32 as u32) & 255u32)), v135);
				v160 = i3528a2e9c0cab065(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v32, v71, v159, v144, v35);
				v80 = v160;
				break 'b3;
			}
		}
	}
	return v80;
}

/// `state_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifbd837b256f510cc(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((cx.fp as u64).wrapping_add(6400), 368);
				v13 = fla((cx.fp as u64).wrapping_add(37120), 368);
				v14 = fla((cx.fp as u64).wrapping_add(48896), 368);
				if v10 {
					i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
					v21 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				} else {
					i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, v6, splat(a1 as u32));
					v25 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
			v29 = fla((cx.fp as u64).wrapping_add(37424), 368);
			{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(37400), 368);
			{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(37384), 368);
			{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(60928), 368);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
			v38 = fla((cx.fp as u64).wrapping_add(18176), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
			v41 = ie10c09f108d8f973(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v12);
			v18 = v41;
			break 'b5;
		} else {
			v16 = i11367a87b0a15743(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc0be8190458d9af(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v19 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v29, v25);
		v32 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (cx.fp as u64).wrapping_add(25600);
				i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v16);
				v51 = (cx.fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(32512);
				i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i7d23470dfb15b33a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc2bf16b3e331120(cx: Cx) {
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
	i0bee46baa4aeed15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ord_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc3ff148ed860d1c(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, splat(a1 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, splat(a1 as u32), v17);
			(v27, v28, v29) = (v1, v16, v16);
			'l3: loop {
				v30 = any(&v27);
				if v30 {
					v33 = clt_r(v28, v21);
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = cne_r(v28, a2);
							v39 = v38;
							v40 = and_r(v34, v39);
							v41 = any(&v40);
							if v41 {
								v44 = add64(a0, splat64(44u64 as u64));
								v45 = lda_u32(v44, v40);
								v46 = add_r(v45, v28);
								v47 = lda_u32(v44, v40);
								v49 = i5d1943c97fa4ba86(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, a0, v46, add_r(v47, a2));
								v50 = bsl_r(v40, v49, v38);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v38;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = bic_r(v34, v54);
						v58 = bsl_r(v34, add_r(v29, bsl_r(v55, splat(0u32 as u32), splat(1u32 as u32))), v29);
						if v35 {
							v60 = add_r(v28, splat(1u32 as u32));
							(v27, v28, v29) = (v34, v60, v58);
							continue 'l3;
						} else {
							v25 = v58;
							break 'b4;
						}
					} else {
						v25 = v29;
						break 'b4;
					}
				} else {
					v25 = v29;
					break 'b4;
				}
			}
		} else {
			v23 = iac386b73fe178fb1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

