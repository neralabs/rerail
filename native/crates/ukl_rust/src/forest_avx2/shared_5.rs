//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `copyContinuationBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1db4db5130545d4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v82 = clt_r(v58, splat(v23 as u32));
			v83 = any(&v82);
			v84 = bic_r(v0, v82);
			v85 = any(&v84);
			if v85 {
				'b25: {
					if v83 {
						v88 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
						v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
						v91 = add64(splat64(v6 as u64), v90);
						cpy(at(0u64.wrapping_add((v6 as u64)), v88, 2), at(0u64.wrapping_add((v3 as u64)), v88, 2), &v82, 2);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v97 = clt_r(v58, splat(v67 as u32));
				v98 = any(&v97);
				if v98 {
					v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
					v103 = mul64(v102, splat64(12u64 as u64));
					v104 = add64(splat64(v7 as u64), v103);
					cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
					v107 = mul64(v102, splat64(4u64 as u64));
					v108 = add64(splat64(v8 as u64), v107);
					cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
					return;
				} else {
					return;
				}
			} else {
				v128 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
				v130 = mul64(cat_w(v128, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
				v131 = add64(splat64(v6 as u64), v130);
				cpy(at(0u64.wrapping_add((v6 as u64)), v128, 2), at(0u64.wrapping_add((v3 as u64)), v128, 2), &v0, 2);
				v135 = clt_r(v58, splat(v67 as u32));
				v136 = any(&v135);
				if v136 {
					v114 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v115 = cat_w(v114, R([vdupq_n_u32(0); 1]));
					v116 = mul64(v115, splat64(12u64 as u64));
					v117 = add64(splat64(v7 as u64), v116);
					cpy(at(0u64.wrapping_add((v7 as u64)), v114, 12), at(0u64.wrapping_add((v4 as u64)), v114, 12), &v135, 12);
					v120 = mul64(v115, splat64(4u64 as u64));
					v121 = add64(splat64(v8 as u64), v120);
					cpy(at(0u64.wrapping_add((v8 as u64)), v114, 4), at(0u64.wrapping_add((v5 as u64)), v114, 4), &v135, 4);
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `initBatchTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib459cd1affba0a60(cx: Cx) {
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
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v97: R<1>;
	let mut v188: u32;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v110: u32;
	let mut v200: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v219: R<2>;
	let mut v217: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v244: u64;
	let mut v141: R<2>;
	let mut v139: u64;
	let mut v248: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v259: u64;
	let mut v171: u64;
	let mut v182: u64;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v80 = fla((fp as u64).wrapping_add(14852), 12);
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v82 = fla((fp as u64).wrapping_add(14856), 12);
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v106.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v119.0[r]); } }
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
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v155 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v157 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v159 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v161 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v163 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v165 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v275.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v197.0[r]); } }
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
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v232 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v234 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v236 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v238 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v240 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v242 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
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

/// `packBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbedc510a76eb712(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<1>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v78: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v104: u32;
	'b5: {
		v3 = k;
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 1]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = and_r(v3, v52);
	v54 = bic_r(v3, v53);
	v55 = any(&v54);
	if v55 {
		'b15: {
			v57 = mul_r(splat(32u32 as u32), v50);
			v58 = bsl_r(v54, { let w0 = words1(v57); let w1 = words1(splat(v17 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
			if v55 {
				(v61, v62, v63, v64) = (v54, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v65 = add_r(v58, splat(v62 as u32));
						v66 = cge_r(v65, splat(v15 as u32));
						v67 = mul_r(v65, splat(v17 as u32));
						v71 = orr_r(v66, cge_r(v67, add_r(v57, splat(32u32 as u32))));
						v72 = and_r(v61, v71);
						v73 = orr_r(v63, v72);
						v74 = bic_r(v61, v73);
						v75 = bic_r(v74, v53);
						v76 = any(&v75);
						if v76 {
							v82 = v67;
							v84 = sub_r(v82, v57);
							v88 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v65.0[r], v75.0[r]) }]);
							v90 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v84.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v91 = bic_r(v75, v90);
							v93 = R([{ let r = 0usize; vshlq_u32(v88.0[r], vreinterpretq_s32_u32(vandq_u32(v84.0[r], vdupq_n_u32(31)))) }]);
							v99 = bsl_r(v75, orr_r(v64, bsl_r(v91, R([{ let r = 0usize; vshlq_u32(v88.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v84).0[r], vdupq_n_u32(31))))) }]), v93)), v64);
							v102 = v99;
							break 'b20;
						} else {
							v102 = v64;
							break 'b20;
						}
					}
					if v76 {
						v104 = v62.wrapping_add(1u32);
						if v76 {
							if ((v104 < 34u32)) {
								(v61, v62, v63, v64) = (v75, v104, v73, v102);
								continue 'l14;
							} else {
								v78 = v102;
								break 'b15;
							}
						} else {
							v78 = v102;
							break 'b15;
						}
					} else {
						v78 = v102;
						break 'b15;
					}
				}
			} else {
				v78 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v55 {
			{ let v: R<1> = v78; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v54.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1b111b446c4a2eb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<1>;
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
	let mut v29: u32;
	let mut v35: R<1>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v114: u32;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v121: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v448: bool;
	let mut v440: bool;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v457: R<2>;
	let mut v459: R<1>;
	let mut v623: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v862: R<1>;
	let mut v867: R<1>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v632: R<2>;
	let mut v634: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: f32;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v486: R<1>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: u64;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v595: R<2>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: u32;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v528: R<1>;
	let mut v609: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: f32;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v551: R<1>;
	let mut v557: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v536: R<1>;
	let mut v560: u32;
	let mut v661: R<1>;
	let mut v663: R<2>;
	let mut v665: R<2>;
	let mut v666: u64;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v845: R<2>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v679: R<1>;
	let mut v683: R<1>;
	let mut v688: R<1>;
	let mut v693: R<1>;
	let mut v698: R<1>;
	let mut v702: R<1>;
	let mut v705: R<1>;
	let mut v859: R<1>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v723: R<1>;
	let mut v728: R<1>;
	let mut v733: R<1>;
	let mut v738: R<1>;
	let mut v743: R<1>;
	let mut v748: R<1>;
	let mut v753: R<1>;
	let mut v757: R<1>;
	let mut v762: R<2>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v810: u32;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v778: R<1>;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v791: R<2>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v801: R<1>;
	let mut v807: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v786: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v358: u64;
	let mut v360: u32;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v386: u64;
	let mut v388: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v414: u64;
	let mut v416: u32;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	'b5: {
		v17 = R([vdupq_n_u32(u32::MAX); 1]);
		v18 = (*cx.argv.add(0) as u64);
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v35 = R([vdupq_n_u32(0); 1]);
		v59 = false;
		v61 = (((v18 as u64)) as *const u32).read_unaligned();
		v63 = (((v18.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v18.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v28.wrapping_add((((v29 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v28.wrapping_add((((v29.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v28.wrapping_add((((v29.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = and_r(v101, splat(0xffff));
	v106 = v100.wrapping_mul(((((v102 as u16)) as u32)));
	v108 = add_r(splat(v106 as u32), v103);
	v110 = cge_r(v108, splat(v61 as u32));
	v111 = bic_r(v17, v110);
	v112 = any(&v111);
	if v112 {
		'b16: {
			v114 = v61.checked_div(v63).unwrap_or(0);
			v115 = bsl_r(v111, { let w0 = words1(v108); let w1 = words1(splat(v114 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
			v117 = sub_r(v108, mul_r(v115, splat(v114 as u32)));
			v119 = add_r(mul_r(v117, splat(v63 as u32)), v115);
			v120 = (v65 <= 8u32);
			v121 = (v65 <= 16u32);
			if v121 {
				'b17: {
					if ((0u32 < v65)) {
						v155 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v157 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v159 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v155, ((v157 as u16)), v117);
						v160 = v159;
						v163 = v160;
						break 'b17;
					} else {
						v163 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v169 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v171 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v173 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v169, ((v171 as u16)), v117);
						v174 = v173;
						v177 = v174;
						break 'b24;
					} else {
						v177 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b35: {
					if ((2u32 < v65)) {
						v183 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v185 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v187 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v183, ((v185 as u16)), v117);
						v188 = v187;
						v191 = v188;
						break 'b35;
					} else {
						v191 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b49: {
					if ((3u32 < v65)) {
						v197 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v199 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v201 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v197, ((v199 as u16)), v117);
						v202 = v201;
						v205 = v202;
						break 'b49;
					} else {
						v205 = splat(0u32 as u32);
						break 'b49;
					}
				}
				'b65: {
					if ((4u32 < v65)) {
						v211 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v213 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v215 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v211, ((v213 as u16)), v117);
						v216 = v215;
						v219 = v216;
						break 'b65;
					} else {
						v219 = splat(0u32 as u32);
						break 'b65;
					}
				}
				'b86: {
					if ((5u32 < v65)) {
						v225 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v227 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v229 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v225, ((v227 as u16)), v117);
						v230 = v229;
						v233 = v230;
						break 'b86;
					} else {
						v233 = splat(0u32 as u32);
						break 'b86;
					}
				}
				'b103: {
					if ((6u32 < v65)) {
						v239 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v241 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v243 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v239, ((v241 as u16)), v117);
						v244 = v243;
						v247 = v244;
						break 'b103;
					} else {
						v247 = splat(0u32 as u32);
						break 'b103;
					}
				}
				'b115: {
					if ((7u32 < v65)) {
						v253 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v255 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v257 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v111, v253, ((v255 as u16)), v117);
						v258 = v257;
						v261 = v258;
						break 'b115;
					} else {
						v261 = splat(0u32 as u32);
						break 'b115;
					}
				}
				'b118: {
					if v120 {
						v271 = bsl_r(v111, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v163, v177), v191), v205), v219), v233), v247), v261), splat(256u32 as u32)), splat(if v120 { u32::MAX } else { 0 }));
						v274 = v271;
						break 'b118;
					} else {
						v274 = splat(if v120 { u32::MAX } else { 0 });
						break 'b118;
					}
				}
				v275 = v274;
				v276 = and_r(v111, v275);
				v277 = bic_r(v111, v275);
				v278 = bsl_r(v276, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v280 = orr_r(v163, R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
				v282 = orr_r(v280, R([{ let r = 0usize; vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v285 = bsl_r(v276, orr_r(v282, R([{ let r = 0usize; vshlq_u32(v205.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v287 = orr_r(v219, R([{ let r = 0usize; vshlq_u32(v233.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
				v289 = orr_r(v287, R([{ let r = 0usize; vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v292 = bsl_r(v276, orr_r(v289, R([{ let r = 0usize; vshlq_u32(v261.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v293 = any(&v277);
				if v293 {
					v297 = bsl_r(v277, orr_r(v163, R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v300 = bsl_r(v277, orr_r(v191, R([{ let r = 0usize; vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v303 = bsl_r(v277, orr_r(v219, R([{ let r = 0usize; vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v306 = bsl_r(v277, orr_r(v247, R([{ let r = 0usize; vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					if ((!v120)) {
						'b125: {
							if ((8u32 < v65)) {
								v316 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v318 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v320 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v316, ((v318 as u16)), v117);
								v321 = v320;
								v324 = v321;
								break 'b125;
							} else {
								v324 = splat(0u32 as u32);
								break 'b125;
							}
						}
						'b128: {
							if ((9u32 < v65)) {
								v330 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v332 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v334 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v330, ((v332 as u16)), v117);
								v335 = v334;
								v338 = v335;
								break 'b128;
							} else {
								v338 = splat(0u32 as u32);
								break 'b128;
							}
						}
						'b131: {
							if ((10u32 < v65)) {
								v344 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v346 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v348 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v344, ((v346 as u16)), v117);
								v349 = v348;
								v352 = v349;
								break 'b131;
							} else {
								v352 = splat(0u32 as u32);
								break 'b131;
							}
						}
						'b134: {
							if ((11u32 < v65)) {
								v358 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v360 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v362 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v358, ((v360 as u16)), v117);
								v363 = v362;
								v366 = v363;
								break 'b134;
							} else {
								v366 = splat(0u32 as u32);
								break 'b134;
							}
						}
						'b137: {
							if ((12u32 < v65)) {
								v372 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v374 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v376 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v372, ((v374 as u16)), v117);
								v377 = v376;
								v380 = v377;
								break 'b137;
							} else {
								v380 = splat(0u32 as u32);
								break 'b137;
							}
						}
						'b140: {
							if ((13u32 < v65)) {
								v386 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v388 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v390 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v386, ((v388 as u16)), v117);
								v391 = v390;
								v394 = v391;
								break 'b140;
							} else {
								v394 = splat(0u32 as u32);
								break 'b140;
							}
						}
						'b143: {
							if ((14u32 < v65)) {
								v400 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v402 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v404 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v400, ((v402 as u16)), v117);
								v405 = v404;
								v408 = v405;
								break 'b143;
							} else {
								v408 = splat(0u32 as u32);
								break 'b143;
							}
						}
						'b146: {
							if ((15u32 < v65)) {
								v414 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v416 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v418 = i03b6fd1c8bebefd4(cx, fp.wrapping_add(27136), v277, v414, ((v416 as u16)), v117);
								v419 = v418;
								v422 = v419;
								break 'b146;
							} else {
								v422 = splat(0u32 as u32);
								break 'b146;
							}
						}
						v425 = bsl_r(v277, orr_r(v324, R([{ let r = 0usize; vshlq_u32(v338.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						v428 = bsl_r(v277, orr_r(v352, R([{ let r = 0usize; vshlq_u32(v366.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						v431 = bsl_r(v277, orr_r(v380, R([{ let r = 0usize; vshlq_u32(v394.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						v434 = bsl_r(v277, orr_r(v408, R([{ let r = 0usize; vshlq_u32(v422.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, v297, v300, v303, v306, v425, v428, v431, v434);
						break 'b16;
					} else {
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, v297, v300, v303, v306, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v141 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v115.0[r], v111.0[r]) }]);
			v142 = add_r(v115, splat(1u32 as u32));
			v146 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v142.0[r], v111.0[r]) }]);
			v147 = v127;
			v148 = and_r(v111, v147);
			v149 = bic_r(v111, v147);
			v150 = any(&v148);
			if v150 {
				(v442, v443, v444, v445, v446, v447) = (v148, v141, v35, splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l22: loop {
					v448 = any(&v442);
					if v448 {
						v451 = clt_r(v443, v146);
						v452 = and_r(v442, v451);
						v453 = any(&v452);
						if v453 {
							'b46: {
								v457 = mul64(cat_w(v443, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v459 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v443.0[r], v452.0[r]) }]);
								if v453 {
									if ((0u32 < v67)) {
										(v462, v463, v464, v465, v466) = (v452, v459, v35, v445, 0u32);
										'l50: loop {
											'b68: {
												v468 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v463.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v469 = and_r(v462, v468);
												v470 = orr_r(v464, v469);
												v471 = bic_r(v462, v470);
												v472 = bic_r(v471, v110);
												v473 = any(&v472);
												if v473 {
													'b78: {
														v486 = mul_r(v463, splat(2u32 as u32));
														v488 = mul64(cat_w(v486, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v490 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v472, v486), 8);
														v491 = v21.wrapping_add(8u64);
														v493 = ld_u64((0u64.wrapping_add((v491 as u64))) as *const u8, ix_on(v472, v486), 8);
														v494 = lo::<1, 2>(v490);
														v496 = lo::<1, 2>(shr64(v490, (32u64 as u32) % 64));
														v497 = and_r(v494, splat(65535u32 as u32));
														v498 = R([{ let r = 0usize; vshlq_u32(v494.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														v500 = clt_r(v497, splat(4u32 as u32));
														v501 = bic_r(v472, v500);
														v502 = bsl_r(v501, v129, v128);
														v506 = and_r(R([{ let r = 0usize; vshlq_u32(v502.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v497, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
														v508 = ceq_r(v498, splat(1u32 as u32));
														v509 = and_r(v472, v508);
														v510 = bic_r(v472, v508);
														v512 = bsl_r(v509, clt_r(v506, v496), v465);
														v513 = any(&v510);
														if v513 {
															v520 = ceq_r(v498, splat(0u32 as u32));
															v521 = and_r(v510, v520);
															v522 = bic_r(v510, v520);
															v524 = bsl_r(v521, ceq_r(v506, v496), v512);
															v525 = any(&v522);
															if v525 {
																v541 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v496, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v543 = and_r(v506, splat(0xffff));
																v544 = clt_r(v543, splat(512u32 as u32));
																v545 = v544;
																v546 = and_r(v522, v545);
																v551 = lda_u32(add64(v541, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v543.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v546);
																v557 = bsl_r(v522, and_r(v544, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v543, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v524);
																v528 = v557;
																break 'b78;
															} else {
																v528 = v524;
																break 'b78;
															}
														} else {
															v528 = v512;
															break 'b78;
														}
													}
													v529 = v528;
													v530 = bic_r(v472, v529);
													v531 = lo::<1, 2>(v493);
													v536 = bsl_r(v472, bsl_r(v530, (lo::<1, 2>(shr64(v493, (32u64 as u32) % 64))), v531), v463);
													(v516, v517) = (v536, v528);
													break 'b68;
												} else {
													(v516, v517) = (v463, v465);
													break 'b68;
												}
											}
											if v473 {
												v560 = v466.wrapping_add(1u32);
												if v473 {
													if ((v560 < v67)) {
														(v462, v463, v464, v465, v466) = (v472, v516, v470, v517, v560);
														continue 'l50;
													} else {
														(v475, v476) = (v516, v517);
														break 'b46;
													}
												} else {
													(v475, v476) = (v516, v517);
													break 'b46;
												}
											} else {
												(v475, v476) = (v516, v517);
												break 'b46;
											}
										}
									} else {
										(v475, v476) = (v459, v445);
										break 'b46;
									}
								} else {
									(v475, v476) = (v459, v445);
									break 'b46;
								}
							}
							'b61: {
								v477 = bic_r(v452, v110);
								v478 = any(&v477);
								if v478 {
									v569 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v475.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v570 = and_r(v477, v569);
									v571 = f32::from_bits(2143289344u32 as u32);
									v572 = bsl_r(v570, splat(v571.to_bits()), v446);
									v573 = bsl_r(v570, splat(v571.to_bits()), v447);
									v574 = orr_r(v444, v570);
									v575 = bic_r(v477, v574);
									v576 = bic_r(v575, v110);
									v577 = any(&v576);
									if v577 {
										v589 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v475, splat((1i64 as i32) as u32)));
										v591 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v443.0[r], v576.0[r]) }]);
										v595 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v576, v589), 8);
										v598 = ((lo::<1, 2>(v595)));
										v599 = R([{ let r = 0usize; vfmaq_f32_bits(v591.0[r], v598.0[r], v573.0[r]) }]);
										v600 = bsl_r(v576, v599, v573);
										v604 = ((lo::<1, 2>(shr64(v595, (32u64 as u32) % 64))));
										v605 = R([{ let r = 0usize; vfmaq_f32_bits(v591.0[r], v604.0[r], v572.0[r]) }]);
										v606 = bsl_r(v576, v605, v572);
										(v580, v581, v582) = (v574, v606, v600);
										break 'b61;
									} else {
										(v580, v581, v582) = (v574, v572, v573);
										break 'b61;
									}
								} else {
									(v580, v581, v582) = (v444, v446, v447);
									break 'b61;
								}
							}
							v583 = bic_r(v452, v580);
							v584 = bic_r(v583, v110);
							v585 = any(&v584);
							if v585 {
								v609 = add_r(v443, splat(1u32 as u32));
								(v442, v443, v444, v445, v446, v447) = (v584, v609, v580, v476, v581, v582);
								continue 'l22;
							} else {
								(v438, v439) = (v581, v582);
								break 'b23;
							}
						} else {
							(v438, v439) = (v446, v447);
							break 'b23;
						}
					} else {
						(v438, v439) = (v446, v447);
						break 'b23;
					}
				}
			} else {
				(v438, v439) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b34: {
			v440 = any(&v149);
			if v440 {
				(v617, v618, v619, v620, v621, v622) = (v149, v141, v35, splat(if v59 { u32::MAX } else { 0 }), v438, v439);
				'l33: loop {
					v623 = any(&v617);
					if v623 {
						v626 = clt_r(v618, v146);
						v627 = and_r(v617, v626);
						v628 = any(&v627);
						if v628 {
							'b64: {
								v632 = mul64(cat_w(v618, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v634 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v618.0[r], v627.0[r]) }]);
								if v628 {
									if ((0u32 < v67)) {
										(v637, v638, v639, v640, v641) = (v627, v634, v35, v620, 0u32);
										'l71: loop {
											'b91: {
												v643 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v638.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v644 = and_r(v637, v643);
												v645 = orr_r(v639, v644);
												v646 = bic_r(v637, v645);
												v647 = bic_r(v646, v110);
												v648 = any(&v647);
												if v648 {
													'b98: {
														v661 = mul_r(v638, splat(2u32 as u32));
														v663 = mul64(cat_w(v661, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v665 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v647, v661), 8);
														v666 = v21.wrapping_add(8u64);
														v668 = ld_u64((0u64.wrapping_add((v666 as u64))) as *const u8, ix_on(v647, v661), 8);
														v669 = lo::<1, 2>(v665);
														v671 = lo::<1, 2>(shr64(v665, (32u64 as u32) % 64));
														v672 = and_r(v669, splat(65535u32 as u32));
														v673 = R([{ let r = 0usize; vshlq_u32(v669.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														if v120 {
															v679 = R([{ let r = 0usize; vshlq_u32(v672.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v683 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v679, splat(0u32 as u32)), splat(1))), v130);
															v688 = orr_r(v683, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v679, splat(1u32 as u32)), splat(1))), v131));
															v693 = orr_r(v688, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v679, splat(2u32 as u32)), splat(1))), v132));
															v698 = orr_r(v693, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v679, splat(3u32 as u32)), splat(1))), v133));
															v702 = and_r(R([{ let r = 0usize; vshlq_u32(v698.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v672, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v705 = v702;
															break 'b98;
														} else {
															if v121 {
																v714 = R([{ let r = 0usize; vshlq_u32(v672.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
																v718 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(0u32 as u32)), splat(1))), v130);
																v723 = orr_r(v718, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(1u32 as u32)), splat(1))), v131));
																v728 = orr_r(v723, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(2u32 as u32)), splat(1))), v132));
																v733 = orr_r(v728, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(3u32 as u32)), splat(1))), v133));
																v738 = orr_r(v733, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(4u32 as u32)), splat(1))), v134));
																v743 = orr_r(v738, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(5u32 as u32)), splat(1))), v135));
																v748 = orr_r(v743, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(6u32 as u32)), splat(1))), v136));
																v753 = orr_r(v748, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v714, splat(7u32 as u32)), splat(1))), v137));
																v757 = and_r(R([{ let r = 0usize; vshlq_u32(v753.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v672, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
																v705 = v757;
																break 'b98;
															} else {
																v762 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v672, splat(v69 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v766 = i309c5c274c269db7(cx, fp.wrapping_add(27136), v647, v762, and_r(and_r(R([{ let r = 0usize; vshlq_u32(v669.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(0xffff)), v117);
																v767 = v766;
																v705 = v767;
																break 'b98;
															}
														}
													}
													'b112: {
														v707 = ceq_r(v673, splat(1u32 as u32));
														v708 = and_r(v647, v707);
														v709 = bic_r(v647, v707);
														v711 = bsl_r(v708, clt_r(v705, v671), v640);
														v712 = any(&v709);
														if v712 {
															v770 = ceq_r(v673, splat(0u32 as u32));
															v771 = and_r(v709, v770);
															v772 = bic_r(v709, v770);
															v774 = bsl_r(v771, ceq_r(v705, v671), v711);
															v775 = any(&v772);
															if v775 {
																v791 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v671, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v793 = and_r(v705, splat(0xffff));
																v794 = clt_r(v793, splat(512u32 as u32));
																v795 = v794;
																v796 = and_r(v772, v795);
																v801 = lda_u32(add64(v791, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v793.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v796);
																v807 = bsl_r(v772, and_r(v794, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v801.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v793, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v774);
																v778 = v807;
																break 'b112;
															} else {
																v778 = v774;
																break 'b112;
															}
														} else {
															v778 = v711;
															break 'b112;
														}
													}
													v779 = v778;
													v780 = bic_r(v647, v779);
													v781 = lo::<1, 2>(v668);
													v786 = bsl_r(v647, bsl_r(v780, (lo::<1, 2>(shr64(v668, (32u64 as u32) % 64))), v781), v638);
													(v676, v677) = (v786, v778);
													break 'b91;
												} else {
													(v676, v677) = (v638, v640);
													break 'b91;
												}
											}
											if v648 {
												v810 = v641.wrapping_add(1u32);
												if v648 {
													if ((v810 < v67)) {
														(v637, v638, v639, v640, v641) = (v647, v676, v645, v677, v810);
														continue 'l71;
													} else {
														(v650, v651) = (v676, v677);
														break 'b64;
													}
												} else {
													(v650, v651) = (v676, v677);
													break 'b64;
												}
											} else {
												(v650, v651) = (v676, v677);
												break 'b64;
											}
										}
									} else {
										(v650, v651) = (v634, v620);
										break 'b64;
									}
								} else {
									(v650, v651) = (v634, v620);
									break 'b64;
								}
							}
							'b85: {
								v652 = bic_r(v627, v110);
								v653 = any(&v652);
								if v653 {
									v819 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v650.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v820 = and_r(v652, v819);
									v821 = f32::from_bits(2143289344u32 as u32);
									v822 = bsl_r(v820, splat(v821.to_bits()), v621);
									v823 = bsl_r(v820, splat(v821.to_bits()), v622);
									v824 = orr_r(v619, v820);
									v825 = bic_r(v652, v824);
									v826 = bic_r(v825, v110);
									v827 = any(&v826);
									if v827 {
										v839 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v650, splat((1i64 as i32) as u32)));
										v841 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v618.0[r], v826.0[r]) }]);
										v845 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v826, v839), 8);
										v848 = ((lo::<1, 2>(v845)));
										v849 = R([{ let r = 0usize; vfmaq_f32_bits(v841.0[r], v848.0[r], v823.0[r]) }]);
										v850 = bsl_r(v826, v849, v823);
										v854 = ((lo::<1, 2>(shr64(v845, (32u64 as u32) % 64))));
										v855 = R([{ let r = 0usize; vfmaq_f32_bits(v841.0[r], v854.0[r], v822.0[r]) }]);
										v856 = bsl_r(v826, v855, v822);
										(v830, v831, v832) = (v824, v856, v850);
										break 'b85;
									} else {
										(v830, v831, v832) = (v824, v822, v823);
										break 'b85;
									}
								} else {
									(v830, v831, v832) = (v619, v621, v622);
									break 'b85;
								}
							}
							v833 = bic_r(v627, v830);
							v834 = bic_r(v833, v110);
							v835 = any(&v834);
							if v835 {
								v859 = add_r(v618, splat(1u32 as u32));
								(v617, v618, v619, v620, v621, v622) = (v834, v859, v830, v651, v831, v832);
								continue 'l33;
							} else {
								(v614, v615) = (v832, v831);
								break 'b34;
							}
						} else {
							(v614, v615) = (v622, v621);
							break 'b34;
						}
					} else {
						(v614, v615) = (v622, v621);
						break 'b34;
					}
				}
			} else {
				(v614, v615) = (v439, v438);
				break 'b34;
			}
		}
		if v112 {
			v862 = mul_r(splat(2u32 as u32), v119);
			{ let i = words1(v862); stj_u32(v111, v614, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v867 = add_r(v862, splat(1u32 as u32));
			{ let i = words1(v867); stj_u32(v111, v615, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb9766389e72cb04(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v79: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v93: u32;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v97: u32;
	let mut v102: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: bool;
	let mut v146: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u16;
	let mut v148: u32;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u16;
	let mut v159: u16;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v192: u32;
	let mut v195: u64;
	let mut v196: i32;
	let mut v197: bool;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v217: u64;
	let mut v220: u16;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: u32;
	let mut v235: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v226: i32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v570: u32;
	let mut v259: R<1>;
	let mut v257: R<1>;
	let mut v576: u32;
	let mut v260: f32;
	let mut v261: i16;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v531: R<1>;
	let mut v532: u32;
	let mut v533: u32;
	let mut v534: u32;
	let mut v538: R<1>;
	let mut v525: u32;
	let mut v578: u32;
	let mut v581: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v527: u16;
	let mut v588: u32;
	let mut v586: u32;
	let mut v582: u32;
	let mut v319: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v549: R<2>;
	let mut v552: u32;
	let mut v553: R<1>;
	let mut v546: u32;
	let mut v589: u32;
	let mut v591: bool;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v360: bool;
	let mut v560: bool;
	let mut v599: bool;
	let mut v594: u32;
	let mut v596: u32;
	let mut v597: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v600: bool;
	let mut v325: u32;
	let mut v343: R<2>;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v382: R<1>;
	let mut v612: u64;
	let mut v403: R<1>;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v455: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v475: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v623: u32;
	let mut v393: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v425: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v626: i16;
	let mut v627: u32;
	let mut v628: u32;
	let mut v644: u32;
	let mut v645: u32;
	let mut v410: u32;
	let mut v435: u32;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v630: i32;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v646: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v923: u64;
	let mut v437: u64;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v869: bool;
	let mut v929: u32;
	let mut v927: u32;
	let mut v445: u32;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v676: R<2>;
	let mut v678: R<1>;
	let mut v679: R<2>;
	let mut v682: R<2>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<2>;
	let mut v704: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v657: u32;
	let mut v659: R<1>;
	let mut v660: u32;
	let mut v661: u32;
	let mut v662: u32;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v749: u32;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<2>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v763: R<2>;
	let mut v764: R<1>;
	let mut v768: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v883: R<1>;
	let mut v884: R<2>;
	let mut v872: u32;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v940: R<1>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v730: bool;
	let mut v786: R<2>;
	let mut v776: u32;
	let mut v777: u32;
	let mut v780: i16;
	let mut v892: R<1>;
	let mut v897: bool;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v795: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v798: R<2>;
	let mut v905: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v912: R<1>;
	let mut v810: R<2>;
	let mut v815: bool;
	let mut v823: R<1>;
	let mut v826: R<2>;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: u32;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v840: R<2>;
	let mut v841: R<1>;
	let mut v844: R<2>;
	let mut v849: R<2>;
	let mut v851: R<1>;
	let mut v854: R<2>;
	let mut v855: R<1>;
	let mut v859: R<1>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as u64);
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v40 = R([vdupq_n_u32(0); 1]);
		v41 = (cx.tg as u64).wrapping_add(32);
		v62 = (((v11 as u64)) as *const u32).read_unaligned();
		v64 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v11.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v11.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v76 = (((v11.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0)) {
			v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v83 = (((v32.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v79 >= v83)) {
				return;
			} else {
				v88 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v93 = (((v32.wrapping_add((((v33.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v88 >= v93)) {
					return;
				} else {
					v97 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v102 = (((v32.wrapping_add((((v33.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v97 >= v102)) {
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
	v107 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v108 = iota(cx.lid0);
	v109 = and_r(v108, splat(0xffff));
	if ((v107 >= v62)) {
		return;
	} else {
		'b16: {
			v113 = (v107 as u64);
			v114 = v113.wrapping_mul(28u64);
			v115 = v12.wrapping_add(v114);
			v116 = v15.wrapping_add(v114);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v119 = (((v117 as u16)) as u32);
			if ((v119 != 0u32)) {
				v123 = (((v116.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v123 != 0u32)) {
					v129 = ceq_r(v109, splat(0u32 as u32));
					v130 = any(&v129);
					if v130 {
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b21: {
			v133 = (v119 == 0u32);
			if v133 {
				v146 = 1u32;
				break 'b21;
			} else {
				v142 = (((v116.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = (((v142 as u16)) as u32);
				v146 = v144;
				break 'b21;
			}
		}
		v147 = (v146 as u16);
		v148 = (v147 as u32);
		if ((v148 == 0u32)) {
			v153 = ceq_r(v109, splat(0u32 as u32));
			v154 = any(&v153);
			if v154 {
				(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v157 = (((v115.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v159 = (((v115.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v160 = v107.wrapping_mul(v72);
				v164 = v16.wrapping_add((((v160.wrapping_mul(v68) as u64)).wrapping_mul(32u64)));
				v165 = (v160 as u64);
				v167 = v18.wrapping_add(v165.wrapping_mul(4u64));
				v169 = v23.wrapping_add(v165.wrapping_mul(8u64));
				v170 = v24.wrapping_add(v165);
				v174 = v25.wrapping_add((((v107.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v175 = v165.wrapping_mul(2u64);
				v176 = v26.wrapping_add(v175);
				v177 = v27.wrapping_add(v175);
				v178 = v109;
				v180 = ceq_r(v178, splat(0u32 as u32));
				v181 = any(&v180);
				if v181 {
					'b31: {
						if v133 {
							(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v204 = { let b = bits(&v180); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v41.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v180)] as u32));
					v207 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v180, 8);
					{ let i = words1(iota(0)); stj_u32(v180, v204, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v210 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v180, splat(v148 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v217 = v22.wrapping_add((((v64.wrapping_add(v107).wrapping_mul(v66).wrapping_add(v119) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v180) & 7] as *const u8, (v217 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v192 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v195 = v19.wrapping_add((((v192 as u64)).wrapping_mul(40u64)));
				v196 = (v147 as i32);
				v197 = ((0i64 as i32) < v196);
				if v197 {
					(v220, v221, v222, v223, v224, v225) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v226 = (v220 as i32);
							v229 = and_r(add_r(splat(v226 as u32), v109), splat(0xffff));
							v230 = v229;
							v232 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v230.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r])) }]);
							v233 = any(&v232);
							if v233 {
								'b45: {
									if v133 {
										v259 = splat(1u32 as u32);
										break 'b45;
									} else {
										v257 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v167 as u64))) as *const u32, v229.0[r], v232.0[r]) }]);
										v259 = v257;
										break 'b45;
									}
								}
								'b61: {
									v260 = f32::from_bits(2139095040u32 as u32);
									v261 = ((-1i64 as i32) as i16);
									v262 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v232, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v266 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v268 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v232, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v276 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = cne_r(v259, splat(0u32 as u32));
									v280 = and_r(v232, v279);
									v281 = any(&v280);
									if v281 {
										'b70: {
											if v281 {
												v319 = (v157 as u32);
												if ((0u32 < v319)) {
													(v290, v291, v292) = (0u32, splat(v260.to_bits()), splat((-1i64 as i32) as u32));
													'l76: loop {
														v297 = add64(splat64(v164 as u64), mul64(sx64(mul_r(v230, splat(((v157 as i32)) as u32))), splat64(32u64 as u64)));
														v300 = add64(v297, splat64((((v290 as u64)).wrapping_mul(32u64)) as u64));
														v302 = lda_i16(add64(v300, splat64(6u64 as u64)), v280);
														v305 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v302.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v306 = and_r(v280, v305);
														v307 = bic_r(v280, v306);
														v308 = lda_u32(v300, v307);
														v310 = R([{ let r = 0usize; vfcmpltq_f32_bits(v308.0[r], v291.0[r]) }]);
														v311 = and_r(v307, v310);
														v312 = bsl_r(v311, v308, v291);
														v314 = bsl_r(v311, splat(((v290 as i32)) as u32), v292);
														if v281 {
															v325 = v290.wrapping_add(1u32);
															if v281 {
																if ((v325 < v319)) {
																	(v290, v291, v292) = (v325, v312, v314);
																	continue 'l76;
																} else {
																	(v316, v317) = (v314, v312);
																	break 'b70;
																}
															} else {
																(v316, v317) = (v314, v312);
																break 'b70;
															}
														} else {
															(v316, v317) = (v314, v312);
															break 'b70;
														}
													}
												} else {
													(v316, v317) = (splat((-1i64 as i32) as u32), splat(v260.to_bits()));
													break 'b70;
												}
											} else {
												(v316, v317) = (splat((-1i64 as i32) as u32), splat(v260.to_bits()));
												break 'b70;
											}
										}
										if v281 {
											v334 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v335 = and_r(v280, v334);
											v336 = any(&v335);
											if v336 {
												v343 = add64(splat64(v164 as u64), mul64(sx64(mul_r(v230, splat(((v157 as i32)) as u32))), splat64(32u64 as u64)));
												v347 = add64(v343, mul64(cat_w(v316, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v349 = lda_i16(add64(v347, splat64(4u64 as u64)), v335);
												v350 = bsl_r(v335, v349, splat(v261 as i32 as u32));
												v352 = lda_i16(add64(v347, splat64(6u64 as u64)), v335);
												v353 = bsl_r(v335, v352, splat(v261 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v347, splat64(8u64 as u64))), &v335, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v347, splat64(20u64 as u64))), &v335, 12);
												(v285, v286, v287, v288) = (v316, v350, v317, v353);
												break 'b61;
											} else {
												(v285, v286, v287, v288) = (v316, splat(v261 as i32 as u32), v317, splat(v261 as i32 as u32));
												break 'b61;
											}
										} else {
											(v285, v286, v287, v288) = (v316, splat(v261 as i32 as u32), v317, splat(v261 as i32 as u32));
											break 'b61;
										}
									} else {
										(v285, v286, v287, v288) = (splat((-1i64 as i32) as u32), splat(v261 as i32 as u32), splat(v260.to_bits()), splat(v261 as i32 as u32));
										break 'b61;
									}
								}
								if v233 {
									'b88: {
										v360 = (v76 != 0u32);
										if v360 {
											v364 = bsl_r(v232, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v285.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v360 { u32::MAX } else { 0 }));
											v367 = v364;
											break 'b88;
										} else {
											v367 = splat(if v360 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v368 = v367;
										v369 = and_r(v232, v368);
										v373 = lda_u32(add64(splat64(v14 as u64), mul64(sx64(v286), splat64(4u64 as u64))), v369);
										v376 = and_r(v367, ceq_r(v373, splat(2u32 as u32)));
										v377 = and_r(v232, v376);
										v378 = any(&v377);
										if v378 {
											'b107: {
												if v378 {
													if ((0u32 < v70)) {
														(v384, v385, v386, v387) = (v377, 0u32, splat(0u32 as u32), v40);
														'l112: loop {
															v393 = (((base_on(&v384, (v13.wrapping_add((((v107.wrapping_mul(v70).wrapping_add(v385) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v396 = ceq_r(splat(v393 as u32), v285);
															v397 = and_r(v384, v396);
															v398 = bsl_r(v397, splat(v385 as u32), v386);
															v399 = orr_r(v387, v397);
															v400 = bic_r(v384, v399);
															v401 = any(&v400);
															if v401 {
																v410 = v385.wrapping_add(1u32);
																if v401 {
																	if ((v410 < v70)) {
																		(v384, v385, v386, v387) = (v400, v410, v398, v399);
																		continue 'l112;
																	} else {
																		v403 = v398;
																		break 'b107;
																	}
																} else {
																	v403 = v398;
																	break 'b107;
																}
															} else {
																v403 = v398;
																break 'b107;
															}
														}
													} else {
														v403 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v403 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v378 {
												v419 = { let b = bits(&v377); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v420 = bsl_r(v377, v419, splat(4294967295u32 as u32));
												v425 = mul_r(add_r(mul_r(add_r(splat(v160 as u32), v229), splat(v70 as u32)), v403), splat(16u32 as u32));
												v428 = add64(splat64(v17 as u64), mul64(cat_w(v425, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v429 = mul_r(v420, splat(16u32 as u32));
												v432 = add64(splat64(v20 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v378 {
													v435 = 0u32;
													'l132: loop {
														v437 = ((v435 as u64)).wrapping_mul(4u64);
														v438 = add64(v432, splat64(v437 as u64));
														v440 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v437 as u64))) as *const u32, v425.0[r], v377.0[r]) }]);
														{ let i = words1(v429); stj_u32(v377, v440, |j| ((0u64.wrapping_add((v20 as u64)).wrapping_add((v437 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v378 {
															v445 = v435.wrapping_add(1u32);
															if v378 {
																if ((v445 < 16u32)) {
																	v435 = v445;
																	continue 'l132;
																} else {
																	v382 = v420;
																	break 'b103;
																}
															} else {
																v382 = v420;
																break 'b103;
															}
														} else {
															v382 = v420;
															break 'b103;
														}
													}
												} else {
													v382 = v420;
													break 'b103;
												}
											} else {
												v382 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v382 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v233 {
										v455 = add64(splat64(v195 as u64), mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v229); stj_u32(v232, v287, |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v229); stj_u16(v232, v286, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v229); stj_u16(v232, v288, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v195 as u64)).wrapping_add(8u64), v229, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v232, 12);
										cpy(at(0u64.wrapping_add((v195 as u64)).wrapping_add(20u64), v229, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v232, 12);
										{ let i = words1(v229); stj_u32(v232, v259, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v229); stj_u32(v232, v382, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v469 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v232, 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v261 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v472 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v261 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v475 = add_r(splat(v192 as u32), v229);
										cpy(at(0u64.wrapping_add((v21 as u64)), v475, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v232, 4);
										v481 = ceq_r(v286, splat((-1i64 as i32) as u32));
										v482 = v481;
										v483 = bic_r(v232, v482);
										v484 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v485 = ceq_r(v484, splat((0i64 as i32) as u32));
										v486 = v485;
										v487 = bic_r(v483, v486);
										v488 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v490 = orr_r(v485, ceq_r(v488, splat((0i64 as i32) as u32)));
										v491 = v490;
										v492 = and_r(v483, v491);
										v493 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v494 = ceq_r(v493, splat((0i64 as i32) as u32));
										v495 = v494;
										v496 = bic_r(v492, v495);
										v497 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v501 = orr_r(v481, and_r(v490, orr_r(v494, ceq_r(v497, splat((0i64 as i32) as u32)))));
										v502 = bsl_r(v232, v501, splat(if false { u32::MAX } else { 0 }));
										if ((v226 == (0i64 as i32))) {
											v506 = bsl_r(v232, v259, v221);
											v507 = bsl_r(v232, v501, v222);
											v509 = ceq_r(v502, R([vdupq_n_u32(0); 1]));
											v510 = and_r(v232, v509);
											v511 = any(&v510);
											if v511 {
												v514 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v515 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v516 = { let (_a, _b) = (v514, v515); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
												v518 = bsl_r(v510, v516, v223);
												v519 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v520 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v522 = bsl_r(v510, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v519.0[r]), vreinterpretq_s32_u32(v520.0[r])) }]), v224);
												(v246, v247, v248, v249, v250) = (v502, v506, v507, v518, v522);
												break 'b42;
											} else {
												(v246, v247, v248, v249, v250) = (v502, v506, v507, v223, v224);
												break 'b42;
											}
										} else {
											(v246, v247, v248, v249, v250) = (v502, v221, v222, v223, v224);
											break 'b42;
										}
									} else {
										(v246, v247, v248, v249, v250) = (splat(if false { u32::MAX } else { 0 }), v221, v222, v223, v224);
										break 'b42;
									}
								} else {
									(v246, v247, v248, v249, v250) = (splat(if false { u32::MAX } else { 0 }), v221, v222, v223, v224);
									break 'b42;
								}
							} else {
								(v246, v247, v248, v249, v250) = (splat(if false { u32::MAX } else { 0 }), v221, v222, v223, v224);
								break 'b42;
							}
						}
						'b55: {
							if ((v74 != 0u32)) {
								'b64: {
									v531 = v246;
									v532 = bits(&v531) as u32;
									v533 = (v532.count_ones() as u32);
									v534 = bits(&v531) as u32;
									v538 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v534 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
									if v233 {
										'b73: {
											v541 = and_r(v232, v531);
											v542 = bic_r(v232, v531);
											v543 = any(&v541);
											if v543 {
												v549 = add64(splat64(v170 as u64), cat_w(v229, R([vdupq_n_u32(0); 1])));
												{ let i = words1(v229); stj_u8(v541, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v552 = v225.wrapping_add(0u32);
												v553 = add_r(splat(v552 as u32), v538);
												{ let i = words1(v553); stj_u16(v541, v229, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v560 = any(&v542);
										if v560 {
											{ let i = words1(v229); stj_u8(v542, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v546 = v225.wrapping_add(v533);
								v525 = v546;
								break 'b55;
							} else {
								v525 = v225;
								break 'b55;
							}
						}
						v527 = (v226.wrapping_add((8i64 as i32)) as u16);
						if ((((v527 as i32)) < v196)) {
							(v220, v221, v222, v223, v224, v225) = (v527, v247, v248, v249, v250, v525);
							continue 'l34;
						} else {
							(v235, v236, v237, v238, v239) = (v525, v248, v247, v249, v250);
							break 'b35;
						}
					}
				} else {
					(v235, v236, v237, v238, v239) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v74 == 0u32)) {
				return;
			} else {
				'b48: {
					v570 = v148.wrapping_sub(v235);
					if ((v570 == 0u32)) {
						v576 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v570 > v235)) {
								v578 = v570.wrapping_sub(v235);
								v581 = v578;
								break 'b58;
							} else {
								v581 = 0u32;
								break 'b58;
							}
						}
						v582 = v148.wrapping_add(v581);
						v576 = v582;
						break 'b48;
					}
				}
				'b67: {
					if v133 {
						v588 = 0u32;
						break 'b67;
					} else {
						v586 = (((v116.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v588 = v586;
						break 'b67;
					}
				}
				'b83: {
					v589 = v588.wrapping_add(v148);
					v591 = (v576 > ((v159 as u32)));
					if v591 {
						v599 = v591;
						break 'b83;
					} else {
						v594 = v589.wrapping_add(v576);
						v596 = (((v115.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v597 = (v594 > v596);
						v599 = v597;
						break 'b83;
					}
				}
				v600 = v599;
				if v600 {
					if v181 {
						(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v181 {
							v612 = v174.wrapping_add(0u64);
							(((v174.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v612 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v570 > 0u32)) {
							'b127: {
								if v197 {
									(v626, v627, v628) = ((0i64 as i16), 0u32, 0u32);
									'l126: loop {
										'b144: {
											v630 = (((v626 as u16)) as i32);
											v635 = and_r(R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v630 as u32), v109), splat(0xffff)).0[r])))) }]), splat(0xffff));
											v636 = cat_w(v635, R([vdupq_n_u32(0); 1]));
											v638 = add64(splat64(v169 as u64), mul64(v636, splat64(8u64 as u64)));
											v639 = v635;
											v641 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r])) }]);
											v642 = any(&v641);
											if v642 {
												if ((v630 == (0i64 as i32))) {
													'b163: {
														v669 = bsl_r(v641, v236, splat(if true { u32::MAX } else { 0 }));
														v670 = v669;
														v671 = and_r(v641, v670);
														v672 = bic_r(v641, v670);
														v673 = any(&v671);
														if v673 {
															{ let i = words1(v635); stj_u32(v671, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v635); stj_u32(v671, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v721 = bsl_r(v672, v237, splat((0i64 as i32) as u32));
													v722 = bsl_r(v672, v238, splat(0u32 as u32));
													v723 = bsl_r(v672, v239, splat(if false { u32::MAX } else { 0 }));
													(v653, v654, v655, v656) = (v722, v669, v723, v721);
													break 'b144;
												} else {
													'b164: {
														v676 = add64(splat64(v195 as u64), mul64(v636, splat64(40u64 as u64)));
														v678 = ld_i16((0u64.wrapping_add((v195 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v641, v635), 40);
														v679 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v195 as u64)).wrapping_add(8u64), v635, 40), &v641, 12);
														v682 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v195 as u64)).wrapping_add(20u64), v635, 40), &v641, 12);
														v686 = ceq_r(v678, splat((-1i64 as i32) as u32));
														v687 = v686;
														v688 = bic_r(v641, v687);
														v689 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v690 = ceq_r(v689, splat((0i64 as i32) as u32));
														v691 = v690;
														v692 = bic_r(v688, v691);
														v693 = fla((fp as u64).wrapping_add(33028), 12);
														v694 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v696 = orr_r(v690, ceq_r(v694, splat((0i64 as i32) as u32)));
														v697 = v696;
														v698 = and_r(v688, v697);
														v699 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v700 = ceq_r(v699, splat((0i64 as i32) as u32));
														v701 = v700;
														v702 = bic_r(v698, v701);
														v703 = fla((fp as u64).wrapping_add(33540), 12);
														v704 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v709 = bsl_r(v641, orr_r(v686, and_r(v696, orr_r(v700, ceq_r(v704, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v710 = v709;
														v711 = and_r(v641, v710);
														v712 = bic_r(v641, v710);
														v713 = any(&v711);
														if v713 {
															{ let i = words1(v635); stj_u32(v711, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v635); stj_u32(v711, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v730 = any(&v712);
													if v730 {
														v733 = ld_u32((0u64.wrapping_add((v195 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v712, v635), 40);
														v735 = bsl_r(v712, v733, splat((0i64 as i32) as u32));
														v736 = fla((fp as u64).wrapping_add(33032), 12);
														v737 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v738 = fla((fp as u64).wrapping_add(33544), 12);
														v739 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v740 = { let (_a, _b) = (v737, v739); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
														v742 = bsl_r(v712, v740, splat(0u32 as u32));
														v743 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v744 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v746 = bsl_r(v712, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v743.0[r]), vreinterpretq_s32_u32(v744.0[r])) }]), splat(if false { u32::MAX } else { 0 }));
														(v653, v654, v655, v656) = (v742, v709, v746, v735);
														break 'b144;
													} else {
														(v653, v654, v655, v656) = (splat(0u32 as u32), v709, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b144;
													}
												}
											} else {
												(v653, v654, v655, v656) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b144;
											}
										}
										'b167: {
											v657 = { let mut _a = v653.0[0]; for _r in 1..1 { _a = vaddq_u32(_a, v653.0[_r]); } vaddvq_u32(_a) };
											v659 = ceq_r(v654, R([vdupq_n_u32(0); 1]));
											v660 = bits(&v659) as u32;
											v661 = (v660.count_ones() as u32);
											v662 = bits(&v659) as u32;
											v666 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v662 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
											v667 = any(&v659);
											if v667 {
												'b173: {
													v749 = v627.wrapping_add(0u32);
													v750 = add_r(splat(v749 as u32), v666);
													v752 = clt_r(v750, splat(v235 as u32));
													v753 = and_r(v659, v752);
													v754 = bic_r(v659, v752);
													v756 = mul64(cat_w(v750, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v758 = ld_u16(base_on(&v753, 0u64.wrapping_add((v31 as u64))), ix_on(v753, v750), 2);
													v759 = v758;
													v762 = bsl_r(v754, add_r(splat(v148 as u32), sub_r(v750, splat(v235 as u32))), v759);
													v763 = add64(splat64(v176 as u64), v756);
													v764 = and_r(v762, splat(0xffff));
													{ let i = words1(v750); stj_u16(v659, v764, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v750); stj_u16(v659, v635, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v768 = add_r(splat(1u32 as u32), v750);
													v770 = clt_r(v768, splat(255u32 as u32));
													v771 = and_r(v659, v770);
													v772 = bic_r(v659, v770);
													v773 = any(&v771);
													if v773 {
														v786 = add64(splat64(v170 as u64), cat_w(v762, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v762); stj_u8(v771, and_r(v768, splat(0xff)), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v768); stj_u16(v771, v764, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v795 = any(&v772);
													if v795 {
														v798 = add64(splat64(v170 as u64), cat_w(v762, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v762); stj_u8(v772, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v804 = ceq_r(v655, R([vdupq_n_u32(0); 1]));
													v805 = and_r(v659, v804);
													v806 = bic_r(v659, v804);
													v807 = any(&v805);
													if v807 {
														{ let i = words1(v635); stj_u32(v805, v639, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v810 = add64(v638, splat64(4u64 as u64));
														{ let i = words1(v635); stj_u32(v805, v762, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v815 = any(&v806);
													if v815 {
														{ let i = words1(v635); stj_u32(v806, v762, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v635); stj_u32(v806, v639, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v823 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v659, v635), 8);
												v826 = add64(splat64(v167 as u64), mul64(sx64(v823), splat64(4u64 as u64)));
												v827 = v656;
												v829 = ceq_r(v827, splat(0u32 as u32));
												v830 = bic_r(v659, v829);
												v831 = ((-1i64 as i32) as u32);
												v832 = R([{ let r = 0usize; vclzq_u32(v827.0[r]) }]);
												v835 = bsl_r(v830, sub_r(splat(31u32 as u32), v832), splat(v831 as u32));
												sta_u32(v826, v659, add_r(v827, R([{ let r = 0usize; vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31)))) }])));
												v840 = add64(v638, splat64(4u64 as u64));
												v841 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												v844 = add64(splat64(v167 as u64), mul64(sx64(v841), splat64(4u64 as u64)));
												sta_u32(v844, v659, add_r(v827, R([{ let r = 0usize; vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31)))) }])));
												v849 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v659, 4);
												v851 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v659, v635), 8);
												{ let i = words1(iota(0)); stj_u16(v659, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v851.0[r])))) }]), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v854 = fla((fp as u64).wrapping_add(35586), 4);
												v855 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												{ let i = words1(iota(0)); stj_u16(v659, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v855.0[r])))) }]), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v859 = add_r(splat(v192 as u32), v635);
												cpy(at(0u64.wrapping_add((v21 as u64)), v859, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v659, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v776 = v628.wrapping_add(v657);
										v777 = v627.wrapping_add(v661);
										v780 = (((v630.wrapping_add((8i64 as i32)) as u16)) as i16);
										if ((((((v780 as u16)) as i32)) < v196)) {
											(v626, v627, v628) = (v780, v777, v776);
											continue 'l126;
										} else {
											(v644, v645) = (v777, v776);
											break 'b127;
										}
									}
								} else {
									(v644, v645) = (0u32, 0u32);
									break 'b127;
								}
							}
							v646 = add_r(splat(v644 as u32), v178);
							(v867, v868) = (v10, v646);
							'l135: loop {
								'b158: {
									v869 = any(&v867);
									if v869 {
										v875 = clt_r(v868, splat(v235 as u32));
										v876 = and_r(v867, v875);
										v877 = any(&v876);
										if v877 {
											v883 = ld_u16((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v876, v868), 2);
											v884 = cat_w(v883, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v883); stj_u8(v876, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words1(v883); stj_u32(v876, splat(0u32 as u32), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v877 {
												v892 = add_r(v868, splat(8u32 as u32));
												(v867, v868) = (v876, v892);
												continue 'l135;
											} else {
												break 'b158;
											}
										} else {
											break 'b158;
										}
									} else {
										break 'b158;
									}
								}
								v872 = 255u32.min(v576.checked_div(2u32).unwrap_or(0));
								(v895, v896) = (v10, v646);
								'l170: loop {
									v897 = any(&v895);
									if v897 {
										v900 = clt_r(v896, splat(v872 as u32));
										v901 = and_r(v895, v900);
										v902 = any(&v901);
										if v902 {
											v905 = add_r(v896, splat(1u32 as u32));
											{ let i = words1(v905); stj_u16(v901, splat(0u16 as u32), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v902 {
												v912 = add_r(v896, splat(8u32 as u32));
												(v895, v896) = (v901, v912);
												continue 'l170;
											} else {
												v623 = v645;
												break 'b119;
											}
										} else {
											v623 = v645;
											break 'b119;
										}
									} else {
										v623 = v645;
										break 'b119;
									}
								}
							}
						} else {
							v623 = 0u32;
							break 'b119;
						}
					}
					if v181 {
						'b147: {
							(((v116.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v148);
							(((v116.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v576);
							(((v116.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v623);
							(((v116.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v192);
							v923 = v116.wrapping_add(12u64);
							if v133 {
								v929 = 0u32;
								break 'b147;
							} else {
								v927 = (((v923 as u64)) as *const u32).read_unaligned();
								v929 = v927;
								break 'b147;
							}
						}
						(((v923 as u64)) as *mut u32).write_unaligned(v929.wrapping_add(v148));
						(((v116 as u64)) as *mut u32).write_unaligned(v119.wrapping_add(1u32));
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v570);
						if ((v576 > 0u32)) {
							{ let b = bits(&v180); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words1(splat(v576 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words1(splat(v148 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words1(splat(v570 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							return;
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icea73a16a0ad91f1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i7ddc48243b43d946(cx, k, st),
		1 => i90863fa63cb64998(cx, k, st),
		_ => 4294967295,
	}
}

