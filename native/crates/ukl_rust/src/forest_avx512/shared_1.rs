//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05ed2143155c30f1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v62: R<1>;
	let mut v149: u16;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v160: u64;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(80) as *const u32).read_unaligned();
	v75 = (st.add(96) as *const u32).read_unaligned();
	v110 = (st.add(112) as *const u32).read_unaligned();
	v116 = (st.add(128) as *const u32).read_unaligned();
	v117 = (st.add(144) as *const u64).read_unaligned();
	v129 = (st.add(160) as *const u64).read_unaligned();
	v132 = (st.add(176) as *const u64).read_unaligned();
	v136 = (st.add(192) as *const u64).read_unaligned();
	v138 = (st.add(208) as *const u64).read_unaligned();
	v140 = (st.add(224) as *const R<1>).read_unaligned();
	v142 = (st.add(288) as *const R<1>).read_unaligned();
	v145 = (st.add(352) as *const u32).read_unaligned();
	'b3: {
		v149 = (((v138.wrapping_add((((v145 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
		v150 = (v149 as u32);
		v152 = ceq_r(v62, splat(0u32 as u32));
		v153 = and_r(v0, v152);
		v154 = any(&v153);
		if v154 {
			v160 = v132.wrapping_add((((v149 as u64)).wrapping_mul(12u64)));
			core::ptr::copy((v117 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v167 = v136.wrapping_add((((v150.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
		v168 = clt_r(v62, splat(v116 as u32));
		v169 = v168;
		v170 = and_r(v0, v169);
		v173 = add64(splat64(v167 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v174 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v167 as u64))) as *const u32, v140.0[r], v170.0[r])));
		v177 = and_r(v168, cne_r(and_r(v174, v142), splat(0u32 as u32)));
		v178 = v177;
		v179 = and_r(v0, v178);
		v180 = any(&v179);
		if v180 {
			v183 = add_r(splat(v150.wrapping_mul(v116) as u32), v62);
			cpy(at(0u64.wrapping_add((v129 as u64)), v183, 12), [(v117 as u64); 16], &v179, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v0);
	(st.add(80) as *mut u32).write_unaligned(v31);
	(st.add(96) as *mut u32).write_unaligned(v75);
	(st.add(112) as *mut u32).write_unaligned(v110);
	(st.add(128) as *mut u32).write_unaligned(v116);
	(st.add(144) as *mut u64).write_unaligned(v117);
	(st.add(160) as *mut u64).write_unaligned(v129);
	(st.add(176) as *mut u64).write_unaligned(v132);
	(st.add(192) as *mut u64).write_unaligned(v136);
	(st.add(208) as *mut u64).write_unaligned(v138);
	(st.add(224) as *mut R<1>).write_unaligned(v140);
	(st.add(288) as *mut R<1>).write_unaligned(v142);
	(st.add(352) as *mut u32).write_unaligned(v145);
	(st.add(368) as *mut R<2>).write_unaligned(v173);
	(st.add(496) as *mut R<1>).write_unaligned(v177);
	return 2;
}

/// `initBatchTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i071d4e01cab9be08(cx: Cx) {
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v106.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v119.0[r]); } }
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
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v145 as u64) as *mut u8, 12); }
				v148 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v148 as u64) as *mut u8, 12); }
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
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v167 as u64) as *mut u8, 28); }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v275.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v197.0[r]); } }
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
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v222 as u64) as *mut u8, 12); }
				v225 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v225 as u64) as *mut u8, 12); }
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
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v244 as u64) as *mut u8, 28); }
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

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a688b5862f988e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u16, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: i32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let w0 = words1(splat(v17 as u32)); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r])));
			v38 = v23;
			v40 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r])));
			v58 = v23;
			v60 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r])));
			v75 = v26;
			v76 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `numericBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b9e98f833494d16(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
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
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v70: R<1>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v81: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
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
			v55 = cat_w(v49, R([vdupq_n_u32(0); 1]));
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
								v96 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1))));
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
		{ let v: R<1> = v70; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v52.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `initBatchTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c250d35f1a01fbc(cx: Cx, k: R<1>) {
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
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v141: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: u64;
	let mut v173: u64;
	let mut v184: u64;
	'b5: {
		v1 = k;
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
		'b14: {
			v76 = fla((fp as u64).wrapping_add(14848), 12);
			zrob((fp as u64).wrapping_add(14848), &v1, 12);
			zro(at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v80 = fla((fp as u64).wrapping_add(14852), 12);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v82 = fla((fp as u64).wrapping_add(14856), 12);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v84 = (v72 as u64);
			v85 = v84.wrapping_mul(28u64);
			v88 = (((v3.wrapping_add(v85).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v90 = clt_r(v71, splat(v88 as u32));
			v91 = and_r(v1, v90);
			v92 = any(&v91);
			if v92 {
				v96 = add_r(splat(v72.wrapping_mul(v34).wrapping_mul(v32) as u32), v71);
				cpy(at(0u64.wrapping_add((v5 as u64)), v96, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v91, 12);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b17: {
			v105 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
			v106 = and_r(v1, v105);
			v107 = any(&v106);
			if v107 {
				v110 = v72.wrapping_mul(v34).wrapping_mul(v36);
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v106.0[r]); } }
				break 'b17;
			} else {
				break 'b17;
			}
		}
		'b20: {
			v119 = clt_r(v71, splat(v38 as u32));
			v120 = and_r(v1, v119);
			v121 = any(&v120);
			if v121 {
				v123 = v72.wrapping_mul(v38);
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v123 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v120.0[r]); } }
				break 'b20;
			} else {
				break 'b20;
			}
		}
		v132 = ceq_r(v71, splat(0u32 as u32));
		v133 = and_r(v1, v132);
		v134 = any(&v133);
		if v134 {
			'b25: {
				if ((v40 != 0u32)) {
					v143 = v76;
					break 'b25;
				} else {
					v141 = v4.wrapping_add(v84.wrapping_mul(12u64));
					v143 = splat64(v141 as u64);
					break 'b25;
				}
			}
			v147 = v6.wrapping_add((((v72.wrapping_mul(v34) as u64)).wrapping_mul(12u64)));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v147 as u64) as *mut u8, 12); }
			v150 = v11.wrapping_add(v84.wrapping_mul(12u64));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v150 as u64) as *mut u8, 12); }
			(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
			v155 = fla((fp as u64).wrapping_add(16128), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v157 = fla((fp as u64).wrapping_add(16132), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v159 = fla((fp as u64).wrapping_add(16136), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v161 = fla((fp as u64).wrapping_add(16140), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v163 = fla((fp as u64).wrapping_add(16144), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v165 = fla((fp as u64).wrapping_add(16148), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v167 = fla((fp as u64).wrapping_add(16152), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v169 = v10.wrapping_add(v85);
			{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v169 as u64) as *mut u8, 28); }
			if ((v72 == 0u32)) {
				v173 = v12.wrapping_add(0u64);
				(((v173 as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
				if ((v30 == 0u32)) {
					v184 = v13.wrapping_add(0u64);
					(((v184 as u64)) as *mut u32).write_unaligned(0u32);
					(((v184.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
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

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0de98c9c125e2dc6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i74264c262f59a108(cx, k, st),
		1 => i2d42498328b07eff(cx, k, st),
		_ => 4294967295,
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1094f3291123d601(cx: Cx, k: R<1>) {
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
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v39: i32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u32;
	let mut v54: u32;
	let mut v59: u32;
	let mut v64: u32;
	let mut v78: R<1>;
	let mut v68: u32;
	let mut v73: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v112: u16;
	let mut v114: u16;
	let mut v115: u32;
	let mut v117: u32;
	let mut v121: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v146: u64;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v167: u32;
	let mut v176: bool;
	let mut v161: bool;
	let mut v447: u32;
	let mut v180: u32;
	let mut v181: u32;
	let mut v198: u32;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: bool;
	let mut v204: R<1>;
	let mut v228: R<1>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u16;
	let mut v232: i32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<1>;
	let mut v440: u64;
	let mut v444: R<1>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v321: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v334: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: u32;
	let mut v362: u32;
	let mut v364: u32;
	let mut v348: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v420: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v399: R<1>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	'b5: {
		v1 = k;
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
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v39 = 0i32;
		v41 = (((v2 as u64)) as *const u32).read_unaligned();
		v43 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v48 = (v18 != 0);
		if v48 {
			v50 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v54 = (((v18.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v50 >= v54)) {
				return;
			} else {
				v59 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v64 = (((v18.wrapping_add((((v19.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v59 >= v64)) {
					return;
				} else {
					v68 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v73 = (((v18.wrapping_add((((v19.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v68 >= v73)) {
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
		v78 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v48 {
			v83 = (((v18.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v85 = v83.wrapping_mul(v84);
			v89 = v85;
			break 'b12;
		} else {
			v87 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v89 = v87;
			break 'b12;
		}
	}
	v90 = iota(cx.lid0);
	v91 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	v92 = and_r(v90, splat(0xffff));
	if ((v91 >= v41)) {
		return;
	} else {
		v96 = (v91 as u64);
		v97 = v96.wrapping_mul(28u64);
		v98 = v4.wrapping_add(v97);
		v100 = (((v98.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v100 != 0u32)) {
			return;
		} else {
			v105 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v105 == 0u32)) {
				return;
			} else {
				v109 = v3.wrapping_add(v97);
				v110 = (((v98 as u64)) as *const u32).read_unaligned();
				v112 = (v110.wrapping_sub(1u32) as u16);
				v114 = (((v109.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v115 = (v114 as u32);
				v117 = v43.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v121 = v5.wrapping_add((((v91.wrapping_mul(v43) as u64)).wrapping_mul(2u64)));
				v125 = v6.wrapping_add((((v91.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
				v127 = v7.wrapping_add(v96.wrapping_mul(4u64));
				v131 = v8.wrapping_add((((v91.wrapping_mul(v117) as u64)).wrapping_mul(16u64)));
				v133 = (v91.wrapping_mul(v45) as u64);
				v134 = v9.wrapping_add(v133);
				v136 = (((v98.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v139 = v10.wrapping_add((((v136 as u64)).wrapping_mul(40u64)));
				v141 = v12.wrapping_add(v133.wrapping_mul(8u64));
				v146 = v17.wrapping_add((((v115.wrapping_mul(v43).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v148 = { let v = words1(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-4))))); let l = words1(splat(0u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v149 = v89.checked_div(16u32).unwrap_or(0);
				v151 = v43.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v152 = (words1(v148)[first(&v1) & 15] as u32);
				if ((v152 < v151)) {
					v155 = v152;
					'l21: loop {
						'b27: {
							'b26: {
								v157 = (((v112 as u32)) != 0u32);
								if v157 {
									v167 = (((v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v167.wrapping_shr(((v155 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							}
							v176 = any(&v1);
							if v176 {
								'b37: {
									if v176 {
										(v180, v181) = (0u32, 0u32);
										'l36: loop {
											'b44: {
												v183 = v155.wrapping_mul(32u32).wrapping_add(v180);
												v184 = v92;
												v185 = add_r(splat(v183 as u32), v184);
												v186 = clt_r(v185, splat(v43 as u32));
												v187 = v186;
												v188 = and_r(v1, v187);
												v189 = bic_r(v1, v187);
												v192 = add64(splat64(v121 as u64), mul64(cat_w(v185, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
												v193 = ld_i16(base_on(&v188, 0u64.wrapping_add((v121 as u64))), ix_on(v188, v185), 2);
												v196 = and_r(bsl_r(v189, splat(0u32 as u32), v193), splat(0xffff));
												if v157 {
													v204 = v196;
													v228 = v204;
													break 'b44;
												} else {
													v206 = mul_r(splat(2u32 as u32), v185);
													v210 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v206.0[r], v188.0[r])));
													v212 = and_r(v186, ({ let w0 = words1(v210); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v213 = v212;
													v214 = and_r(v1, v213);
													v215 = add_r(v206, splat(1u32 as u32));
													v219 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v215.0[r], v214.0[r])));
													v222 = and_r(v212, ({ let w0 = words1(v219); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v223 = bic_r(v1, v222);
													v226 = bsl_r(v223, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
													v228 = v226;
													break 'b44;
												}
											}
											'b52: {
												v229 = and_r(v228, splat(0xffff));
												v230 = v229;
												v231 = ((-1i64 as i32) as u16);
												v232 = (v231 as i32);
												v235 = and_r(v186, cne_r(v230, splat(v232 as u32)));
												v236 = and_r(v1, v235);
												v237 = any(&v236);
												if v237 {
													v241 = add64(splat64(v141 as u64), mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
													v242 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v236, v229), 8);
													v243 = ceq_r(v242, splat((-1i64 as i32) as u32));
													v244 = v243;
													v245 = bic_r(v236, v244);
													v246 = add64(v241, splat64(4u64 as u64));
													v247 = ld_u32(base_on(&v245, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v245, v229), 8);
													v250 = orr_r(v243, ceq_r(v247, splat((-1i64 as i32) as u32)));
													v251 = and_r(v236, v250);
													v252 = bic_r(v236, v250);
													v253 = bsl_r(v251, splat(v231 as u32), v229);
													v254 = any(&v252);
													if v254 {
														'b59: {
															v272 = add64(splat64(v139 as u64), mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
															v274 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v252, v253), 40);
															v276 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v252, v253), 40);
															v277 = and_r(v276, splat(0xffff));
															v279 = mul64(sx64(v274), splat64(4u64 as u64));
															v281 = lda_u32(add64(splat64(v16 as u64), v279), v252);
															v283 = lda_u32(add64(splat64(v14 as u64), v279), v252);
															v286 = add64(splat64(v13 as u64), mul64(cat_w(v283, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v288 = lda_u32(add64(splat64(v15 as u64), v279), v252);
															v290 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(31232), v252, v286, and_r(v288, splat(0xffff)), v185);
															v292 = ceq_r(v281, splat(1u32 as u32));
															v293 = bic_r(v252, v292);
															v294 = v290;
															v295 = v277;
															v297 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v294.0[r]), vreinterpretq_s32_u32(v295.0[r])))), splat(1));
															v298 = any(&v293);
															if v298 {
																'b61: {
																	v302 = ceq_r(v281, splat(2u32 as u32));
																	v303 = and_r(v293, v302);
																	v304 = bic_r(v293, v302);
																	v305 = any(&v303);
																	if v305 {
																		v321 = ld_u32((0u64.wrapping_add((v139 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v303, v253), 40);
																		v325 = add64(splat64(v11 as u64), mul64(cat_w(mul_r(v321, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v326 = v290;
																		v327 = clt_r(v326, splat(512u32 as u32));
																		v328 = v327;
																		v329 = and_r(v303, v328);
																		v334 = lda_u32(add64(v325, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v326.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v329);
																		v341 = and_r(ceq_r(and_r(v327, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v334.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v326, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																		v344 = v341;
																		break 'b61;
																	} else {
																		v344 = splat(v39 as u32);
																		break 'b61;
																	}
																}
																v348 = bsl_r(v293, bsl_r(v304, and_r(cne_r(v294, v295), splat(1)), v344), v297);
																v308 = v348;
																break 'b59;
															} else {
																v308 = v297;
																break 'b59;
															}
														}
														v311 = cne_r(and_r(v308, splat(0xffff)), R([vdupq_n_u32(0); 1]));
														v312 = and_r(v252, v311);
														v313 = bic_r(v252, v311);
														v314 = ld_u32(base_on(&v312, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v312, v229), 8);
														v315 = ld_u32(base_on(&v313, 0u64.wrapping_add((v141 as u64))), ix_on(v313, v229), 8);
														v318 = bsl_r(v252, and_r(bsl_r(v313, v315, v314), splat(0xffff)), v253);
														v257 = v318;
														break 'b52;
													} else {
														v257 = v253;
														break 'b52;
													}
												} else {
													v257 = v229;
													break 'b52;
												}
											}
											'b60: {
												v258 = v257;
												v260 = and_r(v186, cne_r(v258, v230));
												v261 = cne_r(v258, splat(v232 as u32));
												v262 = and_r(v260, v261);
												v266 = and_r(v186, cne_r(v258, v196));
												v267 = and_r(v1, v266);
												v268 = any(&v267);
												if v268 {
													{ let i = words1(v185); stj_u16(v267, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v257.0[r])))))), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											'b66: {
												v355 = and_r(v186, v261);
												v356 = and_r(v1, v355);
												v357 = bits(&v356) as u32;
												v358 = (v181 | v357);
												v359 = v262;
												v360 = and_r(v1, v359);
												v361 = bits(&v360) as u32;
												v362 = (v361.count_ones() as u32);
												v364 = (((v362 as u16)) as u32);
												if ((v364 != 0u32)) {
													'b67: {
														v368 = ceq_r(v184, splat(0u32 as u32));
														v369 = and_r(v1, v368);
														v370 = any(&v369);
														if v370 {
															v373 = { let b = bits(&v369); let x = (v364 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v374 = bsl_r(v369, v373, splat(0u32 as u32));
															v377 = v374;
															break 'b67;
														} else {
															v377 = splat(0u32 as u32);
															break 'b67;
														}
													}
													v378 = { let v = words1(v377); let l = words1(splat(0u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v382 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v361 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v184.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v383 = and_r(v382, splat(0xffff));
													v384 = any(&v360);
													if v384 {
														v388 = ld_u8((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v360, v257), 1);
														v389 = v388;
														v390 = fla((fp as u64).wrapping_add(26368), 16);
														zrob((fp as u64).wrapping_add(26368), &v360, 16);
														{ let i = words1(iota(0)); stj_u32(v360, v185, |j| (((fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v393 = fla((fp as u64).wrapping_add(26372), 16);
														{ let i = words1(iota(0)); stj_u16(v360, v257, |j| (((fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v395 = fla((fp as u64).wrapping_add(26374), 16);
														{ let i = words1(iota(0)); stj_u16(v360, v389, |j| (((fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v397 = fla((fp as u64).wrapping_add(26376), 16);
														zro(at((fp as u64).wrapping_add(26376), iota(0), 16), &v360, 8);
														v399 = mul_r(splat(2u32 as u32), v185);
														v403 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v399.0[r], v360.0[r])));
														{ let i = words1(iota(0)); stj_u32(v360, v403, |j| (((fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v405 = fla((fp as u64).wrapping_add(26380), 16);
														v406 = add_r(v399, splat(1u32 as u32));
														v410 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v406.0[r], v360.0[r])));
														{ let i = words1(iota(0)); stj_u32(v360, v410, |j| (((fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v413 = add_r(v378, v383);
														cpy(at(0u64.wrapping_add((v131 as u64)), v413, 16), at((fp as u64).wrapping_add(26368), iota(0), 16), &v360, 16);
														break 'b66;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											if v176 {
												v420 = v180.wrapping_add(16u32);
												if v176 {
													if ((v420 < 32u32)) {
														(v180, v181) = (v420, v358);
														continue 'l36;
													} else {
														v198 = v358;
														break 'b37;
													}
												} else {
													v198 = v358;
													break 'b37;
												}
											} else {
												v198 = v358;
												break 'b37;
											}
										}
									} else {
										v198 = 0u32;
										break 'b37;
									}
								}
								'b45: {
									v199 = (v198 == 0u32);
									if v199 {
										v429 = ceq_r(v92, splat(0u32 as u32));
										v432 = v429;
										break 'b45;
									} else {
										v432 = splat(if v199 { u32::MAX } else { 0 });
										break 'b45;
									}
								}
								v433 = v432;
								v434 = and_r(v1, v433);
								v435 = any(&v434);
								if v435 {
									v440 = v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
									{ let b = bits(&v434); let xs = words1(splat(((!1u32.wrapping_shl(((v155 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v440 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
									break 'b27;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v161 = any(&v1);
						if v161 {
							v447 = v155.wrapping_add(v149);
							if v161 {
								if ((v447 < v151)) {
									v155 = v447;
									continue 'l21;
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
				} else {
					return;
				}
			}
		}
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11b1e950c6892525(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<1>;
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
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v95: u32;
	let mut v100: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v121: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: bool;
	let mut v145: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u16;
	let mut v147: u32;
	let mut v152: R<1>;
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
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v199: i32;
	let mut v200: bool;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v220: u64;
	let mut v223: u16;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v239: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v229: i32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v603: u32;
	let mut v263: R<1>;
	let mut v261: R<1>;
	let mut v255: bool;
	let mut v609: u32;
	let mut v264: R<2>;
	let mut v265: f32;
	let mut v267: i16;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v549: u32;
	let mut v611: u32;
	let mut v614: u32;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v554: R<2>;
	let mut v555: u32;
	let mut v557: u32;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: u32;
	let mut v621: u32;
	let mut v619: u32;
	let mut v615: u32;
	let mut v327: u32;
	let mut v325: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v593: u16;
	let mut v622: u32;
	let mut v624: bool;
	let mut v295: u32;
	let mut v296: R<1>;
	let mut v368: bool;
	let mut v574: R<2>;
	let mut v577: u32;
	let mut v578: R<1>;
	let mut v571: u32;
	let mut v632: bool;
	let mut v627: u32;
	let mut v629: u32;
	let mut v630: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v585: bool;
	let mut v633: bool;
	let mut v333: u32;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v388: R<2>;
	let mut v392: R<1>;
	let mut v645: u64;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v416: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v496: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v656: u32;
	let mut v397: u32;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v404: u32;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v444: R<1>;
	let mut v447: R<2>;
	let mut v448: R<1>;
	let mut v451: R<2>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v659: u16;
	let mut v660: u32;
	let mut v661: u32;
	let mut v677: u32;
	let mut v678: u32;
	let mut v425: R<1>;
	let mut v454: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v662: i32;
	let mut v667: R<1>;
	let mut v668: R<2>;
	let mut v670: R<2>;
	let mut v671: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v910: R<1>;
	let mut v971: u64;
	let mut v430: R<1>;
	let mut v431: u32;
	let mut v456: u64;
	let mut v457: R<2>;
	let mut v459: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v911: bool;
	let mut v977: u32;
	let mut v975: u32;
	let mut v464: u32;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: bool;
	let mut v716: R<2>;
	let mut v718: R<2>;
	let mut v720: R<1>;
	let mut v721: R<2>;
	let mut v724: R<2>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v736: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<2>;
	let mut v746: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v692: u32;
	let mut v693: i32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: u32;
	let mut v698: R<2>;
	let mut v699: u32;
	let mut v701: u32;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: u32;
	let mut v708: bool;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: bool;
	let mut v789: u32;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v796: R<2>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v802: R<1>;
	let mut v803: R<2>;
	let mut v804: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v924: R<1>;
	let mut v928: R<1>;
	let mut v929: R<2>;
	let mut v914: u32;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v992: R<1>;
	let mut v994: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v771: bool;
	let mut v822: R<2>;
	let mut v817: u32;
	let mut v818: u32;
	let mut v819: bool;
	let mut v937: R<1>;
	let mut v944: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<2>;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v831: bool;
	let mut v901: u16;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v834: R<2>;
	let mut v953: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v960: R<1>;
	let mut v846: R<2>;
	let mut v851: bool;
	let mut v859: R<1>;
	let mut v862: R<2>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: u32;
	let mut v867: R<1>;
	let mut v870: R<1>;
	let mut v875: R<2>;
	let mut v876: R<1>;
	let mut v879: R<2>;
	let mut v884: R<2>;
	let mut v886: R<1>;
	let mut v889: R<2>;
	let mut v890: R<1>;
	let mut v894: R<1>;
	'b5: {
		v7 = k;
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v37 = R([vdupq_n_u32(0); 1]);
		v38 = (cx.tg as u64).wrapping_add(32);
		v60 = (((v8 as u64)) as *const u32).read_unaligned();
		v62 = (((v8.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v8.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v8.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v8.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v8.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v77 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v81 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v77 >= v81)) {
				return;
			} else {
				v86 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v91 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v86 >= v91)) {
					return;
				} else {
					v95 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v100 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v107 = and_r(v106, splat(0xffff));
	if ((v105 >= v60)) {
		return;
	} else {
		'b16: {
			v111 = (v105 as u64);
			v112 = v111.wrapping_mul(28u64);
			v113 = v9.wrapping_add(v112);
			v114 = v12.wrapping_add(v112);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v117 = (((v115 as u16)) as u32);
			if ((v117 != 0u32)) {
				v121 = (((v114.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v121 != 0u32)) {
					v127 = ceq_r(v107, splat(0u32 as u32));
					v128 = and_r(v7, v127);
					v129 = any(&v128);
					if v129 {
						(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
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
			v132 = (v117 == 0u32);
			if v132 {
				v145 = 1u32;
				break 'b21;
			} else {
				v141 = (((v114.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v141 as u16)) as u32);
				v145 = v143;
				break 'b21;
			}
		}
		v146 = (v145 as u16);
		v147 = (v146 as u32);
		if ((v147 == 0u32)) {
			v152 = ceq_r(v107, splat(0u32 as u32));
			v153 = and_r(v7, v152);
			v154 = any(&v153);
			if v154 {
				(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v157 = (((v113.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v159 = (((v113.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v160 = v105.wrapping_mul(v70);
				v164 = v13.wrapping_add((((v160.wrapping_mul(v66) as u64)).wrapping_mul(32u64)));
				v165 = (v160 as u64);
				v167 = v15.wrapping_add(v165.wrapping_mul(4u64));
				v169 = v20.wrapping_add(v165.wrapping_mul(8u64));
				v170 = v21.wrapping_add(v165);
				v174 = v22.wrapping_add((((v105.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v175 = v165.wrapping_mul(2u64);
				v176 = v23.wrapping_add(v175);
				v177 = v24.wrapping_add(v175);
				v178 = v107;
				v180 = ceq_r(v178, splat(0u32 as u32));
				v181 = and_r(v7, v180);
				v182 = any(&v181);
				if v182 {
					'b31: {
						if v132 {
							(((v114.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v207 = { let b = bits(&v181); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v38.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v207)[last(&v181)] as u32));
					v210 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v181, 8);
					{ let i = words1(iota(0)); stj_u32(v181, v207, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v213 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v181, splat(v147 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v220 = v19.wrapping_add((((v62.wrapping_add(v105).wrapping_mul(v64).wrapping_add(v117) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v181) & 15] as *const u8, (v220 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v193 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v194 = fla((fp as u64).wrapping_add(27648), 8);
				{ let o = ld64n((fp as u64).wrapping_add(27648) as u64); st64n((fp as u64).wrapping_add(27648) as u64, bsl_w(v7, splat64(v16.wrapping_add((((v193 as u64)).wrapping_mul(40u64))) as u64), o)); }
				v199 = (v146 as i32);
				v200 = ((0i64 as i32) < v199);
				if v200 {
					(v223, v224, v225, v226, v227, v228) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v229 = (v223 as i32);
							v232 = and_r(add_r(splat(v229 as u32), v107), splat(0xffff));
							v233 = v232;
							v235 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v233.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r]))));
							v236 = and_r(v7, v235);
							v237 = any(&v236);
							if v237 {
								'b45: {
									if v132 {
										v263 = splat(1u32 as u32);
										break 'b45;
									} else {
										v261 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v167 as u64))) as *const u32, v232.0[r], v236.0[r])));
										v263 = v261;
										break 'b45;
									}
								}
								'b61: {
									v264 = fla((fp as u64).wrapping_add(30208), 4);
									v265 = f32::from_bits(2139095040u32 as u32);
									{ let v = splat(v265.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v236, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v267 = ((-1i64 as i32) as i16);
									v268 = fla((fp as u64).wrapping_add(30976), 12);
									zrob((fp as u64).wrapping_add(30976), &v236, 12);
									zro(at((fp as u64).wrapping_add(30976), iota(0), 12), &v236, 8);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v272 = fla((fp as u64).wrapping_add(30980), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(30984), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v276 = fla((fp as u64).wrapping_add(31488), 12);
									zrob((fp as u64).wrapping_add(31488), &v236, 12);
									zro(at((fp as u64).wrapping_add(31488), iota(0), 12), &v236, 8);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v280 = fla((fp as u64).wrapping_add(31492), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v282 = fla((fp as u64).wrapping_add(31496), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v285 = cne_r(v263, splat(0u32 as u32));
									v286 = and_r(v236, v285);
									v287 = any(&v286);
									if v287 {
										'b69: {
											if v287 {
												v327 = (v157 as u32);
												if ((0u32 < v327)) {
													(v295, v296) = (0u32, splat((-1i64 as i32) as u32));
													'l79: loop {
														v301 = add64(splat64(v164 as u64), mul64(sx64(mul_r(v233, splat(((v157 as i32)) as u32))), splat64(32u64 as u64)));
														v304 = add64(v301, splat64((((v295 as u64)).wrapping_mul(32u64)) as u64));
														v306 = lda_i16(add64(v304, splat64(6u64 as u64)), v286);
														v309 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v310 = and_r(v286, v309);
														v311 = bic_r(v286, v310);
														v312 = fla((fp as u64).wrapping_add(32768), 4);
														v313 = lda_u32(v304, v311);
														{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = v313; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v311.0[r], v.0[r], o)); } }
														v315 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
														v316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
														v318 = ({ let w0 = words1(v315); let w1 = words1(v316); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v319 = and_r(v311, v318);
														v320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
														{ let v = v320; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v319, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v323 = bsl_r(v319, splat(((v295 as i32)) as u32), v296);
														if v287 {
															v333 = v295.wrapping_add(1u32);
															if v287 {
																if ((v333 < v327)) {
																	(v295, v296) = (v333, v323);
																	continue 'l79;
																} else {
																	v325 = v323;
																	break 'b69;
																}
															} else {
																v325 = v323;
																break 'b69;
															}
														} else {
															v325 = v323;
															break 'b69;
														}
													}
												} else {
													v325 = splat((-1i64 as i32) as u32);
													break 'b69;
												}
											} else {
												v325 = splat((-1i64 as i32) as u32);
												break 'b69;
											}
										}
										if v287 {
											v342 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v325.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v343 = and_r(v286, v342);
											v344 = any(&v343);
											if v344 {
												v351 = add64(splat64(v164 as u64), mul64(sx64(mul_r(v233, splat(((v157 as i32)) as u32))), splat64(32u64 as u64)));
												v355 = add64(v351, mul64(cat_w(v325, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v357 = lda_i16(add64(v355, splat64(4u64 as u64)), v343);
												v358 = bsl_r(v343, v357, splat(v267 as i32 as u32));
												v360 = lda_i16(add64(v355, splat64(6u64 as u64)), v343);
												v361 = bsl_r(v343, v360, splat(v267 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v355, splat64(8u64 as u64))), &v343, 12);
												cpy(at((fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v355, splat64(20u64 as u64))), &v343, 12);
												(v291, v292, v293) = (v325, v358, v361);
												break 'b61;
											} else {
												(v291, v292, v293) = (v325, splat(v267 as i32 as u32), splat(v267 as i32 as u32));
												break 'b61;
											}
										} else {
											(v291, v292, v293) = (v325, splat(v267 as i32 as u32), splat(v267 as i32 as u32));
											break 'b61;
										}
									} else {
										(v291, v292, v293) = (splat((-1i64 as i32) as u32), splat(v267 as i32 as u32), splat(v267 as i32 as u32));
										break 'b61;
									}
								}
								if v237 {
									'b92: {
										v368 = (v74 != 0u32);
										if v368 {
											v372 = bsl_r(v236, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v291.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v368 { u32::MAX } else { 0 }));
											v375 = v372;
											break 'b92;
										} else {
											v375 = splat(if v368 { u32::MAX } else { 0 });
											break 'b92;
										}
									}
									'b109: {
										v376 = v375;
										v377 = and_r(v236, v376);
										v381 = lda_u32(add64(splat64(v11 as u64), mul64(sx64(v292), splat64(4u64 as u64))), v377);
										v384 = and_r(v375, ceq_r(v381, splat(2u32 as u32)));
										v385 = and_r(v236, v384);
										v386 = any(&v385);
										if v386 {
											'b113: {
												v388 = fla((fp as u64).wrapping_add(32768), 4);
												{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v385.0[r], v.0[r], o)); } }
												if v386 {
													v418 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
													v419 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v385) as u64 * 4)) as *const u32).read_unaligned();
													if ((v419 < v68)) {
														(v394, v395, v396) = (v385, splat(0u32 as u32), v37);
														'l118: loop {
															v397 = v105.wrapping_mul(v68);
															v398 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
															v399 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v394) as u64 * 4)) as *const u32).read_unaligned();
															v404 = (((base_on(&v394, (v10.wrapping_add((((v397.wrapping_add(v399) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v407 = ceq_r(splat(v404 as u32), v291);
															v408 = and_r(v394, v407);
															v409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
															v410 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v408) as u64 * 4)) as *const u32).read_unaligned();
															v411 = bsl_r(v408, splat(v410 as u32), v395);
															v412 = orr_r(v396, v408);
															v413 = bic_r(v394, v412);
															v414 = any(&v413);
															if v414 {
																v425 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
																{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = add_r(v425, splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v413.0[r], v.0[r], o)); } }
																if v414 {
																	v430 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
																	v431 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v413) as u64 * 4)) as *const u32).read_unaligned();
																	if ((v431 < v68)) {
																		(v394, v395, v396) = (v413, v411, v412);
																		continue 'l118;
																	} else {
																		v416 = v411;
																		break 'b113;
																	}
																} else {
																	v416 = v411;
																	break 'b113;
																}
															} else {
																v416 = v411;
																break 'b113;
															}
														}
													} else {
														v416 = splat(0u32 as u32);
														break 'b113;
													}
												} else {
													v416 = splat(0u32 as u32);
													break 'b113;
												}
											}
											if v386 {
												v438 = { let b = bits(&v385); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v439 = bsl_r(v385, v438, splat(4294967295u32 as u32));
												v444 = mul_r(add_r(mul_r(add_r(splat(v160 as u32), v232), splat(v68 as u32)), v416), splat(16u32 as u32));
												v447 = add64(splat64(v14 as u64), mul64(cat_w(v444, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v448 = mul_r(v439, splat(16u32 as u32));
												v451 = add64(splat64(v17 as u64), mul64(cat_w(v448, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v386 {
													v454 = 0u32;
													'l138: loop {
														v456 = ((v454 as u64)).wrapping_mul(4u64);
														v457 = add64(v451, splat64(v456 as u64));
														v459 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v14 as u64)).wrapping_add((v456 as u64))) as *const u32, v444.0[r], v385.0[r])));
														{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v459, v448, v385); for r in 0..1 { scatter_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v456 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
														if v386 {
															v464 = v454.wrapping_add(1u32);
															if v386 {
																if ((v464 < 16u32)) {
																	v454 = v464;
																	continue 'l138;
																} else {
																	v392 = v439;
																	break 'b109;
																}
															} else {
																v392 = v439;
																break 'b109;
															}
														} else {
															v392 = v439;
															break 'b109;
														}
													}
												} else {
													v392 = v439;
													break 'b109;
												}
											} else {
												v392 = splat(4294967295u32 as u32);
												break 'b109;
											}
										} else {
											v392 = splat(4294967295u32 as u32);
											break 'b109;
										}
									}
									if v237 {
										v472 = ld64n((fp as u64).wrapping_add(27648) as u64);
										v475 = add64(v472, mul64(cat_w(v232, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
										sta_u32(v475, v236, v476);
										sta_u16(add64(v475, splat64(4u64 as u64)), v236, v292);
										sta_u16(add64(v475, splat64(6u64 as u64)), v236, v293);
										cpy(l64(add64(v475, splat64(8u64 as u64))), at((fp as u64).wrapping_add(30976), iota(0), 12), &v236, 12);
										cpy(l64(add64(v475, splat64(20u64 as u64))), at((fp as u64).wrapping_add(31488), iota(0), 12), &v236, 12);
										sta_u32(add64(v475, splat64(32u64 as u64)), v236, v263);
										sta_u32(add64(v475, splat64(36u64 as u64)), v236, v392);
										v490 = fla((fp as u64).wrapping_add(32768), 4);
										zrob((fp as u64).wrapping_add(32768), &v236, 4);
										{ let i = words1(iota(0)); stj_u16(v236, splat(v267 as i32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v493 = fla((fp as u64).wrapping_add(32770), 4);
										{ let i = words1(iota(0)); stj_u16(v236, splat(v267 as i32 as u32), |j| (((fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v496 = add_r(splat(v193 as u32), v232);
										cpy(at(0u64.wrapping_add((v18 as u64)), v496, 4), at((fp as u64).wrapping_add(32768), iota(0), 4), &v236, 4);
										v502 = ceq_r(v292, splat((-1i64 as i32) as u32));
										v503 = v502;
										v504 = bic_r(v236, v503);
										v505 = ld_u32(((fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v506 = ceq_r(v505, splat((0i64 as i32) as u32));
										v507 = v506;
										v508 = bic_r(v504, v507);
										v509 = ld_u32(((fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v511 = orr_r(v506, ceq_r(v509, splat((0i64 as i32) as u32)));
										v512 = v511;
										v513 = and_r(v504, v512);
										v514 = ld_u32(((fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v515 = ceq_r(v514, splat((0i64 as i32) as u32));
										v516 = v515;
										v517 = bic_r(v513, v516);
										v518 = ld_u32(((fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v522 = orr_r(v502, and_r(v511, orr_r(v515, ceq_r(v518, splat((0i64 as i32) as u32)))));
										v523 = bsl_r(v236, v522, splat(if false { u32::MAX } else { 0 }));
										if ((v229 == (0i64 as i32))) {
											v527 = bsl_r(v236, v263, v224);
											v528 = bsl_r(v236, v522, v225);
											v530 = ceq_r(v523, R([vdupq_n_u32(0); 1]));
											v531 = and_r(v236, v530);
											v532 = any(&v531);
											if v532 {
												v535 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v536 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v537 = { let w0 = words1(v535); let w1 = words1(v536); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v539 = bsl_r(v531, v537, v226);
												v540 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v541 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v543 = bsl_r(v531, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v540.0[r]), vreinterpretq_s32_u32(v541.0[r])))), v227);
												(v250, v251, v252, v253, v254) = (v523, v527, v528, v539, v543);
												break 'b42;
											} else {
												(v250, v251, v252, v253, v254) = (v523, v527, v528, v226, v227);
												break 'b42;
											}
										} else {
											(v250, v251, v252, v253, v254) = (v523, v224, v225, v226, v227);
											break 'b42;
										}
									} else {
										(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
										break 'b42;
									}
								} else {
									(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
									break 'b42;
								}
							} else {
								(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
								break 'b42;
							}
						}
						'b55: {
							v255 = any(&v7);
							if v255 {
								if ((v72 != 0u32)) {
									'b74: {
										v551 = v250;
										v552 = and_r(v7, v551);
										v553 = bits(&v552) as u32;
										v554 = fla((fp as u64).wrapping_add(30208), 4);
										v555 = (v553.count_ones() as u32);
										{ let v = splat(v555 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v557 = bits(&v552) as u32;
										v561 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v557 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v562 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
										v563 = (((fp as u64).wrapping_add(30208).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										if v237 {
											'b84: {
												v566 = and_r(v236, v551);
												v567 = bic_r(v236, v551);
												v568 = any(&v566);
												if v568 {
													v574 = add64(splat64(v170 as u64), cat_w(v232, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v232); stj_u8(v566, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v577 = v228.wrapping_add(0u32);
													v578 = add_r(splat(v577 as u32), v561);
													{ let i = words1(v578); stj_u16(v566, v232, |j| ((0u64.wrapping_add((v28 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v585 = any(&v567);
											if v585 {
												{ let i = words1(v232); stj_u8(v567, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v571 = v228.wrapping_add(v563);
									v549 = v571;
									break 'b55;
								} else {
									v549 = v228;
									break 'b55;
								}
							} else {
								v549 = v228;
								break 'b55;
							}
						}
						if v255 {
							v593 = (v229.wrapping_add((16i64 as i32)) as u16);
							if v255 {
								if ((((v593 as i32)) < v199)) {
									(v223, v224, v225, v226, v227, v228) = (v593, v251, v252, v253, v254, v549);
									continue 'l34;
								} else {
									(v239, v240, v241, v242, v243) = (v549, v252, v251, v253, v254);
									break 'b35;
								}
							} else {
								(v239, v240, v241, v242, v243) = (v549, v252, v251, v253, v254);
								break 'b35;
							}
						} else {
							(v239, v240, v241, v242, v243) = (v549, v252, v251, v253, v254);
							break 'b35;
						}
					}
				} else {
					(v239, v240, v241, v242, v243) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v72 == 0u32)) {
				return;
			} else {
				'b48: {
					v603 = v147.wrapping_sub(v239);
					if ((v603 == 0u32)) {
						v609 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v603 > v239)) {
								v611 = v603.wrapping_sub(v239);
								v614 = v611;
								break 'b58;
							} else {
								v614 = 0u32;
								break 'b58;
							}
						}
						v615 = v147.wrapping_add(v614);
						v609 = v615;
						break 'b48;
					}
				}
				'b66: {
					if v132 {
						v621 = 0u32;
						break 'b66;
					} else {
						v619 = (((v114.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v621 = v619;
						break 'b66;
					}
				}
				'b87: {
					v622 = v621.wrapping_add(v147);
					v624 = (v609 > ((v159 as u32)));
					if v624 {
						v632 = v624;
						break 'b87;
					} else {
						v627 = v622.wrapping_add(v609);
						v629 = (((v113.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v630 = (v627 > v629);
						v632 = v630;
						break 'b87;
					}
				}
				v633 = v632;
				if v633 {
					if v182 {
						(((v114.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b110: {
						if v182 {
							v645 = v174.wrapping_add(0u64);
							(((v174.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v645 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b110;
						} else {
							break 'b110;
						}
					}
					'b125: {
						if ((v603 > 0u32)) {
							'b133: {
								if v200 {
									(v659, v660, v661) = (0u16, 0u32, 0u32);
									'l132: loop {
										'b150: {
											v662 = (v659 as i32);
											v667 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v662 as u32), v107), splat(0xffff)).0[r])))))), splat(0xffff));
											v668 = cat_w(v667, R([vdupq_n_u32(0); 1]));
											v670 = add64(splat64(v169 as u64), mul64(v668, splat64(8u64 as u64)));
											v671 = v667;
											v673 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v671.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r]))));
											v674 = and_r(v7, v673);
											v675 = any(&v674);
											if v675 {
												if ((v662 == (0i64 as i32))) {
													'b169: {
														v710 = bsl_r(v674, v240, splat(if true { u32::MAX } else { 0 }));
														v711 = v710;
														v712 = and_r(v674, v711);
														v713 = bic_r(v674, v711);
														v714 = any(&v712);
														if v714 {
															{ let i = words1(v667); stj_u32(v712, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v667); stj_u32(v712, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b169;
														} else {
															break 'b169;
														}
													}
													v762 = bsl_r(v713, v241, splat(0u32 as u32));
													v763 = bsl_r(v713, v242, splat(0u32 as u32));
													v764 = bsl_r(v713, v243, splat(if false { u32::MAX } else { 0 }));
													(v688, v689, v690, v691) = (v763, v710, v764, v762);
													break 'b150;
												} else {
													'b170: {
														v716 = ld64n((fp as u64).wrapping_add(27648) as u64);
														v718 = add64(v716, mul64(v668, splat64(40u64 as u64)));
														v720 = lda_i16(add64(v718, splat64(4u64 as u64)), v674);
														v721 = fla((fp as u64).wrapping_add(32512), 12);
														cpy(at((fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v718, splat64(8u64 as u64))), &v674, 12);
														v724 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v718, splat64(20u64 as u64))), &v674, 12);
														v728 = ceq_r(v720, splat((-1i64 as i32) as u32));
														v729 = v728;
														v730 = bic_r(v674, v729);
														v731 = ld_u32(((fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v732 = ceq_r(v731, splat((0i64 as i32) as u32));
														v733 = v732;
														v734 = bic_r(v730, v733);
														v735 = fla((fp as u64).wrapping_add(32516), 12);
														v736 = ld_u32(((fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v738 = orr_r(v732, ceq_r(v736, splat((0i64 as i32) as u32)));
														v739 = v738;
														v740 = and_r(v730, v739);
														v741 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v742 = ceq_r(v741, splat((0i64 as i32) as u32));
														v743 = v742;
														v744 = bic_r(v740, v743);
														v745 = fla((fp as u64).wrapping_add(33028), 12);
														v746 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v751 = bsl_r(v674, orr_r(v728, and_r(v738, orr_r(v742, ceq_r(v746, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v752 = v751;
														v753 = and_r(v674, v752);
														v754 = bic_r(v674, v752);
														v755 = any(&v753);
														if v755 {
															{ let i = words1(v667); stj_u32(v753, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v667); stj_u32(v753, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b170;
														} else {
															break 'b170;
														}
													}
													v771 = any(&v754);
													if v771 {
														v774 = lda_u32(add64(v718, splat64(32u64 as u64)), v754);
														v775 = bsl_r(v754, v774, splat(0u32 as u32));
														v776 = fla((fp as u64).wrapping_add(32520), 12);
														v777 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v778 = fla((fp as u64).wrapping_add(33032), 12);
														v779 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v780 = { let w0 = words1(v777); let w1 = words1(v779); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v782 = bsl_r(v754, v780, splat(0u32 as u32));
														v783 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v784 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v786 = bsl_r(v754, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v783.0[r]), vreinterpretq_s32_u32(v784.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v688, v689, v690, v691) = (v782, v751, v786, v775);
														break 'b150;
													} else {
														(v688, v689, v690, v691) = (splat(0u32 as u32), v751, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
														break 'b150;
													}
												}
											} else {
												(v688, v689, v690, v691) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b150;
											}
										}
										'b173: {
											v692 = { let v = words1(v688); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v693 = (v692 as i32);
											v695 = ceq_r(v689, R([vdupq_n_u32(0); 1]));
											v696 = and_r(v7, v695);
											v697 = bits(&v696) as u32;
											v698 = fla((fp as u64).wrapping_add(32768), 4);
											v699 = (v697.count_ones() as u32);
											{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(v699 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v7.0[r], v.0[r], o)); } }
											v701 = bits(&v696) as u32;
											v705 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v701 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v706 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
											v707 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
											v708 = any(&v696);
											if v708 {
												'b179: {
													v789 = v660.wrapping_add(0u32);
													v790 = add_r(splat(v789 as u32), v705);
													v792 = clt_r(v790, splat(v239 as u32));
													v793 = and_r(v696, v792);
													v794 = bic_r(v696, v792);
													v796 = mul64(cat_w(v790, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v798 = ld_u16(base_on(&v793, 0u64.wrapping_add((v28 as u64))), ix_on(v793, v790), 2);
													v799 = v798;
													v802 = bsl_r(v794, add_r(splat(v147 as u32), sub_r(v790, splat(v239 as u32))), v799);
													v803 = add64(splat64(v176 as u64), v796);
													v804 = and_r(v802, splat(0xffff));
													{ let i = words1(v790); stj_u16(v696, v804, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v790); stj_u16(v696, v667, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v808 = add_r(splat(1u32 as u32), v790);
													v810 = clt_r(v808, splat(255u32 as u32));
													v811 = and_r(v696, v810);
													v812 = bic_r(v696, v810);
													v813 = any(&v811);
													if v813 {
														v822 = add64(splat64(v170 as u64), cat_w(v802, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v802); stj_u8(v811, and_r(v808, splat(0xff)), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v808); stj_u16(v811, v804, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v831 = any(&v812);
													if v831 {
														v834 = add64(splat64(v170 as u64), cat_w(v802, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v802); stj_u8(v812, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v840 = ceq_r(v690, R([vdupq_n_u32(0); 1]));
													v841 = and_r(v696, v840);
													v842 = bic_r(v696, v840);
													v843 = any(&v841);
													if v843 {
														{ let i = words1(v667); stj_u32(v841, v671, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v846 = add64(v670, splat64(4u64 as u64));
														{ let i = words1(v667); stj_u32(v841, v802, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v851 = any(&v842);
													if v851 {
														{ let i = words1(v667); stj_u32(v842, v802, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v667); stj_u32(v842, v671, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b200;
													} else {
														break 'b200;
													}
												}
												v859 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v696, v667), 8);
												v862 = add64(splat64(v167 as u64), mul64(sx64(v859), splat64(4u64 as u64)));
												v864 = ceq_r(v691, splat(0u32 as u32));
												v865 = bic_r(v696, v864);
												v866 = ((-1i64 as i32) as u32);
												v867 = R(core::array::from_fn::<_, 1, _>(|r| vclzq_u32(v691.0[r])));
												v870 = bsl_r(v865, sub_r(splat(31u32 as u32), v867), splat(v866 as u32));
												sta_u32(v862, v696, add_r(v691, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v870.0[r], vdupq_n_u32(31))))))));
												v875 = add64(v670, splat64(4u64 as u64));
												v876 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v696, v667), 8);
												v879 = add64(splat64(v167 as u64), mul64(sx64(v876), splat64(4u64 as u64)));
												sta_u32(v879, v696, add_r(v691, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v870.0[r], vdupq_n_u32(31))))))));
												v884 = fla((fp as u64).wrapping_add(34560), 4);
												zrob((fp as u64).wrapping_add(34560), &v696, 4);
												v886 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v696, v667), 8);
												{ let i = words1(iota(0)); stj_u16(v696, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v886.0[r])))))), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v889 = fla((fp as u64).wrapping_add(34562), 4);
												v890 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v696, v667), 8);
												{ let i = words1(iota(0)); stj_u16(v696, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v890.0[r])))))), |j| (((fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v894 = add_r(splat(v193 as u32), v667);
												cpy(at(0u64.wrapping_add((v18 as u64)), v894, 4), at((fp as u64).wrapping_add(34560), iota(0), 4), &v696, 4);
												break 'b173;
											} else {
												break 'b173;
											}
										}
										v817 = v661.wrapping_add(((v693 as u32)));
										v818 = v660.wrapping_add(v707);
										v819 = any(&v7);
										if v819 {
											v901 = (v662.wrapping_add((16i64 as i32)) as u16);
											if v819 {
												if ((((v901 as i32)) < v199)) {
													(v659, v660, v661) = (v901, v818, v817);
													continue 'l132;
												} else {
													(v677, v678) = (v818, v817);
													break 'b133;
												}
											} else {
												(v677, v678) = (v818, v817);
												break 'b133;
											}
										} else {
											(v677, v678) = (v818, v817);
											break 'b133;
										}
									}
								} else {
									(v677, v678) = (0u32, 0u32);
									break 'b133;
								}
							}
							v679 = fla((fp as u64).wrapping_add(30208), 4);
							v680 = add_r(splat(v677 as u32), v178);
							{ let v = v680; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v910 = v7;
							'l141: loop {
								'b164: {
									v911 = any(&v910);
									if v911 {
										v917 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
										v919 = clt_r(v917, splat(v239 as u32));
										v920 = and_r(v910, v919);
										v921 = any(&v920);
										if v921 {
											v924 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
											v928 = ld_u16((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v920, v924), 2);
											v929 = cat_w(v928, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v928); stj_u8(v920, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v928, v920); for r in 0..1 { scatter_u32((0u64.wrapping_add((v167 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
											if v921 {
												v937 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
												{ let v = add_r(v937, splat(16u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v920, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v910 = v920;
												continue 'l141;
											} else {
												break 'b164;
											}
										} else {
											break 'b164;
										}
									} else {
										break 'b164;
									}
								}
								v914 = 255u32.min(v609.checked_div(2u32).unwrap_or(0));
								{ let v = splat(v914 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								(v942, v943) = (v7, v680);
								'l176: loop {
									v944 = any(&v942);
									if v944 {
										v946 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
										v948 = clt_r(v943, v946);
										v949 = and_r(v942, v948);
										v950 = any(&v949);
										if v950 {
											v953 = add_r(v943, splat(1u32 as u32));
											{ let i = words1(v953); stj_u16(v949, splat(0u16 as u32), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v950 {
												v960 = add_r(v943, splat(16u32 as u32));
												(v942, v943) = (v949, v960);
												continue 'l176;
											} else {
												v656 = v678;
												break 'b125;
											}
										} else {
											v656 = v678;
											break 'b125;
										}
									} else {
										v656 = v678;
										break 'b125;
									}
								}
							}
						} else {
							v656 = 0u32;
							break 'b125;
						}
					}
					if v182 {
						'b153: {
							(((v114.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v147);
							(((v114.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v609);
							(((v114.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v656);
							(((v114.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v193);
							v971 = v114.wrapping_add(12u64);
							if v132 {
								v977 = 0u32;
								break 'b153;
							} else {
								v975 = (((v971 as u64)) as *const u32).read_unaligned();
								v977 = v975;
								break 'b153;
							}
						}
						(((v971 as u64)) as *mut u32).write_unaligned(v977.wrapping_add(v147));
						(((v114 as u64)) as *mut u32).write_unaligned(v117.wrapping_add(1u32));
						(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v603);
						if ((v609 > 0u32)) {
							{ let b = bits(&v181); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v181); let xs = words1(splat(v609 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v181); let xs = words1(splat(v147 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v181); let xs = words1(splat(v603 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `clearBucketsBatchKernel`'s region 3 (Split(202, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13f8a58204d85a1d(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v203: bool;
	let mut v205: u32;
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(80) as *const u32).read_unaligned();
	v75 = (st.add(96) as *const u32).read_unaligned();
	v110 = (st.add(112) as *const u32).read_unaligned();
	v116 = (st.add(128) as *const u32).read_unaligned();
	v117 = (st.add(144) as *const u64).read_unaligned();
	v129 = (st.add(160) as *const u64).read_unaligned();
	v132 = (st.add(176) as *const u64).read_unaligned();
	v136 = (st.add(192) as *const u64).read_unaligned();
	v138 = (st.add(208) as *const u64).read_unaligned();
	v140 = (st.add(224) as *const R<1>).read_unaligned();
	v142 = (st.add(288) as *const R<1>).read_unaligned();
	v145 = (st.add(352) as *const u32).read_unaligned();
	v203 = any(&v0);
	if v203 {
		v205 = v145.wrapping_add(v75);
		if v203 {
			if ((v205 < v110)) {
				v145 = v205;
				(st.add(16) as *mut R<1>).write_unaligned(v0);
				(st.add(80) as *mut u32).write_unaligned(v31);
				(st.add(96) as *mut u32).write_unaligned(v75);
				(st.add(112) as *mut u32).write_unaligned(v110);
				(st.add(128) as *mut u32).write_unaligned(v116);
				(st.add(144) as *mut u64).write_unaligned(v117);
				(st.add(160) as *mut u64).write_unaligned(v129);
				(st.add(176) as *mut u64).write_unaligned(v132);
				(st.add(192) as *mut u64).write_unaligned(v136);
				(st.add(208) as *mut u64).write_unaligned(v138);
				(st.add(224) as *mut R<1>).write_unaligned(v140);
				(st.add(288) as *mut R<1>).write_unaligned(v142);
				(st.add(352) as *mut u32).write_unaligned(v145);
				return 1;
			} else {
				return 4294967295;
			}
		} else {
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

