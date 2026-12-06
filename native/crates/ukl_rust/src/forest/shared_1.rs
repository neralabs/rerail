//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `initBatchTreesKernel`'s chunk of every lane.
pub(super) unsafe fn i041007b3afc0c4af(cx: Cx) {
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
	let mut v15: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v97: R<2>;
	let mut v188: u32;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v110: u32;
	let mut v200: u32;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v219: R<4>;
	let mut v217: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v244: u64;
	let mut v141: R<4>;
	let mut v139: u64;
	let mut v248: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: u64;
	let mut v259: u64;
	let mut v171: u64;
	let mut v182: u64;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v28 = (((v2 as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v38 = (((v2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v72 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v72 >= v28)) {
		return;
	} else {
		v76 = fla((fp as u64).wrapping_add(14848), 12);
		zrob((fp as u64).wrapping_add(14848), &v1, 12);
		zro(at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v80 = fla((fp as u64).wrapping_add(14852), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v82 = fla((fp as u64).wrapping_add(14856), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v84 = (v72 as u64);
		v85 = v84.wrapping_mul(28u64);
		v88 = (((v3.wrapping_add(v85).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v90 = clt_r(v71, splat(v88 as u32));
		v91 = any(&v90);
		v92 = bic_r(v1, v90);
		v93 = any(&v92);
		if v93 {
			'b18: {
				if v91 {
					v97 = add_r(splat(v72.wrapping_mul(v34).wrapping_mul(v32) as u32), v71);
					cpy(at(0u64.wrapping_add((v5 as u64)), v97, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v90, 12);
					break 'b18;
				} else {
					break 'b18;
				}
			}
			'b24: {
				v106 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v107 = any(&v106);
				if v107 {
					v110 = v72.wrapping_mul(v34).wrapping_mul(v36);
					stj_u32(v106, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b30: {
				v119 = clt_r(v71, splat(v38 as u32));
				v120 = any(&v119);
				if v120 {
					v122 = v72.wrapping_mul(v38);
					stj_u32(v119, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(((((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v131 = ceq_r(v71, splat(0u32 as u32));
			v132 = any(&v131);
			if v132 {
				'b40: {
					if ((v40 != 0u32)) {
						v141 = v76;
						break 'b40;
					} else {
						v139 = v4.wrapping_add(v84.wrapping_mul(12u64));
						v141 = splat64(v139 as u64);
						break 'b40;
					}
				}
				v145 = v6.wrapping_add((((v72.wrapping_mul(v34) as u64)).wrapping_mul(12u64)));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v145 as u64) as *mut u8, 12); }
				v148 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v148 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v153 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v155 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v157 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v159 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v161 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v163 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v165 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v167 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v167 as u64) as *mut u8, 28); }
				if ((v72 == 0u32)) {
					v171 = v12.wrapping_add(0u64);
					(((v171 as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
					if ((v30 == 0u32)) {
						v182 = v13.wrapping_add(0u64);
						(((v182 as u64)) as *mut u32).write_unaligned(0u32);
						(((v182.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				return;
			}
		} else {
			'b19: {
				v266 = v72.wrapping_mul(v34);
				v268 = add_r(splat(v266.wrapping_mul(v32) as u32), v71);
				cpy(at(0u64.wrapping_add((v5 as u64)), v268, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 12);
				v275 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v276 = any(&v275);
				if v276 {
					v188 = v266.wrapping_mul(v36);
					stj_u32(v275, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b25: {
				v197 = clt_r(v71, splat(v38 as u32));
				v198 = any(&v197);
				if v198 {
					v200 = v72.wrapping_mul(v38);
					stj_u32(v197, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(((((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			v209 = ceq_r(v71, splat(0u32 as u32));
			v210 = any(&v209);
			if v210 {
				'b35: {
					if ((v40 != 0u32)) {
						v219 = v76;
						break 'b35;
					} else {
						v217 = v4.wrapping_add(v84.wrapping_mul(12u64));
						v219 = splat64(v217 as u64);
						break 'b35;
					}
				}
				v222 = v6.wrapping_add((((v266 as u64)).wrapping_mul(12u64)));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v222 as u64) as *mut u8, 12); }
				v225 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v225 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v232 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v234 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v236 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v238 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v240 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v242 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v244 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v244 as u64) as *mut u8, 28); }
				if ((v72 == 0u32)) {
					v248 = v12.wrapping_add(0u64);
					(((v248 as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
					if ((v30 == 0u32)) {
						v259 = v13.wrapping_add(0u64);
						(((v259 as u64)) as *mut u32).write_unaligned(0u32);
						(((v259.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i063c69bac13dc9e8(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<2>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v646: R<2>;
	let mut v651: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v660: u32;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v680: R<2>;
	let mut v685: R<2>;
	let mut v665: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v696: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<2>).read_unaligned();
	v66 = (st.add(48) as *const u32).read_unaligned();
	v105 = (st.add(64) as *const u32).read_unaligned();
	v107 = (st.add(80) as *const R<2>).read_unaligned();
	v108 = (st.add(112) as *const R<2>).read_unaligned();
	v116 = (st.add(144) as *const R<2>).read_unaligned();
	v117 = (st.add(176) as *const R<2>).read_unaligned();
	v119 = (st.add(208) as *const R<2>).read_unaligned();
	v120 = (st.add(240) as *const bool).read_unaligned();
	v126 = (st.add(256) as *const R<2>).read_unaligned();
	v127 = (st.add(288) as *const R<2>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let i = words2(v646); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let i = words2(v651); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v642 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v643 = and_r(v13, v642);
		v644 = any(&v643);
		if v644 {
			'b11: {
				if v644 {
					if ((0u32 < v66)) {
						(v660, v661, v662) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v665 = mul_r(splat(2u32 as u32), add_r(splat(v660.wrapping_mul(v105) as u32), v107));
							v669 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v643, v665), 4);
							v670 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v661.0[r], v669.0[r])));
							v671 = add_r(v665, splat(1u32 as u32));
							v675 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v643, v671), 4);
							v676 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v662.0[r], v675.0[r])));
							if v644 {
								v696 = v660.wrapping_add(1u32);
								if v644 {
									if ((v696 < v66)) {
										(v660, v661, v662) = (v696, v670, v676);
										continue 'l12;
									} else {
										(v678, v679) = (v670, v676);
										break 'b11;
									}
								} else {
									(v678, v679) = (v670, v676);
									break 'b11;
								}
							} else {
								(v678, v679) = (v670, v676);
								break 'b11;
							}
						}
					} else {
						(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v680 = mul_r(splat(2u32 as u32), v116);
			{ let i = words2(v680); stj_u32(v643, v678, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let i = words2(v685); stj_u32(v643, v679, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i0dc5b1d98fd5ce8d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<2>;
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
	let mut v20: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v82: R<2>;
	let mut v72: u32;
	let mut v77: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v91: u32;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: u16;
	let mut v117: u16;
	let mut v118: u32;
	let mut v120: u32;
	let mut v124: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v149: u64;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: bool;
	let mut v171: u32;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v164: u32;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: u16;
	let mut v204: i32;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v330: R<2>;
	let mut v334: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v344: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v374: u32;
	let mut v358: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<2>;
	let mut v383: u32;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v427: u32;
	let mut v388: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v431: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v404: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v412: R<2>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v423: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v443: u64;
	let mut v447: R<2>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 2]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v38 = 0u32;
		v45 = (((v3 as u64)) as *const u32).read_unaligned();
		v47 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v52 = (v19 != 0);
		if v52 {
			v54 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v58 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v54 >= v58)) {
				return;
			} else {
				v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v68 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v63 >= v68)) {
					return;
				} else {
					v72 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v77 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v72 >= v77)) {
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
	'b12: {
		v82 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v52 {
			v87 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v89 = v87.wrapping_mul(v88);
			v93 = v89;
			break 'b12;
		} else {
			v91 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v93 = v91;
			break 'b12;
		}
	}
	v94 = iota(cx.lid0);
	v95 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v95 >= v45)) {
		return;
	} else {
		v99 = (v95 as u64);
		v100 = v99.wrapping_mul(28u64);
		v101 = v5.wrapping_add(v100);
		v103 = (((v101.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v103 != 0u32)) {
			return;
		} else {
			v108 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v108 == 0u32)) {
				return;
			} else {
				v112 = v4.wrapping_add(v100);
				v113 = (((v101 as u64)) as *const u32).read_unaligned();
				v115 = (v113.wrapping_sub(1u32) as u16);
				v117 = (((v112.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v118 = (v117 as u32);
				v120 = v47.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v124 = v6.wrapping_add((((v95.wrapping_mul(v47) as u64)).wrapping_mul(2u64)));
				v128 = v7.wrapping_add((((v95.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
				v130 = v8.wrapping_add(v99.wrapping_mul(4u64));
				v134 = v9.wrapping_add((((v95.wrapping_mul(v120) as u64)).wrapping_mul(16u64)));
				v136 = (v95.wrapping_mul(v49) as u64);
				v137 = v10.wrapping_add(v136);
				v139 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = v11.wrapping_add((((v139 as u64)).wrapping_mul(40u64)));
				v144 = v13.wrapping_add(v136.wrapping_mul(8u64));
				v149 = v18.wrapping_add((((v118.wrapping_mul(v47).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v151 = { let mut _a = [0u32; 4]; vst1q_u32(_a.as_mut_ptr(), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v82.0[r], vdupq_n_s32(-3)))).0[0]); splat(_a[0]) };
				v152 = v93.checked_div(8u32).unwrap_or(0);
				v154 = v47.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v155 = (words2(v151)[first(&v2) & 7] as u32);
				if ((v155 < v154)) {
					v158 = v155;
					'l21: loop {
						'b27: {
							'b26: {
								v160 = (((v115 as u32)) != 0u32);
								if v160 {
									v171 = (((v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v171.wrapping_shr(((v158 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v180, v181) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v180, v181) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v183 = v158.wrapping_mul(32u32).wrapping_add(v180);
									v184 = add_r(splat(v183 as u32), v94);
									v185 = clt_r(v184, splat(v47 as u32));
									v186 = v185;
									v187 = bic_r(v2, v186);
									v190 = add64(splat64(v124 as u64), mul64(cat_w(v184, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
									v191 = ld_i16(base_on(&v186, 0u64.wrapping_add((v124 as u64))), ix_on(v186, v184), 2);
									v194 = and_r(bsl_r(v187, splat(0u32 as u32), v191), splat(0xffff));
									if v160 {
										v196 = v194;
										v200 = v196;
										break 'b32;
									} else {
										'b37: {
											v198 = any(&v186);
											if v198 {
												v210 = mul_r(splat(2u32 as u32), v184);
												v214 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v186, v210), 4);
												v215 = v214;
												v216 = and_r(v215, splat((2147483647i64 as i32) as u32));
												v217 = add_r(v210, splat(1u32 as u32));
												v221 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v186, v217), 4);
												v222 = v221;
												v226 = bsl_r(v186, ceq_r(orr_r(v216, and_r(v222, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v185);
												v229 = v226;
												break 'b37;
											} else {
												v229 = v185;
												break 'b37;
											}
										}
										v230 = v229;
										v231 = bic_r(v2, v230);
										v234 = bsl_r(v231, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v200 = v234;
										break 'b32;
									}
								}
								'b40: {
									v201 = and_r(v200, splat(0xffff));
									v202 = v201;
									v203 = ((-1i64 as i32) as u16);
									v204 = (v203 as i32);
									v207 = and_r(v185, cne_r(v202, splat(v204 as u32)));
									v208 = any(&v207);
									if v208 {
										v238 = add64(splat64(v144 as u64), mul64(cat_w(v201, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
										v239 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v207, v201), 8);
										v241 = ld_u32((0u64.wrapping_add((v144 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v207, v201), 8);
										v242 = ceq_r(v239, splat((-1i64 as i32) as u32));
										v245 = orr_r(v242, ceq_r(v241, splat((-1i64 as i32) as u32)));
										v246 = and_r(v207, v245);
										v247 = bic_r(v207, v245);
										v248 = bsl_r(v246, splat(v203 as u32), v201);
										v249 = any(&v247);
										if v249 {
											'b47: {
												v266 = add64(splat64(v142 as u64), mul64(cat_w(v248, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
												v268 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v247, v248), 40);
												v269 = and_r(v268, splat(65535u32 as u32));
												v270 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
												v272 = mul64(cat_w(v269, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
												v274 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v247, v269), 4);
												v276 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v247, v269), 4);
												v279 = add64(splat64(v14 as u64), mul64(cat_w(v276, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v281 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v247, v269), 4);
												v282 = mul_r(v281, v184);
												v283 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v282.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
												v284 = and_r(v282, splat(31u32 as u32));
												v288 = lda_u32(add64(v279, mul64(cat_w(v283, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v247);
												v289 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v288.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v284.0[r], vdupq_n_u32(31)))))));
												v292 = cgt_r(add_r(v284, v281), splat(32u32 as u32));
												v293 = and_r(v247, v292);
												v298 = lda_u32(add64(v279, mul64(cat_w(add_r(v283, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v293);
												v302 = bsl_r(v293, orr_r(v289, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v298.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v284).0[r], vdupq_n_u32(31))))))), v289);
												v305 = and_r(v302, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v281.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)));
												v307 = ceq_r(v274, splat(1u32 as u32));
												v308 = bic_r(v247, v307);
												v310 = and_r(cge_r(v305, v270), splat(1));
												v311 = any(&v308);
												if v311 {
													'b49: {
														v315 = ceq_r(v274, splat(2u32 as u32));
														v316 = and_r(v308, v315);
														v317 = bic_r(v308, v315);
														v318 = any(&v316);
														if v318 {
															v330 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v316, v248), 40);
															v334 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v330, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v336 = and_r(v305, splat(0xffff));
															v337 = clt_r(v336, splat(512u32 as u32));
															v338 = v337;
															v339 = and_r(v316, v338);
															v344 = lda_u32(add64(v334, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v336.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v339);
															v351 = and_r(ceq_r(and_r(v337, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v344.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v336, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat(1));
															v354 = v351;
															break 'b49;
														} else {
															v354 = splat(v38 as u32);
															break 'b49;
														}
													}
													v358 = bsl_r(v308, bsl_r(v317, and_r(cne_r(v305, v270), splat(1)), v354), v310);
													v321 = v358;
													break 'b47;
												} else {
													v321 = v310;
													break 'b47;
												}
											}
											v323 = cne_r(v321, R([vdupq_n_u32(0); 2]));
											v324 = bic_r(v247, v323);
											v327 = bsl_r(v247, and_r(bsl_r(v324, v239, v241), splat(0xffff)), v248);
											v252 = v327;
											break 'b40;
										} else {
											v252 = v248;
											break 'b40;
										}
									} else {
										v252 = v201;
										break 'b40;
									}
								}
								'b48: {
									v253 = v252;
									v255 = and_r(v185, cne_r(v253, v202));
									v256 = cne_r(v253, splat(v204 as u32));
									v257 = and_r(v255, v256);
									v261 = and_r(v185, cne_r(v253, v194));
									v262 = any(&v261);
									if v262 {
										stj_u16(v261, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v252.0[r])))))), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(((((v183 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
										break 'b48;
									} else {
										break 'b48;
									}
								}
								'b54: {
									v365 = and_r(v185, v256);
									v366 = bits(&v365) as u32;
									v367 = (v181 | v366);
									v368 = v257;
									v369 = bits(&v368) as u32;
									v371 = (((v369 as i32)) as u32);
									v372 = (v371.count_ones() as u32);
									v374 = (((v372 as u16)) as u32);
									if ((v374 != 0u32)) {
										'b55: {
											v378 = ceq_r(v94, splat(0u32 as u32));
											v379 = any(&v378);
											if v379 {
												v382 = { let b = bits(&v378); let x = (v374 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v383 = (words2(v382)[first(&v378) & 7] as u32);
												v384 = bsl_r(v378, splat(v383 as u32), splat(0u32 as u32));
												v387 = v384;
												break 'b55;
											} else {
												v387 = splat(0u32 as u32);
												break 'b55;
											}
										}
										v388 = { let mut _a = [0u32; 4]; vst1q_u32(_a.as_mut_ptr(), v387.0[0]); splat(_a[0]) };
										v394 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v371 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v94, splat(0xffff)).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v395 = any(&v368);
										if v395 {
											v399 = ld_u8((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v368, v252), 1);
											v400 = v399;
											v401 = add_r(v388, v394);
											v404 = add64(splat64(v134 as u64), mul64(cat_w(v401, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
											{ let i = words2(v401); stj_u32(v368, v184, |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words2(v401); stj_u16(v368, v252, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words2(v401); stj_u16(v368, v400, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v410 = add64(v404, splat64(8u64 as u64));
											v411 = add64(v410, splat64(0u64 as u64));
											v412 = mul_r(splat(2u32 as u32), v184);
											v416 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v368, v412), 4);
											{ let i = words2(v401); stj_u32(v368, v416, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v418 = add64(v410, splat64(4u64 as u64));
											v419 = add_r(v412, splat(1u32 as u32));
											v423 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v368, v419), 4);
											{ let i = words2(v401); stj_u32(v368, v423, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											break 'b54;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								}
								v427 = v180.wrapping_add(8u32);
								if ((v427 < 32u32)) {
									(v180, v181) = (v427, v367);
									continue 'l26;
								} else {
									'b62: {
										v431 = (v367 == 0u32);
										if v431 {
											v433 = ceq_r(v94, splat(0u32 as u32));
											v436 = v433;
											break 'b62;
										} else {
											v436 = splat(if v431 { u32::MAX } else { 0 });
											break 'b62;
										}
									}
									v437 = v436;
									v438 = any(&v437);
									if v438 {
										v443 = v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v437); let xs = words2(splat(((!1u32.wrapping_shl(((v158 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v443 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v164 = v158.wrapping_add(v152);
						if ((v164 < v154)) {
							v158 = v164;
							continue 'l21;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i0ebf6542362695a4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v53 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v47, v44), 4);
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = ld_u32((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v47, v58), 4);
		stj_u32(v47, v62, |j| ((0u64.wrapping_add((v5 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `extract16BitRange32`, called.
#[inline]
pub(super) unsafe extern "C" fn i10cd3d73d290fcb0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v11: u16;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v11 = 0u16;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = mul_r(a1, a2);
				v20 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-5))));
				v22 = and_r(and_r(v19, splat(31)), splat(0xffff));
				v23 = a1;
				v28 = { let w0 = words2(v23); let w1 = words2(and_r(sub_r(splat((32i64 as i32) as u32), v22), splat(0xffff))); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
				v29 = and_r(v28, splat(0xffff));
				v32 = and_r(sub_r(v23, v29), splat(0xffff));
				v35 = ceq_r(v32, splat((0i64 as i32) as u32));
				v36 = and_r(v1, v35);
				v37 = bic_r(v1, v35);
				v38 = any(&v36);
				if v38 {
					v47 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v36);
					v48 = v29;
					v50 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v47.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31)))))));
					v52 = cge_r(v48, splat(32u32 as u32));
					v53 = bic_r(v36, v52);
					v58 = and_r(and_r(v50, bsl_r(v53, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v48.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
					v61 = v58;
					break 'b6;
				} else {
					v61 = splat(v11 as u32);
					break 'b6;
				}
			}
			v62 = any(&v37);
			if v62 {
				v67 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v37);
				v68 = v29;
				v70 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31)))))));
				v72 = cge_r(v68, splat(32u32 as u32));
				v73 = bic_r(v37, v72);
				v79 = and_r(and_r(v70, bsl_r(v73, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
				v84 = lda_u32(add64(a0, mul64(cat_w(add_r(v20, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v37);
				v85 = v32;
				v86 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
				v88 = cge_r(v85, splat(32u32 as u32));
				v89 = bic_r(v37, v88);
				v97 = bsl_r(v37, and_r(orr_r(v79, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v86, bsl_r(v89, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v85.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v61);
				v42 = v97;
				break 'b5;
			} else {
				v42 = v61;
				break 'b5;
			}
		} else {
			v40 = i2fc1f70074413afc(cx, fp.wrapping_add(0), v1[0], v1[1], v12, a1[0], a1[1], a2[0], a2[1]);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `predictForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn i15559ee28d039d49(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i6aec0e22668e24dc(cx, st),
		1 => i2c80658d56b17136(cx, st),
		_ => 4294967295,
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i15e8c3ad46d97d54(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v79: u64;
	let mut v58: R<2>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v160: u64;
	let mut v161: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v79 = (st.add(64) as *const u64).read_unaligned();
	v155 = ceq_r(v58, splat(0u32 as u32));
	v156 = any(&v155);
	if v156 {
		v160 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v161 = v79.wrapping_add(0u64);
		core::ptr::copy((v161 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `rowBucketOf`, called.
#[inline]
pub(super) unsafe extern "C" fn i18fff52e53cd0d72(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<2>;
	let mut v25: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: i64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v113: R<2>;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v123: bool;
	let mut v119: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: u32;
	'b3: {
		v10 = k;
		v25 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v25 == 2u32)) {
			v29 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = add_r(splat(v29 as u32), a5);
			v34 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v10, v30), 4);
			v36 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v38 = clt_r(v34, splat(v36 as u32));
			v39 = bic_r(v10, v38);
			v41 = (((base_on(&v39, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
			v42 = bsl_r(v39, splat(v41 as u32), v34);
			v46 = v42;
			break 'b3;
		} else {
			if ((v25 == 1u32)) {
				v49 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v50 = add_r(splat(v49 as u32), a5);
				v54 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v10, v50), 4);
				v56 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v57 = a0.wrapping_add(12u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v60 = clt_r(v54, splat(v58 as u32));
				v61 = bic_r(v10, v60);
				v62 = (((base_on(&v61, (v57 as u64)) as u64)) as *const u32).read_unaligned();
				v64 = add_r(splat(v56 as u32), bsl_r(v61, splat(v62 as u32), v54));
				v68 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v10, v64), 4);
				v46 = v68;
				break 'b3;
			} else {
				v71 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v72 = add_r(splat(v71 as u32), a5);
				v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 8);
				v79 = lt64(splat64(9218868437227405312u64 as u64), and_r(v76, splat64(9223372036854775807u64 as u64)));
				v80 = and_r(v10, v79);
				v81 = (9223372036854775808u64 as i64);
				v82 = bic_r(v10, v80);
				v84 = eq64(v76, splat64(9223372036854775808u64 as u64));
				v85 = and_r(v82, v84);
				v87 = bsl_w(v85, splat64(0u64 as u64), v76);
				v89 = lt64s(v87, splat64((0i64 as i64) as u64));
				v90 = bic_r(v82, v89);
				v93 = bsl_w(v82, bsl_w(v90, v87, eor_r(v87, splat64((9223372036854775807i64 as i64) as u64))), splat64(v81 as u64));
				v95 = eq64(v93, splat64(v81 as u64));
				v96 = and_r(v10, v95);
				v97 = bic_r(v10, v95);
				v99 = (((base_on(&v96, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
				v100 = any(&v97);
				if v100 {
					v103 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v106 = a3.wrapping_add((((v103 as u64)).wrapping_mul(8u64)));
					v108 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v110 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					(v113, v114, v115, v116) = (v97, 0u32, splat(0u32 as u32), splat(v108 as u32));
					'l8: loop {
						'b13: {
							v117 = any(&v113);
							if v117 {
								'b14: {
									v123 = (v114 < 32u32);
									if v123 {
										v127 = bsl_r(v113, clt_r(v115, v116), splat(if v123 { u32::MAX } else { 0 }));
										v130 = v127;
										break 'b14;
									} else {
										v130 = splat(if v123 { u32::MAX } else { 0 });
										break 'b14;
									}
								}
								v131 = v130;
								v132 = and_r(v113, v131);
								v133 = any(&v132);
								if v133 {
									v136 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v115, v116).0[r], vdupq_n_s32(-1))));
									v140 = ld_u64((0u64.wrapping_add((v106 as u64))) as *const u8, ix_on(v132, v136), 8);
									v142 = lt64s(v140, v93);
									v143 = and_r(v132, v142);
									v144 = bic_r(v132, v142);
									v146 = bsl_r(v143, add_r(v136, splat(1u32 as u32)), v115);
									v147 = bsl_r(v144, v136, v116);
									if v133 {
										v150 = v114.wrapping_add(1u32);
										(v113, v114, v115, v116) = (v132, v150, v146, v147);
										continue 'l8;
									} else {
										v119 = v146;
										break 'b13;
									}
								} else {
									v119 = v115;
									break 'b13;
								}
							} else {
								v119 = v115;
								break 'b13;
							}
						}
						v121 = bsl_r(v97, add_r(splat(v110 as u32), v119), splat(v99 as u32));
						v46 = v121;
						break 'b3;
					}
				} else {
					v46 = splat(v99 as u32);
					break 'b3;
				}
			}
		}
	}
	return v46;
}

/// `predictForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn i19d37bc104121bab(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v14: R<2>;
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
	let mut v26: u32;
	let mut v32: R<2>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v88: u32;
	let mut v93: u32;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v128: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v166: u64;
	let mut v168: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v460: R<2>;
	let mut v464: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v480: bool;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v710: u32;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: u32;
	let mut v496: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v194: u64;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v497: bool;
	let mut v713: u32;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v512: bool;
	let mut v499: R<2>;
	let mut v717: u16;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: u32;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v753: R<2>;
	let mut v758: R<2>;
	let mut v208: u64;
	let mut v210: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: f32;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v745: u32;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v687: R<4>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v222: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v525: R<2>;
	let mut v527: R<4>;
	let mut v529: R<4>;
	let mut v530: u64;
	let mut v532: R<4>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v543: R<2>;
	let mut v547: R<2>;
	let mut v552: R<2>;
	let mut v557: R<2>;
	let mut v562: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v707: R<2>;
	let mut v236: u64;
	let mut v238: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v587: R<2>;
	let mut v591: R<2>;
	let mut v596: R<2>;
	let mut v601: R<2>;
	let mut v606: R<2>;
	let mut v611: R<2>;
	let mut v616: R<2>;
	let mut v621: R<2>;
	let mut v626: R<2>;
	let mut v630: R<2>;
	let mut v635: R<4>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v645: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v655: R<2>;
	let mut v661: R<2>;
	let mut v664: R<2>;
	let mut v250: u64;
	let mut v252: u32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v676: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v307: u64;
	let mut v309: u32;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v321: u64;
	let mut v323: u32;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v363: u64;
	let mut v365: u32;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v377: u64;
	let mut v379: u32;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v391: u64;
	let mut v393: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 2]);
		v15 = (*cx.argv.add(0) as u64);
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v32 = R([vdupq_n_u32(0); 2]);
		v57 = (((v15 as u64)) as *const u32).read_unaligned();
		v59 = (((v15.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v15.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
	'b12: {
		v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v99 = iota(cx.lid0);
		v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v101 = and_r(v99, splat(0xffff));
		v104 = ((((v100 as u16)) as u32)).checked_div(v65).unwrap_or(0);
		v105 = v101;
		v106 = { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v107 = { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v109 = add_r(splat(v98.wrapping_mul(v104) as u32), v106);
		v110 = (v65 == 1u32);
		if v110 {
			v112 = cge_r(v109, splat(v57 as u32));
			v115 = v112;
			break 'b12;
		} else {
			v115 = splat(if v110 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v116 = v115;
	v117 = bic_r(v14, v116);
	v118 = any(&v117);
	if v118 {
		'b19: {
			v120 = v57.checked_div(v59).unwrap_or(0);
			v121 = bsl_r(v117, { let w0 = words2(v109); let w1 = words2(splat(v120 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v123 = sub_r(v109, mul_r(v121, splat(v120 as u32)));
			v125 = add_r(mul_r(v123, splat(v59 as u32)), v121);
			v126 = clt_r(v109, splat(v57 as u32));
			v127 = (v61 <= 8u32);
			v128 = (v61 <= 16u32);
			if v128 {
				'b22: {
					v133 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
					v134 = and_r(v117, v133);
					v135 = any(&v134);
					if v135 {
						'b25: {
							if ((0u32 < v61)) {
								v166 = v16.wrapping_add((((0u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v168 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v170 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v166, ((v168 as u16)), v123[0], v123[1]);
								v171 = v170;
								v174 = v171;
								break 'b25;
							} else {
								v174 = splat(0u32 as u32);
								break 'b25;
							}
						}
						'b38: {
							if ((1u32 < v61)) {
								v180 = v16.wrapping_add((((1u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v182 = (((v17.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v184 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v180, ((v182 as u16)), v123[0], v123[1]);
								v185 = v184;
								v188 = v185;
								break 'b38;
							} else {
								v188 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							if ((2u32 < v61)) {
								v194 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v196 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v198 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v194, ((v196 as u16)), v123[0], v123[1]);
								v199 = v198;
								v202 = v199;
								break 'b49;
							} else {
								v202 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							if ((3u32 < v61)) {
								v208 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v210 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v212 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v208, ((v210 as u16)), v123[0], v123[1]);
								v213 = v212;
								v216 = v213;
								break 'b62;
							} else {
								v216 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							if ((4u32 < v61)) {
								v222 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v224 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v226 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v222, ((v224 as u16)), v123[0], v123[1]);
								v227 = v226;
								v230 = v227;
								break 'b75;
							} else {
								v230 = splat(0u32 as u32);
								break 'b75;
							}
						}
						'b85: {
							if ((5u32 < v61)) {
								v236 = v16.wrapping_add((((5u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v238 = (((v17.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v240 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v236, ((v238 as u16)), v123[0], v123[1]);
								v241 = v240;
								v244 = v241;
								break 'b85;
							} else {
								v244 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b91: {
							if ((6u32 < v61)) {
								v250 = v16.wrapping_add((((6u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v252 = (((v17.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v254 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v250, ((v252 as u16)), v123[0], v123[1]);
								v255 = v254;
								v258 = v255;
								break 'b91;
							} else {
								v258 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b96: {
							if ((7u32 < v61)) {
								v264 = v16.wrapping_add((((7u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v266 = (((v17.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v268 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v264, ((v266 as u16)), v123[0], v123[1]);
								v269 = v268;
								v272 = v269;
								break 'b96;
							} else {
								v272 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v275 = bsl_r(v134, orr_r(v174, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v188.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v278 = bsl_r(v134, orr_r(v202, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v216.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v281 = bsl_r(v134, orr_r(v230, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v244.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v284 = bsl_r(v134, orr_r(v258, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v272.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v127)) {
							'b101: {
								if ((8u32 < v61)) {
									v293 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v295 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v297 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v293, ((v295 as u16)), v123[0], v123[1]);
									v298 = v297;
									v301 = v298;
									break 'b101;
								} else {
									v301 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								if ((9u32 < v61)) {
									v307 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v309 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v311 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v307, ((v309 as u16)), v123[0], v123[1]);
									v312 = v311;
									v315 = v312;
									break 'b104;
								} else {
									v315 = splat(0u32 as u32);
									break 'b104;
								}
							}
							'b107: {
								if ((10u32 < v61)) {
									v321 = v16.wrapping_add((((10u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v323 = (((v17.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v325 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v321, ((v323 as u16)), v123[0], v123[1]);
									v326 = v325;
									v329 = v326;
									break 'b107;
								} else {
									v329 = splat(0u32 as u32);
									break 'b107;
								}
							}
							'b110: {
								if ((11u32 < v61)) {
									v335 = v16.wrapping_add((((11u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v337 = (((v17.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v339 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v335, ((v337 as u16)), v123[0], v123[1]);
									v340 = v339;
									v343 = v340;
									break 'b110;
								} else {
									v343 = splat(0u32 as u32);
									break 'b110;
								}
							}
							'b113: {
								if ((12u32 < v61)) {
									v349 = v16.wrapping_add((((12u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v351 = (((v17.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v353 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v349, ((v351 as u16)), v123[0], v123[1]);
									v354 = v353;
									v357 = v354;
									break 'b113;
								} else {
									v357 = splat(0u32 as u32);
									break 'b113;
								}
							}
							'b116: {
								if ((13u32 < v61)) {
									v363 = v16.wrapping_add((((13u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v365 = (((v17.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v367 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v363, ((v365 as u16)), v123[0], v123[1]);
									v368 = v367;
									v371 = v368;
									break 'b116;
								} else {
									v371 = splat(0u32 as u32);
									break 'b116;
								}
							}
							'b119: {
								if ((14u32 < v61)) {
									v377 = v16.wrapping_add((((14u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v379 = (((v17.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v381 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v377, ((v379 as u16)), v123[0], v123[1]);
									v382 = v381;
									v385 = v382;
									break 'b119;
								} else {
									v385 = splat(0u32 as u32);
									break 'b119;
								}
							}
							'b122: {
								if ((15u32 < v61)) {
									v391 = v16.wrapping_add((((15u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v393 = (((v17.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v395 = i3b456bda7f659169(cx, fp.wrapping_add(27648), v134[0], v134[1], v391, ((v393 as u16)), v123[0], v123[1]);
									v396 = v395;
									v399 = v396;
									break 'b122;
								} else {
									v399 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v402 = bsl_r(v134, orr_r(v301, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v315.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v405 = bsl_r(v134, orr_r(v329, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v343.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v408 = bsl_r(v134, orr_r(v357, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v371.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v411 = bsl_r(v134, orr_r(v385, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v399.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							(v153, v154, v155, v156, v157, v158, v159, v160) = (v275, v278, v281, v284, v402, v405, v408, v411);
							break 'b22;
						} else {
							(v153, v154, v155, v156, v157, v158, v159, v160) = (v275, v278, v281, v284, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b22;
						}
					} else {
						(v153, v154, v155, v156, v157, v158, v159, v160) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b22;
					}
				}
				if ((v65 > 1u32)) {
					v413 = v153;
					v414 = and_r(v106, splat(0xffff));
					v415 = v413;
					v416 = v414;
					v417 = { let v = words2(v415); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v419 = v417;
					v422 = { let v = words2(v154); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v424 = v422;
					v427 = { let v = words2(v155); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v429 = v427;
					v432 = { let v = words2(v156); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v434 = v432;
					if ((!v127)) {
						v440 = { let v = words2(v157); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v442 = v440;
						v445 = { let v = words2(v158); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v447 = v445;
						v450 = { let v = words2(v159); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v452 = v450;
						v455 = { let v = words2(v160); let l = words2(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v457 = v455;
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v419, v424, v429, v434, v442, v447, v452, v457);
						break 'b19;
					} else {
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v419, v424, v429, v434, v157, v158, v159, v160);
						break 'b19;
					}
				} else {
					(v138, v139, v140, v141, v142, v143, v144, v145) = (v153, v154, v155, v156, v157, v158, v159, v160);
					break 'b19;
				}
			} else {
				(v138, v139, v140, v141, v142, v143, v144, v145) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b29: {
			v146 = v126;
			v147 = and_r(v117, v146);
			v148 = any(&v147);
			if v148 {
				v460 = add_r(v121, splat(1u32 as u32));
				v464 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v147, v460), 4);
				v468 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v147, v121), 4);
				v469 = add_r(v468, v107);
				(v475, v476, v477, v478, v479) = (v147, v469, v32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l28: loop {
					v480 = any(&v475);
					if v480 {
						v483 = clt_r(v476, v464);
						v484 = and_r(v475, v483);
						v485 = any(&v484);
						if v485 {
							v489 = mul64(cat_w(v476, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v491 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v484, v476), 4);
							(v494, v495, v496) = (v484, 0u32, v491);
							'l45: loop {
								'b59: {
									v497 = any(&v494);
									if v497 {
										'b63: {
											v512 = (v495 < v63);
											if v512 {
												v516 = bsl_r(v494, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v496.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v512 { u32::MAX } else { 0 }));
												v519 = v516;
												break 'b63;
											} else {
												v519 = splat(if v512 { u32::MAX } else { 0 });
												break 'b63;
											}
										}
										v520 = v519;
										v521 = and_r(v494, v520);
										v522 = any(&v521);
										if v522 {
											'b82: {
												v525 = mul_r(v496, splat(2u32 as u32));
												v527 = mul64(cat_w(v525, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
												v529 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v521, v525), 8);
												v530 = v18.wrapping_add(8u64);
												v532 = ld_u64((0u64.wrapping_add((v530 as u64))) as *const u8, ix_on(v521, v525), 8);
												v533 = lo::<2, 4>(v529);
												v535 = lo::<2, 4>(shr64(v529, (32u64 as u32) % 64));
												v536 = lo::<2, 4>(v532);
												v538 = lo::<2, 4>(shr64(v532, (32u64 as u32) % 64));
												v539 = and_r(v533, splat(65535u32 as u32));
												v540 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v127 {
													v543 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v539.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v547 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v543, splat(0u32 as u32)), splat(1))), v138);
													v552 = orr_r(v547, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v543, splat(1u32 as u32)), splat(1))), v139));
													v557 = orr_r(v552, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v543, splat(2u32 as u32)), splat(1))), v140));
													v562 = orr_r(v557, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v543, splat(3u32 as u32)), splat(1))), v141));
													v566 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v562.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v539, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v569 = v566;
													break 'b82;
												} else {
													if v128 {
														v587 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v539.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v591 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(0u32 as u32)), splat(1))), v138);
														v596 = orr_r(v591, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(1u32 as u32)), splat(1))), v139));
														v601 = orr_r(v596, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(2u32 as u32)), splat(1))), v140));
														v606 = orr_r(v601, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(3u32 as u32)), splat(1))), v141));
														v611 = orr_r(v606, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(4u32 as u32)), splat(1))), v142));
														v616 = orr_r(v611, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(5u32 as u32)), splat(1))), v143));
														v621 = orr_r(v616, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(6u32 as u32)), splat(1))), v144));
														v626 = orr_r(v621, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v587, splat(7u32 as u32)), splat(1))), v145));
														v630 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v626.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v539, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v569 = v630;
														break 'b82;
													} else {
														v635 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v539, splat(v67 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v639 = { let c0: R<2> = and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)); i10cd3d73d290fcb0(cx, fp.wrapping_add(27648), v521[0], v521[1], v635[0], v635[1], v635[2], v635[3], c0[0], c0[1], v123[0], v123[1]) };
														v640 = v639;
														v569 = v640;
														break 'b82;
													}
												}
											}
											'b90: {
												v570 = ceq_r(v540, splat(1u32 as u32));
												v571 = clt_r(v569, v535);
												v572 = and_r(v570, splat(1));
												v574 = and_r(v572, and_r(v571, splat(1)));
												v575 = ceq_r(v540, splat(0u32 as u32));
												v576 = ceq_r(v569, v535);
												v577 = and_r(v575, splat(1));
												v581 = cne_r(orr_r(v574, and_r(v577, and_r(v576, splat(1)))), R([vdupq_n_u32(0); 2]));
												v583 = ceq_r(v540, splat(2u32 as u32));
												v584 = and_r(v521, v583);
												v585 = any(&v584);
												if v585 {
													v645 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v535, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v647 = and_r(v569, splat(0xffff));
													v648 = clt_r(v647, splat(512u32 as u32));
													v649 = v648;
													v650 = and_r(v584, v649);
													v655 = lda_u32(add64(v645, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v647.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v650);
													v661 = bsl_r(v584, and_r(v648, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v655.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v647, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v581);
													v664 = v661;
													break 'b90;
												} else {
													v664 = v581;
													break 'b90;
												}
											}
											v666 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v664, splat(1)));
											v667 = and_r(v666, v536);
											v672 = bsl_r(v521, orr_r(v667, and_r(mvn_r(v666), v538)), v496);
											v673 = bic_r(v521, v116);
											v674 = any(&v673);
											if v674 {
												v676 = v495.wrapping_add(1u32);
												(v494, v495, v496) = (v673, v676, v672);
												continue 'l45;
											} else {
												v499 = v672;
												break 'b59;
											}
										} else {
											v499 = v496;
											break 'b59;
										}
									} else {
										v499 = v496;
										break 'b59;
									}
								}
								'b72: {
									v500 = bic_r(v484, v116);
									v502 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v499.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v503 = and_r(v500, v502);
									v504 = f32::from_bits(2143289344u32 as u32);
									v505 = bsl_r(v503, splat(v504.to_bits()), v478);
									v506 = bsl_r(v503, splat(v504.to_bits()), v479);
									v507 = orr_r(v477, v503);
									v508 = bic_r(v500, v507);
									v509 = bic_r(v508, v116);
									v510 = any(&v509);
									if v510 {
										v681 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v499, splat((1i64 as i32) as u32)));
										v683 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v509, v476), 4);
										v687 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v509, v681), 8);
										v690 = ((lo::<2, 4>(v687)));
										v691 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v683.0[r], v690.0[r], v506.0[r])));
										v692 = bsl_r(v509, v691, v506);
										v696 = ((lo::<2, 4>(shr64(v687, (32u64 as u32) % 64))));
										v697 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v683.0[r], v696.0[r], v505.0[r])));
										v698 = bsl_r(v509, v697, v505);
										(v701, v702) = (v698, v692);
										break 'b72;
									} else {
										(v701, v702) = (v505, v506);
										break 'b72;
									}
								}
								v703 = bic_r(v484, v507);
								v704 = bic_r(v703, v116);
								v705 = any(&v704);
								if v705 {
									v707 = add_r(v476, splat(v65 as u32));
									(v475, v476, v477, v478, v479) = (v704, v707, v507, v701, v702);
									continue 'l28;
								} else {
									(v472, v473) = (v702, v701);
									break 'b29;
								}
							}
						} else {
							(v472, v473) = (v479, v478);
							break 'b29;
						}
					} else {
						(v472, v473) = (v479, v478);
						break 'b29;
					}
				}
			} else {
				(v472, v473) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b29;
			}
		}
		if v118 {
			'b48: {
				v710 = v65.wrapping_shr(1u32 as u32);
				if v118 {
					if ((v710 > 0u32)) {
						(v713, v714, v715) = (v710, v472, v473);
						'l52: loop {
							v717 = (v713.wrapping_mul(v104) as u16);
							v718 = v714;
							v719 = v718;
							v720 = (v717 as u32);
							v721 = { let v = words2(v719); let l = words2(splat(v720 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v723 = v721;
							v724 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v714.0[r], v723.0[r])));
							v725 = v715;
							v727 = { let v = words2(v725); let l = words2(splat(v720 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v729 = v727;
							v730 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v715.0[r], v729.0[r])));
							if v118 {
								v745 = v713.wrapping_shr(1u32 as u32);
								if v118 {
									if ((v745 > 0u32)) {
										(v713, v714, v715) = (v745, v724, v730);
										continue 'l52;
									} else {
										(v732, v733) = (v724, v730);
										break 'b48;
									}
								} else {
									(v732, v733) = (v724, v730);
									break 'b48;
								}
							} else {
								(v732, v733) = (v724, v730);
								break 'b48;
							}
						}
					} else {
						(v732, v733) = (v472, v473);
						break 'b48;
					}
				} else {
					(v732, v733) = (v472, v473);
					break 'b48;
				}
			}
			v736 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
			v737 = and_r(v117, v736);
			v738 = any(&v737);
			if v738 {
				v753 = mul_r(splat(2u32 as u32), v125);
				{ let i = words2(v753); stj_u32(v737, v732, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v758 = add_r(v753, splat(1u32 as u32));
				{ let i = words2(v758); stj_u32(v737, v733, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			} else {
				return;
			}
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `numericBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i1c2b998af444f3fd(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<2>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v70: R<2>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v81: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 2]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = bic_r(v2, v51);
	v53 = any(&v52);
	if v53 {
		'b15: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 2]));
			v58 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v52, v49), 8);
			v60 = add64(splat64(v6 as u64), mul64(v55, splat64(4u64 as u64)));
			v63 = eq64(v58, splat64(((9223372036854775808u64 as i64)) as u64));
			v64 = bic_r(v52, v63);
			v65 = any(&v64);
			if v65 {
				(v73, v74, v75, v76) = (v64, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v77 = any(&v73);
						if v77 {
							'b21: {
								v83 = (v74 < 32u32);
								if v83 {
									v87 = bsl_r(v73, clt_r(v75, v76), splat(if v83 { u32::MAX } else { 0 }));
									v90 = v87;
									break 'b21;
								} else {
									v90 = splat(if v83 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v91 = v90;
							v92 = and_r(v73, v91);
							v93 = any(&v92);
							if v93 {
								v96 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1))));
								v100 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v92, v96), 8);
								v102 = lt64s(v100, v58);
								v103 = and_r(v92, v102);
								v104 = bic_r(v92, v102);
								v106 = bsl_r(v103, add_r(v96, splat(1u32 as u32)), v75);
								v107 = bsl_r(v104, v96, v76);
								if v93 {
									v110 = v74.wrapping_add(1u32);
									(v73, v74, v75, v76) = (v92, v110, v106, v107);
									continue 'l14;
								} else {
									v79 = v106;
									break 'b20;
								}
							} else {
								v79 = v75;
								break 'b20;
							}
						} else {
							v79 = v75;
							break 'b20;
						}
					}
					v81 = bsl_r(v64, add_r(splat(v18 as u32), v79), splat(0u32 as u32));
					v70 = v81;
					break 'b15;
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b15;
			}
		}
		stj_u32(v52, v70, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

