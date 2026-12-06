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

/// `predictForestKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i11c36fe75d3fce8d(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i4825ad9b347cbcb2(cx, k, st),
		1 => id9ee875285cb3528(cx, k, st),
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

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn i1716df90f6f5ed94(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ia5adba199bcb8130(cx, st),
		1 => ic2ef9537958fbb71(cx, st),
		_ => 4294967295,
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
pub(super) unsafe fn i19c7cfef1ef2abdf(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v27: f32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v34: u32;
	let mut v36: u16;
	let mut v38: u16;
	let mut v40: u32;
	let mut v42: i32;
	let mut v44: f32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v77: R<2>;
	let mut v67: u32;
	let mut v72: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v86: u32;
	let mut v89: i32;
	let mut v91: i32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v102: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v106: u32;
	let mut v111: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v115: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v189: R<4>;
	let mut v187: R<4>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v244: R<2>;
	let mut v250: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v237: R<2>;
	let mut v239: f32;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<4>;
	let mut v265: R<2>;
	'b5: {
		v7 = k;
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v27 = 0.0f32;
		v32 = 0u32;
		v33 = false;
		v34 = (((v8 as u64)) as *const u32).read_unaligned();
		v36 = (((v8.wrapping_add(4u64) as u64)) as *const u16).read_unaligned();
		v38 = (((v8.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
		v40 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v8.wrapping_add(12u64) as u64)) as *const i32).read_unaligned();
		v44 = (((v8.wrapping_add(16u64) as u64)) as *const f32).read_unaligned();
		v46 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v47 = (v13 != 0);
		if v47 {
			v49 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v53 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v49 >= v53)) {
				return;
			} else {
				v58 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v63 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v58 >= v63)) {
					return;
				} else {
					v67 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v72 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v67 >= v72)) {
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
		v77 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v47 {
			v82 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v84 = v82.wrapping_mul(v83);
			v88 = v84;
			break 'b12;
		} else {
			v86 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v88 = v86;
			break 'b12;
		}
	}
	'b15: {
		v89 = (v36 as i32);
		v91 = v89.wrapping_add(((v38 as i32)));
		v93 = (v91.wrapping_add((1i64 as i32)) as u32);
		if ((v93 >= 64u32)) {
			v96 = ((-1i64 as i32) as u64);
			v102 = v96;
			break 'b15;
		} else {
			v100 = 1u64.wrapping_shl(((v93 as u64)) as u32).wrapping_sub(1u64);
			v102 = v100;
			break 'b15;
		}
	}
	'b18: {
		v103 = (v38 as u32);
		if ((v103 >= 32u32)) {
			v106 = ((-1i64 as i32) as u32);
			v111 = v106;
			break 'b18;
		} else {
			v109 = 1u32.wrapping_shl(v103 as u32).wrapping_sub(1u32);
			v111 = v109;
			break 'b18;
		}
	}
	'b21: {
		v112 = (v36 as u32);
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v120 = v115;
			break 'b21;
		} else {
			v118 = 1u32.wrapping_shl(v112 as u32).wrapping_sub(1u32);
			v120 = v118;
			break 'b21;
		}
	}
	v122 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v124, v125, v126, v127, v128, v129, v130, v131) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v132 = any(&v124);
		if v132 {
			v135 = clt_r(v125, splat(v40 as u32));
			v136 = and_r(v124, v135);
			v137 = any(&v136);
			if v137 {
				'b29: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
					v144 = lo::<2, 4>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<2, 4>(sub64(v142, cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
						v158 = sub_r(splat(v93 as u32), v157);
						v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
						v164 = shrv64(v162, and_r(lo::<2, 4>(cat_w(v148, R([vdupq_n_u32(0); 2]))), splat(63)));
						v166 = cgt_r(v158, splat(0u32 as u32));
						v167 = and_r(v152, v166);
						v168 = add_r(v144, splat(1u32 as u32));
						v172 = ld_u64(base_on(&v167, 0u64.wrapping_add((v9 as u64))), ix_on(v167, v168), 8);
						v178 = bsl_w(v152, and_r(bsl_w(v167, orr_r(v164, shlv64(v172, and_r(lo::<2, 4>(cat_w(v157, R([vdupq_n_u32(0); 2]))), splat(63)))), v164), splat64(v102 as u64)), splat64(0u64 as u64));
						v181 = v178;
						break 'b29;
					} else {
						v181 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v103 == 0u32)) {
						v184 = cat_w(v125, R([vdupq_n_u32(0); 2]));
						v189 = v184;
						break 'b32;
					} else {
						v187 = and_r(v181, splat64(((v111 as u64)) as u64));
						v189 = v187;
						break 'b32;
					}
				}
				'b35: {
					v191 = bsl_r(v136, (lo::<2, 4>(v189)), v126);
					v192 = (v38 as u64);
					v193 = shr64(v181, (v192 as u32) % 64);
					v196 = lo::<2, 4>(and_r(v193, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v200 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmulq_f32_bits(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcvtq_f32_u32_bits(v196.0[r]); r += 1; } R(_o) }).0[r], splat(v44.to_bits()).0[r]); r += 1; } R(_o) };
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v136, v196), 4);
								v204 = v237;
								break 'b35;
							} else {
								v239 = f32::from_bits(2139095040u32 as u32);
								v204 = splat(v239.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v205 = bsl_r(v136, v204, v127);
					v208 = bsl_r(v136, ne64(and_r(v181, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v209 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v191; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v221 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v136, v224), 4);
						v250 = v244;
						break 'b42;
					} else {
						v246 = v226;
						v247 = bic_r(v136, v246);
						v248 = bsl_r(v247, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v250 = v248;
						break 'b42;
					}
				}
				v251 = mul_r(splat(2u32 as u32), v125);
				v254 = add64(splat64(v12 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v256 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(eor_r(v225, splat(0x8000_0000u32)).0[r], v250.0[r], v225.0[r]); r += 1; } R(_o) };
				{ let i = words2(v251); stj_u32(v136, v256, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v258); stj_u32(v136, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmulq_f32_bits(v225.0[r], v250.0[r]); r += 1; } R(_o) }), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v137 {
					v265 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v265, v191, v205, v208, v224, v225, v226);
					continue 'l22;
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

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn i19db73f35f082096(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v43: R<2>;
	let mut v66: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v95: u32;
	let mut v100: u32;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v342: bool;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v1357: R<2>;
	let mut v1358: R<2>;
	let mut v1359: R<2>;
	let mut v1360: R<2>;
	let mut v1361: R<2>;
	let mut v1362: R<2>;
	let mut v1354: R<2>;
	let mut v1355: R<2>;
	let mut v358: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<4>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v1363: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v388: bool;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1183: bool;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1368: bool;
	let mut v1598: R<2>;
	let mut v1603: R<2>;
	let mut v401: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1372: R<4>;
	let mut v1374: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v398: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v1194: bool;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v704: bool;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: bool;
	let mut v1377: R<2>;
	let mut v1378: R<2>;
	let mut v1379: R<2>;
	let mut v1380: R<2>;
	let mut v1381: i32;
	let mut v1392: R<2>;
	let mut v1393: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v420: R<2>;
	let mut v422: R<4>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v427: R<4>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v709: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: bool;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v1203: R<4>;
	let mut v1205: R<2>;
	let mut v1208: R<2>;
	let mut v1209: i32;
	let mut v1210: R<2>;
	let mut v1211: R<2>;
	let mut v1383: R<2>;
	let mut v1384: R<2>;
	let mut v1385: R<2>;
	let mut v1386: R<2>;
	let mut v1387: R<2>;
	let mut v1388: bool;
	let mut v1553: R<2>;
	let mut v1554: R<2>;
	let mut v1555: f32;
	let mut v1556: R<2>;
	let mut v1557: R<2>;
	let mut v1558: R<2>;
	let mut v1559: R<2>;
	let mut v1560: R<2>;
	let mut v1561: bool;
	let mut v1564: R<2>;
	let mut v1565: R<2>;
	let mut v1566: R<2>;
	let mut v461: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v471: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v718: R<2>;
	let mut v720: R<4>;
	let mut v722: R<4>;
	let mut v723: u64;
	let mut v725: R<4>;
	let mut v726: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v738: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v747: R<2>;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v1212: bool;
	let mut v1403: R<2>;
	let mut v1405: R<4>;
	let mut v1407: R<4>;
	let mut v1408: u64;
	let mut v1410: R<4>;
	let mut v1411: R<2>;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v1574: R<2>;
	let mut v1576: R<2>;
	let mut v1577: R<2>;
	let mut v1581: R<4>;
	let mut v1584: R<2>;
	let mut v1585: R<2>;
	let mut v1586: R<2>;
	let mut v1590: R<2>;
	let mut v1591: R<2>;
	let mut v1592: R<2>;
	let mut v1567: R<2>;
	let mut v1568: R<2>;
	let mut v1569: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v492: R<4>;
	let mut v494: R<4>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v759: R<4>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v769: R<2>;
	let mut v775: R<2>;
	let mut v778: R<2>;
	let mut v797: bool;
	let mut v1228: u32;
	let mut v1229: bool;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1421: R<2>;
	let mut v1425: R<2>;
	let mut v1430: R<2>;
	let mut v1435: R<2>;
	let mut v1440: R<2>;
	let mut v1444: R<2>;
	let mut v1491: R<2>;
	let mut v1446: R<2>;
	let mut v1450: R<2>;
	let mut v1455: R<2>;
	let mut v1460: R<2>;
	let mut v1465: R<2>;
	let mut v1470: R<2>;
	let mut v1475: R<2>;
	let mut v1480: R<2>;
	let mut v1485: R<2>;
	let mut v1489: R<2>;
	let mut v1595: R<2>;
	let mut v529: R<4>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v539: R<2>;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v1233: R<2>;
	let mut v1236: R<2>;
	let mut v1216: R<2>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: f32;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1226: bool;
	let mut v1493: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1497: R<2>;
	let mut v1498: bool;
	let mut v1543: i32;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v560: R<4>;
	let mut v562: R<4>;
	let mut v564: R<4>;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v790: R<2>;
	let mut v811: R<2>;
	let mut v813: R<4>;
	let mut v815: R<4>;
	let mut v816: u64;
	let mut v818: R<4>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: bool;
	let mut v1321: R<2>;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1328: R<4>;
	let mut v1331: R<2>;
	let mut v1332: R<2>;
	let mut v1333: R<2>;
	let mut v1337: R<2>;
	let mut v1338: R<2>;
	let mut v1339: R<2>;
	let mut v1342: R<2>;
	let mut v1343: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1503: R<2>;
	let mut v1505: R<2>;
	let mut v1506: bool;
	let mut v1509: R<2>;
	let mut v597: R<4>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v607: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v852: R<4>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v862: R<2>;
	let mut v868: R<2>;
	let mut v871: R<2>;
	let mut v890: bool;
	let mut v1242: R<2>;
	let mut v1244: R<4>;
	let mut v1246: R<4>;
	let mut v1247: u64;
	let mut v1249: R<4>;
	let mut v1250: R<2>;
	let mut v1252: R<2>;
	let mut v1253: R<2>;
	let mut v1254: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<2>;
	let mut v1262: R<2>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1266: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1271: R<2>;
	let mut v1276: R<2>;
	let mut v1277: bool;
	let mut v1344: R<2>;
	let mut v1345: R<2>;
	let mut v1346: bool;
	let mut v1522: R<4>;
	let mut v1524: R<2>;
	let mut v1525: R<2>;
	let mut v1526: R<2>;
	let mut v1527: R<2>;
	let mut v1532: R<2>;
	let mut v1538: R<2>;
	let mut v1510: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1517: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v624: R<2>;
	let mut v626: R<2>;
	let mut v628: R<4>;
	let mut v630: R<4>;
	let mut v632: R<4>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v654: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v895: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v1283: R<4>;
	let mut v1285: R<2>;
	let mut v1286: R<2>;
	let mut v1287: R<2>;
	let mut v1288: R<2>;
	let mut v1293: R<2>;
	let mut v1299: R<2>;
	let mut v1302: R<2>;
	let mut v1349: R<2>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v665: R<4>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v675: R<2>;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v883: R<2>;
	let mut v904: R<2>;
	let mut v906: R<4>;
	let mut v908: R<4>;
	let mut v909: u64;
	let mut v911: R<4>;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v924: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v933: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v1303: R<2>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v945: R<4>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v955: R<2>;
	let mut v961: R<2>;
	let mut v964: R<2>;
	let mut v983: bool;
	let mut v1315: i32;
	let mut v697: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v1005: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v976: R<2>;
	let mut v1014: R<2>;
	let mut v1016: R<4>;
	let mut v1018: R<4>;
	let mut v1019: u64;
	let mut v1021: R<4>;
	let mut v1022: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1034: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1043: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v987: R<2>;
	let mut v989: R<2>;
	let mut v991: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v996: f32;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v1055: R<4>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1065: R<2>;
	let mut v1071: R<2>;
	let mut v1074: R<2>;
	let mut v1090: R<2>;
	let mut v1092: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<2>;
	let mut v1099: R<2>;
	let mut v1103: R<4>;
	let mut v1106: R<2>;
	let mut v1110: R<4>;
	let mut v1113: R<2>;
	let mut v1117: R<4>;
	let mut v1120: R<2>;
	let mut v1124: R<4>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: bool;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: bool;
	let mut v1086: R<2>;
	let mut v1177: R<2>;
	'b5: {
		v22 = R([vdupq_n_u32(u32::MAX); 2]);
		v23 = (*cx.argv.add(0) as u64);
		v24 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v43 = R([vdupq_n_u32(0); 2]);
		v66 = false;
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		v70 = (((v23.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v23.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v23.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v77 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v81 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v77 >= v81)) {
				return;
			} else {
				v86 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v91 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v86 >= v91)) {
					return;
				} else {
					v95 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v100 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v95 >= v100)) {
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
	v105 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v106 = iota(cx.lid0);
	v107 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v108 = and_r(v106, splat(0xffff));
	v111 = v105.wrapping_mul(((((v107 as u16)) as u32)));
	v113 = add_r(splat(v111 as u32), v108);
	v115 = (((v24.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v116 = v68.checked_div(v70).unwrap_or(0);
	v117 = { let w0 = words2(v113); let w1 = words2(splat(v116 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
	v119 = sub_r(v113, mul_r(v117, splat(v116 as u32)));
	v120 = cge_r(v113, splat(v68 as u32));
	v123 = orr_r(v120, cge_r(v119, splat(v115 as u32)));
	v124 = bic_r(v22, v123);
	v125 = any(&v124);
	if v125 {
		'b14: {
			v128 = add_r(mul_r(v119, splat(v70 as u32)), v117);
			v129 = (v72 <= 8u32);
			if ((0u32 < v72)) {
				v134 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(0u64), v119[0], v119[1]);
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v72)) {
				v141 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(32u64), v119[0], v119[1]);
				v144 = v141;
				break 'b17;
			} else {
				v144 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v72)) {
				v148 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(64u64), v119[0], v119[1]);
				v151 = v148;
				break 'b20;
			} else {
				v151 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v72)) {
				v155 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(96u64), v119[0], v119[1]);
				v158 = v155;
				break 'b23;
			} else {
				v158 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v72)) {
				v162 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(128u64), v119[0], v119[1]);
				v165 = v162;
				break 'b26;
			} else {
				v165 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v72)) {
				v169 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(160u64), v119[0], v119[1]);
				v172 = v169;
				break 'b29;
			} else {
				v172 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v72)) {
				v176 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(192u64), v119[0], v119[1]);
				v179 = v176;
				break 'b32;
			} else {
				v179 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v72)) {
				v183 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v124[0], v124[1], v24.wrapping_add(224u64), v119[0], v119[1]);
				v186 = v183;
				break 'b35;
			} else {
				v186 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v129 {
				v196 = bsl_r(v124, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v137, v144), v151), v158), v165), v172), v179), v186), splat(256u32 as u32)), splat(if v129 { u32::MAX } else { 0 }));
				v199 = v196;
				break 'b38;
			} else {
				v199 = splat(if v129 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v200 = v199;
			v201 = and_r(v124, v200);
			v202 = bic_r(v124, v200);
			v204 = orr_r(v137, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v206 = orr_r(v204, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v151.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v209 = bsl_r(v201, orr_r(v206, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v158.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v211 = orr_r(v165, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v213 = orr_r(v211, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v179.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v216 = bsl_r(v201, orr_r(v213, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v217 = any(&v202);
			if v217 {
				v221 = bsl_r(v202, orr_r(v137, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v224 = bsl_r(v202, orr_r(v151, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v158.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v227 = bsl_r(v202, orr_r(v165, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v230 = bsl_r(v202, orr_r(v179, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v129)) {
					'b48: {
						if ((8u32 < v72)) {
							v257 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(256u64), v119[0], v119[1]);
							v260 = v257;
							break 'b48;
						} else {
							v260 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v72)) {
							v264 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(288u64), v119[0], v119[1]);
							v267 = v264;
							break 'b57;
						} else {
							v267 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b72: {
						if ((10u32 < v72)) {
							v271 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(320u64), v119[0], v119[1]);
							v274 = v271;
							break 'b72;
						} else {
							v274 = splat(0u32 as u32);
							break 'b72;
						}
					}
					'b87: {
						if ((11u32 < v72)) {
							v278 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(352u64), v119[0], v119[1]);
							v281 = v278;
							break 'b87;
						} else {
							v281 = splat(0u32 as u32);
							break 'b87;
						}
					}
					'b106: {
						if ((12u32 < v72)) {
							v285 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(384u64), v119[0], v119[1]);
							v288 = v285;
							break 'b106;
						} else {
							v288 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b131: {
						if ((13u32 < v72)) {
							v292 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(416u64), v119[0], v119[1]);
							v295 = v292;
							break 'b131;
						} else {
							v295 = splat(0u32 as u32);
							break 'b131;
						}
					}
					'b158: {
						if ((14u32 < v72)) {
							v299 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(448u64), v119[0], v119[1]);
							v302 = v299;
							break 'b158;
						} else {
							v302 = splat(0u32 as u32);
							break 'b158;
						}
					}
					'b182: {
						if ((15u32 < v72)) {
							v306 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v202[0], v202[1], v24.wrapping_add(480u64), v119[0], v119[1]);
							v309 = v306;
							break 'b182;
						} else {
							v309 = splat(0u32 as u32);
							break 'b182;
						}
					}
					v312 = bsl_r(v202, orr_r(v260, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v267.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v315 = bsl_r(v202, orr_r(v274, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v318 = bsl_r(v202, orr_r(v288, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v295.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v321 = bsl_r(v202, orr_r(v302, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v309.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					(v234, v235, v236, v237, v238, v239, v240, v241) = (v221, v224, v227, v230, v312, v315, v318, v321);
					break 'b43;
				} else {
					(v234, v235, v236, v237, v238, v239, v240, v241) = (v221, v224, v227, v230, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v234, v235, v236, v237, v238, v239, v240, v241) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v245 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v124, v117), 4);
			v246 = add_r(v117, splat(1u32 as u32));
			v250 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v124, v246), 4);
			v251 = any(&v201);
			if v251 {
				(v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341) = (v201, v245, v43, splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l49: loop {
					'b60: {
						v342 = any(&v328);
						if v342 {
							v350 = add_r(v329, splat(4u32 as u32));
							v352 = cle_r(v350, v250);
							v353 = and_r(v328, v352);
							v354 = any(&v353);
							if v354 {
								v358 = mul64(cat_w(v329, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v360 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v329), 4);
								v361 = add_r(v329, splat(1u32 as u32));
								v363 = mul64(cat_w(v361, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v365 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v361), 4);
								v366 = add_r(v329, splat(2u32 as u32));
								v368 = mul64(cat_w(v366, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v370 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v366), 4);
								v371 = add_r(v329, splat(3u32 as u32));
								v373 = mul64(cat_w(v371, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v375 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v371), 4);
								(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387) = (v353, splat(0u32 as u32), v360, v365, v370, v375, v331, v332, v333, v334);
								'l65: loop {
									'b83: {
										v388 = any(&v378);
										if v388 {
											'b88: {
												v401 = (words2(clt_r(v379, splat(v74 as u32)))[first(&v378) & 7] != 0);
												if v401 {
													v405 = bsl_r(v378, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v380.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v401 { u32::MAX } else { 0 }));
													v408 = v405;
													break 'b88;
												} else {
													v408 = splat(if v401 { u32::MAX } else { 0 });
													break 'b88;
												}
											}
											v410 = and_r(v408, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v381.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v412 = and_r(v410, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v382.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v415 = and_r(v412, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v383.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v416 = and_r(v378, v415);
											v417 = any(&v416);
											if v417 {
												'b120: {
													v420 = mul_r(v380, splat(2u32 as u32));
													v422 = mul64(cat_w(v420, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v424 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v420), 8);
													v425 = v29.wrapping_add(8u64);
													v427 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v420), 8);
													v428 = lo::<2, 4>(v424);
													v430 = lo::<2, 4>(shr64(v424, (32u64 as u32) % 64));
													v431 = and_r(v428, splat(65535u32 as u32));
													v432 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v428.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v434 = clt_r(v431, splat(4u32 as u32));
													v435 = bic_r(v416, v434);
													v436 = bsl_r(v435, v216, v209);
													v440 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v436.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v431, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v442 = clt_r(v432, splat(2u32 as u32));
													v443 = and_r(v416, v442);
													v444 = bic_r(v416, v442);
													v446 = ceq_r(v432, splat(1u32 as u32));
													v447 = bic_r(v443, v446);
													v449 = and_r(clt_r(v440, v430), splat(1));
													v454 = bsl_r(v443, cne_r(bsl_r(v447, and_r(ceq_r(v440, v430), splat(1)), v449), R([vdupq_n_u32(0); 2])), v384);
													v455 = any(&v444);
													if v455 {
														v461 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v430, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v463 = and_r(v440, splat(0xffff));
														v464 = clt_r(v463, splat(512u32 as u32));
														v465 = v464;
														v466 = and_r(v444, v465);
														v471 = lda_u32(add64(v461, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v463.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v466);
														v477 = bsl_r(v444, and_r(v464, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v471.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v463, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v454);
														v480 = v477;
														break 'b120;
													} else {
														v480 = v454;
														break 'b120;
													}
												}
												'b145: {
													v481 = v480;
													v482 = bic_r(v416, v481);
													v483 = lo::<2, 4>(v427);
													v488 = bsl_r(v416, bsl_r(v482, (lo::<2, 4>(shr64(v427, (32u64 as u32) % 64))), v483), v380);
													v490 = mul_r(v381, splat(2u32 as u32));
													v492 = mul64(cat_w(v490, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v494 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v490), 8);
													v496 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v490), 8);
													v497 = lo::<2, 4>(v494);
													v499 = lo::<2, 4>(shr64(v494, (32u64 as u32) % 64));
													v500 = and_r(v497, splat(65535u32 as u32));
													v501 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v497.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v503 = clt_r(v500, splat(4u32 as u32));
													v504 = bic_r(v416, v503);
													v505 = bsl_r(v504, v216, v209);
													v509 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v505.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v500, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v511 = clt_r(v501, splat(2u32 as u32));
													v512 = and_r(v416, v511);
													v513 = bic_r(v416, v511);
													v515 = ceq_r(v501, splat(1u32 as u32));
													v516 = bic_r(v512, v515);
													v518 = and_r(clt_r(v509, v499), splat(1));
													v523 = bsl_r(v512, cne_r(bsl_r(v516, and_r(ceq_r(v509, v499), splat(1)), v518), R([vdupq_n_u32(0); 2])), v385);
													v524 = any(&v513);
													if v524 {
														v529 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v499, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v531 = and_r(v509, splat(0xffff));
														v532 = clt_r(v531, splat(512u32 as u32));
														v533 = v532;
														v534 = and_r(v513, v533);
														v539 = lda_u32(add64(v529, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v531.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v534);
														v545 = bsl_r(v513, and_r(v532, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v539.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v531, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v523);
														v548 = v545;
														break 'b145;
													} else {
														v548 = v523;
														break 'b145;
													}
												}
												'b174: {
													v549 = v548;
													v550 = bic_r(v416, v549);
													v551 = lo::<2, 4>(v496);
													v556 = bsl_r(v416, bsl_r(v550, (lo::<2, 4>(shr64(v496, (32u64 as u32) % 64))), v551), v381);
													v558 = mul_r(v382, splat(2u32 as u32));
													v560 = mul64(cat_w(v558, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v562 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v558), 8);
													v564 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v558), 8);
													v565 = lo::<2, 4>(v562);
													v567 = lo::<2, 4>(shr64(v562, (32u64 as u32) % 64));
													v568 = and_r(v565, splat(65535u32 as u32));
													v569 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v565.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v571 = clt_r(v568, splat(4u32 as u32));
													v572 = bic_r(v416, v571);
													v573 = bsl_r(v572, v216, v209);
													v577 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v573.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v568, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v579 = clt_r(v569, splat(2u32 as u32));
													v580 = and_r(v416, v579);
													v581 = bic_r(v416, v579);
													v583 = ceq_r(v569, splat(1u32 as u32));
													v584 = bic_r(v580, v583);
													v586 = and_r(clt_r(v577, v567), splat(1));
													v591 = bsl_r(v580, cne_r(bsl_r(v584, and_r(ceq_r(v577, v567), splat(1)), v586), R([vdupq_n_u32(0); 2])), v386);
													v592 = any(&v581);
													if v592 {
														v597 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v567, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v599 = and_r(v577, splat(0xffff));
														v600 = clt_r(v599, splat(512u32 as u32));
														v601 = v600;
														v602 = and_r(v581, v601);
														v607 = lda_u32(add64(v597, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v599.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v602);
														v613 = bsl_r(v581, and_r(v600, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v607.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v599, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v591);
														v616 = v613;
														break 'b174;
													} else {
														v616 = v591;
														break 'b174;
													}
												}
												'b191: {
													v617 = v616;
													v618 = bic_r(v416, v617);
													v619 = lo::<2, 4>(v564);
													v624 = bsl_r(v416, bsl_r(v618, (lo::<2, 4>(shr64(v564, (32u64 as u32) % 64))), v619), v382);
													v626 = mul_r(v383, splat(2u32 as u32));
													v628 = mul64(cat_w(v626, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v630 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v626), 8);
													v632 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v626), 8);
													v633 = lo::<2, 4>(v630);
													v635 = lo::<2, 4>(shr64(v630, (32u64 as u32) % 64));
													v636 = and_r(v633, splat(65535u32 as u32));
													v637 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v633.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v639 = clt_r(v636, splat(4u32 as u32));
													v640 = bic_r(v416, v639);
													v641 = bsl_r(v640, v216, v209);
													v645 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v641.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v636, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v647 = clt_r(v637, splat(2u32 as u32));
													v648 = and_r(v416, v647);
													v649 = bic_r(v416, v647);
													v651 = ceq_r(v637, splat(1u32 as u32));
													v652 = bic_r(v648, v651);
													v654 = and_r(clt_r(v645, v635), splat(1));
													v659 = bsl_r(v648, cne_r(bsl_r(v652, and_r(ceq_r(v645, v635), splat(1)), v654), R([vdupq_n_u32(0); 2])), v387);
													v660 = any(&v649);
													if v660 {
														v665 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v635, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v667 = and_r(v645, splat(0xffff));
														v668 = clt_r(v667, splat(512u32 as u32));
														v669 = v668;
														v670 = and_r(v649, v669);
														v675 = lda_u32(add64(v665, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v667.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v670);
														v681 = bsl_r(v649, and_r(v668, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v675.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v667, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v659);
														v684 = v681;
														break 'b191;
													} else {
														v684 = v659;
														break 'b191;
													}
												}
												v685 = v684;
												v686 = bic_r(v416, v685);
												v687 = lo::<2, 4>(v632);
												v692 = bsl_r(v416, bsl_r(v686, (lo::<2, 4>(shr64(v632, (32u64 as u32) % 64))), v687), v383);
												v693 = bic_r(v416, v123);
												v694 = any(&v693);
												if v694 {
													v697 = bsl_r(v693, add_r(v379, splat(1u32 as u32)), v379);
													(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387) = (v693, v697, v488, v556, v624, v692, v480, v548, v616, v684);
													continue 'l65;
												} else {
													(v390, v391, v392, v393, v394, v395, v396, v397) = (v488, v556, v624, v692, v480, v548, v616, v684);
													break 'b83;
												}
											} else {
												(v390, v391, v392, v393, v394, v395, v396, v397) = (v380, v381, v382, v383, v384, v385, v386, v387);
												break 'b83;
											}
										} else {
											(v390, v391, v392, v393, v394, v395, v396, v397) = (v380, v381, v382, v383, v384, v385, v386, v387);
											break 'b83;
										}
									}
									v398 = bic_r(v353, v123);
									(v700, v701, v702, v703) = (v398, v379, v390, v335);
									'l89: loop {
										'b111: {
											v704 = any(&v700);
											if v704 {
												v709 = clt_r(v701, splat(v74 as u32));
												v712 = and_r(v709, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v702.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v713 = and_r(v700, v712);
												v714 = any(&v713);
												if v714 {
													'b134: {
														v718 = mul_r(v702, splat(2u32 as u32));
														v720 = mul64(cat_w(v718, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v722 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v713, v718), 8);
														v723 = v29.wrapping_add(8u64);
														v725 = ld_u64((0u64.wrapping_add((v723 as u64))) as *const u8, ix_on(v713, v718), 8);
														v726 = lo::<2, 4>(v722);
														v728 = lo::<2, 4>(shr64(v722, (32u64 as u32) % 64));
														v729 = and_r(v726, splat(65535u32 as u32));
														v730 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v726.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v732 = clt_r(v729, splat(4u32 as u32));
														v733 = bic_r(v713, v732);
														v734 = bsl_r(v733, v216, v209);
														v738 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v734.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v729, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v740 = clt_r(v730, splat(2u32 as u32));
														v741 = and_r(v713, v740);
														v742 = bic_r(v713, v740);
														v744 = ceq_r(v730, splat(1u32 as u32));
														v745 = bic_r(v741, v744);
														v747 = and_r(clt_r(v738, v728), splat(1));
														v752 = bsl_r(v741, cne_r(bsl_r(v745, and_r(ceq_r(v738, v728), splat(1)), v747), R([vdupq_n_u32(0); 2])), v703);
														v753 = any(&v742);
														if v753 {
															v759 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v728, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v761 = and_r(v738, splat(0xffff));
															v762 = clt_r(v761, splat(512u32 as u32));
															v763 = v762;
															v764 = and_r(v742, v763);
															v769 = lda_u32(add64(v759, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v761.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v764);
															v775 = bsl_r(v742, and_r(v762, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v769.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v761, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v752);
															v778 = v775;
															break 'b134;
														} else {
															v778 = v752;
															break 'b134;
														}
													}
													v779 = v778;
													v780 = bic_r(v713, v779);
													v781 = lo::<2, 4>(v725);
													v786 = bsl_r(v713, bsl_r(v780, (lo::<2, 4>(shr64(v725, (32u64 as u32) % 64))), v781), v702);
													v787 = bic_r(v713, v123);
													v788 = any(&v787);
													if v788 {
														v790 = add_r(v701, splat(1u32 as u32));
														(v700, v701, v702, v703) = (v787, v790, v786, v778);
														continue 'l89;
													} else {
														(v706, v707) = (v786, v778);
														break 'b111;
													}
												} else {
													(v706, v707) = (v702, v703);
													break 'b111;
												}
											} else {
												(v706, v707) = (v702, v703);
												break 'b111;
											}
										}
										(v793, v794, v795, v796) = (v398, v379, v391, v336);
										'l123: loop {
											'b150: {
												v797 = any(&v793);
												if v797 {
													v802 = clt_r(v794, splat(v74 as u32));
													v805 = and_r(v802, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v795.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v806 = and_r(v793, v805);
													v807 = any(&v806);
													if v807 {
														'b175: {
															v811 = mul_r(v795, splat(2u32 as u32));
															v813 = mul64(cat_w(v811, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
															v815 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v806, v811), 8);
															v816 = v29.wrapping_add(8u64);
															v818 = ld_u64((0u64.wrapping_add((v816 as u64))) as *const u8, ix_on(v806, v811), 8);
															v819 = lo::<2, 4>(v815);
															v821 = lo::<2, 4>(shr64(v815, (32u64 as u32) % 64));
															v822 = and_r(v819, splat(65535u32 as u32));
															v823 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v819.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v825 = clt_r(v822, splat(4u32 as u32));
															v826 = bic_r(v806, v825);
															v827 = bsl_r(v826, v216, v209);
															v831 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v827.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v822, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v833 = clt_r(v823, splat(2u32 as u32));
															v834 = and_r(v806, v833);
															v835 = bic_r(v806, v833);
															v837 = ceq_r(v823, splat(1u32 as u32));
															v838 = bic_r(v834, v837);
															v840 = and_r(clt_r(v831, v821), splat(1));
															v845 = bsl_r(v834, cne_r(bsl_r(v838, and_r(ceq_r(v831, v821), splat(1)), v840), R([vdupq_n_u32(0); 2])), v796);
															v846 = any(&v835);
															if v846 {
																v852 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v821, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v854 = and_r(v831, splat(0xffff));
																v855 = clt_r(v854, splat(512u32 as u32));
																v856 = v855;
																v857 = and_r(v835, v856);
																v862 = lda_u32(add64(v852, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v854.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v857);
																v868 = bsl_r(v835, and_r(v855, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v862.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v854, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v845);
																v871 = v868;
																break 'b175;
															} else {
																v871 = v845;
																break 'b175;
															}
														}
														v872 = v871;
														v873 = bic_r(v806, v872);
														v874 = lo::<2, 4>(v818);
														v879 = bsl_r(v806, bsl_r(v873, (lo::<2, 4>(shr64(v818, (32u64 as u32) % 64))), v874), v795);
														v880 = bic_r(v806, v123);
														v881 = any(&v880);
														if v881 {
															v883 = add_r(v794, splat(1u32 as u32));
															(v793, v794, v795, v796) = (v880, v883, v879, v871);
															continue 'l123;
														} else {
															(v799, v800) = (v879, v871);
															break 'b150;
														}
													} else {
														(v799, v800) = (v795, v796);
														break 'b150;
													}
												} else {
													(v799, v800) = (v795, v796);
													break 'b150;
												}
											}
											(v886, v887, v888, v889) = (v398, v379, v392, v337);
											'l163: loop {
												'b189: {
													v890 = any(&v886);
													if v890 {
														v895 = clt_r(v887, splat(v74 as u32));
														v898 = and_r(v895, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v888.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v899 = and_r(v886, v898);
														v900 = any(&v899);
														if v900 {
															'b199: {
																v904 = mul_r(v888, splat(2u32 as u32));
																v906 = mul64(cat_w(v904, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
																v908 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v899, v904), 8);
																v909 = v29.wrapping_add(8u64);
																v911 = ld_u64((0u64.wrapping_add((v909 as u64))) as *const u8, ix_on(v899, v904), 8);
																v912 = lo::<2, 4>(v908);
																v914 = lo::<2, 4>(shr64(v908, (32u64 as u32) % 64));
																v915 = and_r(v912, splat(65535u32 as u32));
																v916 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v912.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v918 = clt_r(v915, splat(4u32 as u32));
																v919 = bic_r(v899, v918);
																v920 = bsl_r(v919, v216, v209);
																v924 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v920.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v915, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v926 = clt_r(v916, splat(2u32 as u32));
																v927 = and_r(v899, v926);
																v928 = bic_r(v899, v926);
																v930 = ceq_r(v916, splat(1u32 as u32));
																v931 = bic_r(v927, v930);
																v933 = and_r(clt_r(v924, v914), splat(1));
																v938 = bsl_r(v927, cne_r(bsl_r(v931, and_r(ceq_r(v924, v914), splat(1)), v933), R([vdupq_n_u32(0); 2])), v889);
																v939 = any(&v928);
																if v939 {
																	v945 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v914, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																	v947 = and_r(v924, splat(0xffff));
																	v948 = clt_r(v947, splat(512u32 as u32));
																	v949 = v948;
																	v950 = and_r(v928, v949);
																	v955 = lda_u32(add64(v945, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v947.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v950);
																	v961 = bsl_r(v928, and_r(v948, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v955.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v947, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v938);
																	v964 = v961;
																	break 'b199;
																} else {
																	v964 = v938;
																	break 'b199;
																}
															}
															v965 = v964;
															v966 = bic_r(v899, v965);
															v967 = lo::<2, 4>(v911);
															v972 = bsl_r(v899, bsl_r(v966, (lo::<2, 4>(shr64(v911, (32u64 as u32) % 64))), v967), v888);
															v973 = bic_r(v899, v123);
															v974 = any(&v973);
															if v974 {
																v976 = add_r(v887, splat(1u32 as u32));
																(v886, v887, v888, v889) = (v973, v976, v972, v964);
																continue 'l163;
															} else {
																(v892, v893) = (v972, v964);
																break 'b189;
															}
														} else {
															(v892, v893) = (v888, v889);
															break 'b189;
														}
													} else {
														(v892, v893) = (v888, v889);
														break 'b189;
													}
												}
												(v979, v980, v981, v982) = (v398, v379, v393, v338);
												'l194: loop {
													'b206: {
														v983 = any(&v979);
														if v983 {
															v1005 = clt_r(v980, splat(v74 as u32));
															v1008 = and_r(v1005, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v981.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1009 = and_r(v979, v1008);
															v1010 = any(&v1009);
															if v1010 {
																'b211: {
																	v1014 = mul_r(v981, splat(2u32 as u32));
																	v1016 = mul64(cat_w(v1014, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
																	v1018 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1009, v1014), 8);
																	v1019 = v29.wrapping_add(8u64);
																	v1021 = ld_u64((0u64.wrapping_add((v1019 as u64))) as *const u8, ix_on(v1009, v1014), 8);
																	v1022 = lo::<2, 4>(v1018);
																	v1024 = lo::<2, 4>(shr64(v1018, (32u64 as u32) % 64));
																	v1025 = and_r(v1022, splat(65535u32 as u32));
																	v1026 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1022.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1028 = clt_r(v1025, splat(4u32 as u32));
																	v1029 = bic_r(v1009, v1028);
																	v1030 = bsl_r(v1029, v216, v209);
																	v1034 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1030.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1025, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1036 = clt_r(v1026, splat(2u32 as u32));
																	v1037 = and_r(v1009, v1036);
																	v1038 = bic_r(v1009, v1036);
																	v1040 = ceq_r(v1026, splat(1u32 as u32));
																	v1041 = bic_r(v1037, v1040);
																	v1043 = and_r(clt_r(v1034, v1024), splat(1));
																	v1048 = bsl_r(v1037, cne_r(bsl_r(v1041, and_r(ceq_r(v1034, v1024), splat(1)), v1043), R([vdupq_n_u32(0); 2])), v982);
																	v1049 = any(&v1038);
																	if v1049 {
																		v1055 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1024, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v1057 = and_r(v1034, splat(0xffff));
																		v1058 = clt_r(v1057, splat(512u32 as u32));
																		v1059 = v1058;
																		v1060 = and_r(v1038, v1059);
																		v1065 = lda_u32(add64(v1055, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1057.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1060);
																		v1071 = bsl_r(v1038, and_r(v1058, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1065.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1057, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1048);
																		v1074 = v1071;
																		break 'b211;
																	} else {
																		v1074 = v1048;
																		break 'b211;
																	}
																}
																v1075 = v1074;
																v1076 = bic_r(v1009, v1075);
																v1077 = lo::<2, 4>(v1021);
																v1082 = bsl_r(v1009, bsl_r(v1076, (lo::<2, 4>(shr64(v1021, (32u64 as u32) % 64))), v1077), v981);
																v1083 = bic_r(v1009, v123);
																v1084 = any(&v1083);
																if v1084 {
																	v1086 = add_r(v980, splat(1u32 as u32));
																	(v979, v980, v981, v982) = (v1083, v1086, v1082, v1074);
																	continue 'l194;
																} else {
																	(v985, v986) = (v1082, v1074);
																	break 'b206;
																}
															} else {
																(v985, v986) = (v981, v982);
																break 'b206;
															}
														} else {
															(v985, v986) = (v981, v982);
															break 'b206;
														}
													}
													'b212: {
														v987 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v706.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v989 = orr_r(v987, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v799.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v991 = orr_r(v989, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v892.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v994 = orr_r(v991, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v985.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v995 = and_r(v398, v994);
														v996 = f32::from_bits(2143289344u32 as u32);
														v997 = bsl_r(v995, splat(v996.to_bits()), v339);
														v998 = bsl_r(v995, splat(v996.to_bits()), v340);
														v999 = bsl_r(v995, splat(if true { u32::MAX } else { 0 }), v341);
														v1000 = orr_r(v330, v995);
														v1001 = bic_r(v398, v1000);
														v1002 = bic_r(v1001, v123);
														v1003 = any(&v1002);
														if v1003 {
															v1090 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v329), 4);
															v1092 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v361), 4);
															v1094 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v366), 4);
															v1096 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v371), 4);
															v1099 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v706, splat((1i64 as i32) as u32)));
															v1103 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1099), 8);
															v1106 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v799, splat((1i64 as i32) as u32)));
															v1110 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1106), 8);
															v1113 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v892, splat((1i64 as i32) as u32)));
															v1117 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1113), 8);
															v1120 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v985, splat((1i64 as i32) as u32)));
															v1124 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1120), 8);
															v1127 = ((lo::<2, 4>(v1103)));
															v1128 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1090.0[r], v1127.0[r], v998.0[r]); r += 1; } R(_o) };
															v1129 = bsl_r(v1002, v1128, v998);
															v1133 = ((lo::<2, 4>(shr64(v1103, (32u64 as u32) % 64))));
															v1134 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1090.0[r], v1133.0[r], v997.0[r]); r += 1; } R(_o) };
															v1135 = bsl_r(v1002, v1134, v997);
															v1138 = ((lo::<2, 4>(v1110)));
															v1139 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1092.0[r], v1138.0[r], v1129.0[r]); r += 1; } R(_o) };
															v1140 = bsl_r(v1002, v1139, v998);
															v1144 = ((lo::<2, 4>(shr64(v1110, (32u64 as u32) % 64))));
															v1145 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1092.0[r], v1144.0[r], v1135.0[r]); r += 1; } R(_o) };
															v1146 = bsl_r(v1002, v1145, v997);
															v1149 = ((lo::<2, 4>(v1117)));
															v1150 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1094.0[r], v1149.0[r], v1140.0[r]); r += 1; } R(_o) };
															v1151 = bsl_r(v1002, v1150, v998);
															v1155 = ((lo::<2, 4>(shr64(v1117, (32u64 as u32) % 64))));
															v1156 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1094.0[r], v1155.0[r], v1146.0[r]); r += 1; } R(_o) };
															v1157 = bsl_r(v1002, v1156, v997);
															v1160 = ((lo::<2, 4>(v1124)));
															v1161 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1096.0[r], v1160.0[r], v1151.0[r]); r += 1; } R(_o) };
															v1162 = bsl_r(v1002, v1161, v998);
															v1166 = ((lo::<2, 4>(shr64(v1124, (32u64 as u32) % 64))));
															v1167 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1096.0[r], v1166.0[r], v1157.0[r]); r += 1; } R(_o) };
															v1168 = bsl_r(v1002, v1167, v997);
															(v1171, v1172) = (v1168, v1162);
															break 'b212;
														} else {
															(v1171, v1172) = (v997, v998);
															break 'b212;
														}
													}
													v1173 = bic_r(v353, v1000);
													v1174 = bic_r(v1173, v123);
													v1175 = any(&v1174);
													if v1175 {
														v1177 = bsl_r(v1174, v350, v329);
														(v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341) = (v1174, v1177, v1000, v394, v395, v396, v397, v707, v800, v893, v986, v1171, v1172, v999);
														continue 'l49;
													} else {
														(v344, v345, v346) = (v999, v1171, v1172);
														break 'b60;
													}
												}
											}
										}
									}
								}
							} else {
								(v344, v345, v346) = (v341, v339, v340);
								break 'b60;
							}
						} else {
							(v344, v345, v346) = (v341, v339, v340);
							break 'b60;
						}
					}
					v347 = bic_r(v201, v123);
					v348 = any(&v347);
					if v348 {
						v1181 = ceq_r(v344, R([vdupq_n_u32(0); 2]));
						v1182 = and_r(v347, v1181);
						v1183 = any(&v1182);
						if v1183 {
							(v1188, v1189, v1190, v1191, v1192, v1193) = (v1182, v329, v43, splat(if v66 { u32::MAX } else { 0 }), v345, v346);
							'l84: loop {
								v1194 = any(&v1188);
								if v1194 {
									v1197 = clt_r(v1189, v250);
									v1198 = and_r(v1188, v1197);
									v1199 = any(&v1198);
									if v1199 {
										v1203 = mul64(cat_w(v1189, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
										v1205 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1198, v1189), 4);
										(v1208, v1209, v1210, v1211) = (v1198, (0i64 as i32), v1205, v1191);
										'l112: loop {
											'b139: {
												v1212 = any(&v1208);
												if v1212 {
													'b151: {
														v1228 = (v1209 as u32);
														v1229 = (v1228 < v74);
														if v1229 {
															v1233 = bsl_r(v1208, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1210.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1229 { u32::MAX } else { 0 }));
															v1236 = v1233;
															break 'b151;
														} else {
															v1236 = splat(if v1229 { u32::MAX } else { 0 });
															break 'b151;
														}
													}
													v1237 = v1236;
													v1238 = and_r(v1208, v1237);
													v1239 = any(&v1238);
													if v1239 {
														'b190: {
															v1242 = mul_r(v1210, splat(2u32 as u32));
															v1244 = mul64(cat_w(v1242, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
															v1246 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1238, v1242), 8);
															v1247 = v29.wrapping_add(8u64);
															v1249 = ld_u64((0u64.wrapping_add((v1247 as u64))) as *const u8, ix_on(v1238, v1242), 8);
															v1250 = lo::<2, 4>(v1246);
															v1252 = lo::<2, 4>(shr64(v1246, (32u64 as u32) % 64));
															v1253 = and_r(v1250, splat(65535u32 as u32));
															v1254 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1250.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1256 = clt_r(v1253, splat(4u32 as u32));
															v1257 = bic_r(v1238, v1256);
															v1258 = bsl_r(v1257, v216, v209);
															v1262 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1258.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1253, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1264 = clt_r(v1254, splat(2u32 as u32));
															v1265 = and_r(v1238, v1264);
															v1266 = bic_r(v1238, v1264);
															v1268 = ceq_r(v1254, splat(1u32 as u32));
															v1269 = bic_r(v1265, v1268);
															v1271 = and_r(clt_r(v1262, v1252), splat(1));
															v1276 = bsl_r(v1265, cne_r(bsl_r(v1269, and_r(ceq_r(v1262, v1252), splat(1)), v1271), R([vdupq_n_u32(0); 2])), v1211);
															v1277 = any(&v1266);
															if v1277 {
																v1283 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1252, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1285 = and_r(v1262, splat(0xffff));
																v1286 = clt_r(v1285, splat(512u32 as u32));
																v1287 = v1286;
																v1288 = and_r(v1266, v1287);
																v1293 = lda_u32(add64(v1283, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1285.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1288);
																v1299 = bsl_r(v1266, and_r(v1286, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1293.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1285, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1276);
																v1302 = v1299;
																break 'b190;
															} else {
																v1302 = v1276;
																break 'b190;
															}
														}
														v1303 = v1302;
														v1304 = bic_r(v1238, v1303);
														v1305 = lo::<2, 4>(v1249);
														v1310 = bsl_r(v1238, bsl_r(v1304, (lo::<2, 4>(shr64(v1249, (32u64 as u32) % 64))), v1305), v1210);
														v1311 = bic_r(v1238, v123);
														v1312 = any(&v1311);
														if v1312 {
															v1315 = (v1228.wrapping_add(1u32) as i32);
															(v1208, v1209, v1210, v1211) = (v1311, v1315, v1310, v1302);
															continue 'l112;
														} else {
															(v1214, v1215) = (v1310, v1302);
															break 'b139;
														}
													} else {
														(v1214, v1215) = (v1210, v1211);
														break 'b139;
													}
												} else {
													(v1214, v1215) = (v1210, v1211);
													break 'b139;
												}
											}
											'b166: {
												v1216 = bic_r(v1198, v123);
												v1218 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1214.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1219 = and_r(v1216, v1218);
												v1220 = f32::from_bits(2143289344u32 as u32);
												v1221 = bsl_r(v1219, splat(v1220.to_bits()), v1192);
												v1222 = bsl_r(v1219, splat(v1220.to_bits()), v1193);
												v1223 = orr_r(v1190, v1219);
												v1224 = bic_r(v1216, v1223);
												v1225 = bic_r(v1224, v123);
												v1226 = any(&v1225);
												if v1226 {
													v1321 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1214, splat((1i64 as i32) as u32)));
													v1323 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1225, v1189), 4);
													v1324 = v1321;
													v1328 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1225, v1324), 8);
													v1331 = ((lo::<2, 4>(v1328)));
													v1332 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1323.0[r], v1331.0[r], v1222.0[r]); r += 1; } R(_o) };
													v1333 = bsl_r(v1225, v1332, v1222);
													v1337 = ((lo::<2, 4>(shr64(v1328, (32u64 as u32) % 64))));
													v1338 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1323.0[r], v1337.0[r], v1221.0[r]); r += 1; } R(_o) };
													v1339 = bsl_r(v1225, v1338, v1221);
													(v1342, v1343) = (v1339, v1333);
													break 'b166;
												} else {
													(v1342, v1343) = (v1221, v1222);
													break 'b166;
												}
											}
											v1344 = bic_r(v1198, v1223);
											v1345 = bic_r(v1344, v123);
											v1346 = any(&v1345);
											if v1346 {
												v1349 = bsl_r(v1345, add_r(v1189, splat(1u32 as u32)), v1189);
												(v1188, v1189, v1190, v1191, v1192, v1193) = (v1345, v1349, v1223, v1215, v1342, v1343);
												continue 'l84;
											} else {
												(v325, v326) = (v1342, v1343);
												break 'b50;
											}
										}
									} else {
										(v325, v326) = (v1192, v1193);
										break 'b50;
									}
								} else {
									(v325, v326) = (v1192, v1193);
									break 'b50;
								}
							}
						} else {
							(v325, v326) = (v345, v346);
							break 'b50;
						}
					} else {
						(v325, v326) = (v345, v346);
						break 'b50;
					}
				}
			} else {
				(v325, v326) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b62: {
			if v217 {
				(v1357, v1358, v1359, v1360, v1361, v1362) = (v202, v245, v43, splat(if v66 { u32::MAX } else { 0 }), v325, v326);
				'l61: loop {
					v1363 = any(&v1357);
					if v1363 {
						v1366 = clt_r(v1358, v250);
						v1367 = and_r(v1357, v1366);
						v1368 = any(&v1367);
						if v1368 {
							'b94: {
								v1372 = mul64(cat_w(v1358, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v1374 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1367, v1358), 4);
								if v1368 {
									if ((0u32 < v74)) {
										(v1377, v1378, v1379, v1380, v1381) = (v1367, v1374, v43, v1360, (0i64 as i32));
										'l103: loop {
											'b128: {
												v1383 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1378.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1384 = and_r(v1377, v1383);
												v1385 = orr_r(v1379, v1384);
												v1386 = bic_r(v1377, v1385);
												v1387 = bic_r(v1386, v123);
												v1388 = any(&v1387);
												if v1388 {
													'b140: {
														v1403 = mul_r(v1378, splat(2u32 as u32));
														v1405 = mul64(cat_w(v1403, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v1407 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1387, v1403), 8);
														v1408 = v29.wrapping_add(8u64);
														v1410 = ld_u64((0u64.wrapping_add((v1408 as u64))) as *const u8, ix_on(v1387, v1403), 8);
														v1411 = lo::<2, 4>(v1407);
														v1413 = lo::<2, 4>(shr64(v1407, (32u64 as u32) % 64));
														v1414 = and_r(v1411, splat(65535u32 as u32));
														v1415 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1411.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v129 {
															v1421 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1414.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1425 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1421, splat(0u32 as u32)), splat(1))), v234);
															v1430 = orr_r(v1425, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1421, splat(1u32 as u32)), splat(1))), v235));
															v1435 = orr_r(v1430, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1421, splat(2u32 as u32)), splat(1))), v236));
															v1440 = orr_r(v1435, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1421, splat(3u32 as u32)), splat(1))), v237));
															v1444 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1440.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1414, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1491 = v1444;
															break 'b140;
														} else {
															v1446 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1414.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1450 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(0u32 as u32)), splat(1))), v234);
															v1455 = orr_r(v1450, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(1u32 as u32)), splat(1))), v235));
															v1460 = orr_r(v1455, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(2u32 as u32)), splat(1))), v236));
															v1465 = orr_r(v1460, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(3u32 as u32)), splat(1))), v237));
															v1470 = orr_r(v1465, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(4u32 as u32)), splat(1))), v238));
															v1475 = orr_r(v1470, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(5u32 as u32)), splat(1))), v239));
															v1480 = orr_r(v1475, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(6u32 as u32)), splat(1))), v240));
															v1485 = orr_r(v1480, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1446, splat(7u32 as u32)), splat(1))), v241));
															v1489 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1485.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1414, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1491 = v1489;
															break 'b140;
														}
													}
													'b169: {
														v1493 = ceq_r(v1415, splat(1u32 as u32));
														v1494 = and_r(v1387, v1493);
														v1495 = bic_r(v1387, v1493);
														v1497 = bsl_r(v1494, clt_r(v1491, v1413), v1380);
														v1498 = any(&v1495);
														if v1498 {
															v1501 = ceq_r(v1415, splat(0u32 as u32));
															v1502 = and_r(v1495, v1501);
															v1503 = bic_r(v1495, v1501);
															v1505 = bsl_r(v1502, ceq_r(v1491, v1413), v1497);
															v1506 = any(&v1503);
															if v1506 {
																v1522 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1413, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1524 = and_r(v1491, splat(0xffff));
																v1525 = clt_r(v1524, splat(512u32 as u32));
																v1526 = v1525;
																v1527 = and_r(v1503, v1526);
																v1532 = lda_u32(add64(v1522, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1524.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1527);
																v1538 = bsl_r(v1503, and_r(v1525, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1532.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1524, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1505);
																v1509 = v1538;
																break 'b169;
															} else {
																v1509 = v1505;
																break 'b169;
															}
														} else {
															v1509 = v1497;
															break 'b169;
														}
													}
													v1510 = v1509;
													v1511 = bic_r(v1387, v1510);
													v1512 = lo::<2, 4>(v1410);
													v1517 = bsl_r(v1387, bsl_r(v1511, (lo::<2, 4>(shr64(v1410, (32u64 as u32) % 64))), v1512), v1378);
													(v1418, v1419) = (v1517, v1509);
													break 'b128;
												} else {
													(v1418, v1419) = (v1378, v1380);
													break 'b128;
												}
											}
											if v1388 {
												v1543 = ((((v1381 as u32)).wrapping_add(1u32)) as i32);
												if v1388 {
													if ((((v1543 as u32)) < v74)) {
														(v1377, v1378, v1379, v1380, v1381) = (v1387, v1418, v1385, v1419, v1543);
														continue 'l103;
													} else {
														(v1390, v1391) = (v1418, v1419);
														break 'b94;
													}
												} else {
													(v1390, v1391) = (v1418, v1419);
													break 'b94;
												}
											} else {
												(v1390, v1391) = (v1418, v1419);
												break 'b94;
											}
										}
									} else {
										(v1390, v1391) = (v1374, v1360);
										break 'b94;
									}
								} else {
									(v1390, v1391) = (v1374, v1360);
									break 'b94;
								}
							}
							'b117: {
								v1392 = bic_r(v1367, v123);
								v1393 = any(&v1392);
								if v1393 {
									v1553 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1390.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1554 = and_r(v1392, v1553);
									v1555 = f32::from_bits(2143289344u32 as u32);
									v1556 = bsl_r(v1554, splat(v1555.to_bits()), v1361);
									v1557 = bsl_r(v1554, splat(v1555.to_bits()), v1362);
									v1558 = orr_r(v1359, v1554);
									v1559 = bic_r(v1392, v1558);
									v1560 = bic_r(v1559, v123);
									v1561 = any(&v1560);
									if v1561 {
										v1574 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1390, splat((1i64 as i32) as u32)));
										v1576 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1560, v1358), 4);
										v1577 = v1574;
										v1581 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1560, v1577), 8);
										v1584 = ((lo::<2, 4>(v1581)));
										v1585 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1576.0[r], v1584.0[r], v1557.0[r]); r += 1; } R(_o) };
										v1586 = bsl_r(v1560, v1585, v1557);
										v1590 = ((lo::<2, 4>(shr64(v1581, (32u64 as u32) % 64))));
										v1591 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1576.0[r], v1590.0[r], v1556.0[r]); r += 1; } R(_o) };
										v1592 = bsl_r(v1560, v1591, v1556);
										(v1564, v1565, v1566) = (v1558, v1592, v1586);
										break 'b117;
									} else {
										(v1564, v1565, v1566) = (v1558, v1556, v1557);
										break 'b117;
									}
								} else {
									(v1564, v1565, v1566) = (v1359, v1361, v1362);
									break 'b117;
								}
							}
							v1567 = bic_r(v1367, v1564);
							v1568 = bic_r(v1567, v123);
							v1569 = any(&v1568);
							if v1569 {
								v1595 = add_r(v1358, splat(1u32 as u32));
								(v1357, v1358, v1359, v1360, v1361, v1362) = (v1568, v1595, v1564, v1391, v1565, v1566);
								continue 'l61;
							} else {
								(v1354, v1355) = (v1566, v1565);
								break 'b62;
							}
						} else {
							(v1354, v1355) = (v1362, v1361);
							break 'b62;
						}
					} else {
						(v1354, v1355) = (v1362, v1361);
						break 'b62;
					}
				}
			} else {
				(v1354, v1355) = (v326, v325);
				break 'b62;
			}
		}
		if v125 {
			v1598 = mul_r(splat(2u32 as u32), v128);
			{ let i = words2(v1598); stj_u32(v124, v1354, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v1603 = add_r(v1598, splat(1u32 as u32));
			{ let i = words2(v1603); stj_u32(v124, v1355, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

