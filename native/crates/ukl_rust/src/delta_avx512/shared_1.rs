//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i000b632006ceb408(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v12: R<1>;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v9 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v9), 1);
	return cat_w(v12, R([vdupq_n_u32(0); 1]));
}

/// `same_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i003f4d4d5c4ee50e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(splat64(a1 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = i50053a26f2395a45(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a3, v36);
					v38 = i50053a26f2395a45(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `fx_hi`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00492ef75c573ace(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `po_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i009d7bdb6aa3c394(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v25: R<1>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v151: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v278: bool;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v280: R<1>;
	let mut v196: u32;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v197: bool;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v325: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 1]);
		v32 = 0u32;
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words1(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			{ let i = words1(v86); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v92 = v83;
			break 'b3;
		} else {
			v92 = v25;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = fla((cx.fp as u64).wrapping_add(10240), 64);
			v97 = fla((cx.fp as u64).wrapping_add(12288), 64);
			ie2fdeb2c4fda6099(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, a3, a2, a5, v47);
			v99 = fla((cx.fp as u64).wrapping_add(31232), 64);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v93, 64);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12288), &v93, 64);
			v103 = ceq_r(v53, splat(4294967295u32 as u32));
			v104 = bic_r(v93, v103);
			v107 = bsl_w(v104, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v53, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v108 = add_r(v49, splat(420u32 as u32));
			v111 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v108), 1);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 1]));
			v114 = eq64(v112, splat64(0u64 as u64));
			v115 = and_r(v93, v114);
			v116 = bsl_w(v115, splat64(1u64 as u64), v112);
			v117 = fla((cx.fp as u64).wrapping_add(14848), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v119 = fla((cx.fp as u64).wrapping_add(15104), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v121 = fla((cx.fp as u64).wrapping_add(15360), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v123 = fla((cx.fp as u64).wrapping_add(15616), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v125 = fla((cx.fp as u64).wrapping_add(16128), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v127 = fla((cx.fp as u64).wrapping_add(16384), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v129 = fla((cx.fp as u64).wrapping_add(16640), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v131 = fla((cx.fp as u64).wrapping_add(16896), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v133 = fla((cx.fp as u64).wrapping_add(17152), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v135 = fla((cx.fp as u64).wrapping_add(17408), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v137 = fla((cx.fp as u64).wrapping_add(17664), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v139 = fla((cx.fp as u64).wrapping_add(17920), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			if ((a6 != 0u64)) {
				ibdac0399b69f90a1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a2, v49, a6, a5);
				v151 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v146 = ib76186119d02073f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, splat64(a0 as u64), v96, v107, splat(0u32 as u32), v119, v133, splat64(a2 as u64), false, v127);
					v147 = v146;
					v148 = and_r(v93, v147);
					v149 = any(&v148);
					if v149 {
						v179 = ib76186119d02073f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v148, splat64(a0 as u64), v96, v107, splat(1u32 as u32), v121, v135, splat64(a2 as u64), false, v129);
						v180 = bsl_r(v148, v179, v146);
						v183 = v180;
						break 'b12;
					} else {
						v183 = v146;
						break 'b12;
					}
				}
				'b20: {
					v184 = ceq_r(v146, R([vdupq_n_u32(0); 1]));
					v187 = orr_r(v184, ceq_r(v183, R([vdupq_n_u32(0); 1])));
					v188 = and_r(v93, v187);
					v189 = bic_r(v93, v187);
					v190 = any(&v188);
					if v190 {
						ib9e25adeb2ae4e5d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, a2, v49);
						{ let i = words1(iota(0)); stj_u64(v188, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v196 = 3u32;
						break 'b20;
					} else {
						v196 = v32;
						break 'b20;
					}
				}
				v197 = any(&v189);
				if v197 {
					'b30: {
						v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(16 * r))));
						v200 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(16 * r))));
						v202 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v203 = clt_r(v199, v201);
						v204 = ceq_r(v199, v201);
						v208 = orr_r(v203, and_r(v204, lt64(v200, v202)));
						v209 = bic_r(v189, v208);
						v210 = bsl_r(v209, splat(0u32 as u32), splat(1u32 as u32));
						v211 = and_r(v189, v208);
						v212 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v213 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v214 = bsl_w(v209, v213, v212);
						v215 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(16 * r))));
						v216 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(16 * r))));
						v217 = bsl_r(v209, v216, v215);
						v219 = bsl_r(v189, bsl_r(v209, splat(1u32 as u32), splat(2u32 as u32)), splat(v196 as u32));
						v220 = ceq_r(v69, splat(2u32 as u32));
						v221 = v220;
						v222 = bic_r(v189, v221);
						v223 = any(&v222);
						if v223 {
							v226 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
							v228 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v222, shr64(v226, (16u64 as u32) % 64), v116);
							v230 = bsl_r(v222, ge64(v228, splat64(250u64 as u64)), v220);
							v233 = v230;
							break 'b30;
						} else {
							v233 = v220;
							break 'b30;
						}
					}
					'b33: {
						v234 = v233;
						v235 = and_r(v189, v234);
						v236 = any(&v235);
						if v236 {
							v240 = i05db459b7e54015a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, splat64(a0 as u64), v96, v107, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v241 = bsl_r(v235, v240, v233);
							v244 = v241;
							break 'b33;
						} else {
							v244 = v233;
							break 'b33;
						}
					}
					'b36: {
						v245 = v244;
						v246 = and_r(v189, v245);
						v247 = any(&v246);
						if v247 {
							v249 = ib76186119d02073f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, splat64(a0 as u64), v96, v107, splat(2u32 as u32), v123, v137, splat64(a2 as u64), false, v131);
							v250 = bsl_r(v246, v249, v244);
							v253 = v250;
							break 'b36;
						} else {
							v253 = v244;
							break 'b36;
						}
					}
					'b39: {
						v254 = v253;
						v255 = and_r(v189, v254);
						v256 = any(&v255);
						if v256 {
							v258 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17664)) as *const u32).add(16 * r))));
							v259 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
							v260 = clt_r(v258, v217);
							v261 = ceq_r(v258, v217);
							v265 = bsl_r(v255, orr_r(v260, and_r(v261, lt64(v259, v214))), v253);
							v268 = v265;
							break 'b39;
						} else {
							v268 = v253;
							break 'b39;
						}
					}
					v269 = v268;
					v270 = and_r(v189, v269);
					v271 = bsl_r(v270, splat(2u32 as u32), v210);
					v272 = bsl_r(v270, splat(5u32 as u32), v219);
					v273 = ib76186119d02073f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, splat64(a0 as u64), v96, v107, v271, v117, v139, splat64(a2 as u64), true, v125);
					v151 = v272;
					break 'b8;
				} else {
					v151 = splat(v196 as u32);
					break 'b8;
				}
			}
		}
		v152 = add_r(v49, splat(0u32 as u32));
		v154 = add64(splat64(a2 as u64), cat_w(v152, R([vdupq_n_u32(0); 1])));
		v155 = ld64n((cx.fp as u64).wrapping_add(14848) as u64);
		{ let i = words1(v152); stj_u64(v93, shr64(v155, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v158 = add_r(v49, splat(8u32 as u32));
		v160 = add64(splat64(a2 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
		v161 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
		{ let i = words1(v158); stj_u64(v93, shr64(v161, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v164 = add_r(v49, splat(16u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v164); stj_u32(v93, v151, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v168 = add_r(v49, splat(20u32 as u32));
		v170 = add64(splat64(a2 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
		v171 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(16128)) as *const u32).add(16 * r))));
		{ let i = words1(v168); stj_u32(v93, v171, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v173 = add_r(v47, splat(44u32 as u32));
		v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 1])));
		v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v173), 1);
		v177 = add_r(v47, splat(48u32 as u32));
		(v275, v276, v277) = (v93, splat(0u32 as u32), v177);
		'l11: loop {
			'b19: {
				v278 = any(&v275);
				if v278 {
					v293 = add_r(v47, splat(24u32 as u32));
					v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v275, v293), 1);
					v298 = clt_r(v276, v296);
					v299 = and_r(v275, v298);
					v300 = any(&v299);
					if v300 {
						v303 = add_r(v277, splat(8u32 as u32));
						v306 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v299, v303), 1);
						v311 = bsl_r(v299, add_r(v277, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v306)))), v277);
						v312 = bic_r(v299, v92);
						v313 = any(&v312);
						if v313 {
							v317 = bsl_r(v312, add_r(v276, splat(1u32 as u32)), v276);
							(v275, v276, v277) = (v312, v317, v311);
							continue 'l11;
						} else {
							v280 = v311;
							break 'b19;
						}
					} else {
						v280 = v277;
						break 'b19;
					}
				} else {
					v280 = v277;
					break 'b19;
				}
			}
			'b27: {
				v281 = add_r(v280, splat(12u32 as u32));
				v283 = add64(splat64(a1 as u64), cat_w(v281, R([vdupq_n_u32(0); 1])));
				v284 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
				v285 = and_r(v284, splat(16777216u32 as u32));
				v286 = add_r(v49, splat(24u32 as u32));
				v287 = i0785803f59b8b97f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, v61, v65, v47, a2, v286, true);
				v289 = cne_r(v287, splat(0u32 as u32));
				v290 = and_r(v93, v289);
				v291 = any(&v290);
				if v291 {
					v320 = i0785803f59b8b97f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v290, a0, a1, v61, v65, v47, a2, v286, false);
					{ let i = words1(v164); stj_u32(v290, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words1(v173); stj_u32(v93, v176, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v325 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
			{ let i = words1(v281); stj_u32(v93, orr_r(v325, v285), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_lower`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00ae8853103c7383(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: u32, a7: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v67: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: u32;
	let mut v105: i64;
	let mut v107: u32;
	let mut v108: i64;
	let mut v110: u32;
	let mut v111: i64;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v117: R<1>;
	let mut v127: bool;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: i64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v437: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v322: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v414: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v372: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v411: R<1>;
	let mut v463: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v466: R<1>;
	let mut v1256: R<1>;
	let mut v1257: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v386: R<1>;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v400: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v494: bool;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v1261: R<1>;
	let mut v1267: R<1>;
	let mut v1273: R<1>;
	let mut v1279: R<1>;
	let mut v1285: R<1>;
	let mut v1291: R<1>;
	let mut v1297: R<1>;
	let mut v1303: R<1>;
	let mut v1307: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v496: R<1>;
	let mut v644: R<2>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v1315: R<1>;
	let mut v1316: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v1319: R<1>;
	let mut v1325: R<1>;
	let mut v1331: R<1>;
	let mut v1337: R<1>;
	let mut v1343: R<1>;
	let mut v1349: R<1>;
	let mut v1355: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1365: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v537: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v676: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v1366: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v539: R<1>;
	let mut v695: bool;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v1375: R<1>;
	let mut v1376: R<1>;
	let mut v1377: bool;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v531: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v1253: R<1>;
	let mut v1381: R<1>;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: bool;
	let mut v1371: R<1>;
	let mut v1372: bool;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v711: R<2>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v1401: bool;
	let mut v1404: R<1>;
	let mut v1405: R<1>;
	let mut v1406: R<1>;
	let mut v1486: R<1>;
	let mut v1490: R<1>;
	let mut v1492: R<1>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: bool;
	let mut v1410: R<2>;
	let mut v1411: R<1>;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1416: R<1>;
	let mut v1417: R<1>;
	let mut v1418: R<1>;
	let mut v1421: R<1>;
	let mut v1424: R<1>;
	let mut v1425: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1407: R<1>;
	let mut v1408: bool;
	let mut v592: bool;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: bool;
	let mut v1481: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v748: R<2>;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v754: R<1>;
	let mut v764: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v1448: R<1>;
	let mut v1450: R<1>;
	let mut v1456: R<1>;
	let mut v1462: R<1>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1470: R<1>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v790: bool;
	let mut v622: R<2>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v792: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v863: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v641: R<1>;
	let mut v821: R<1>;
	let mut v823: R<2>;
	let mut v824: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v882: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v838: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v896: R<1>;
	let mut v926: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v916: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v908: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v846: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v923: R<1>;
	let mut v917: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1004: R<1>;
	let mut v1007: R<1>;
	let mut v943: R<1>;
	let mut v949: R<1>;
	let mut v951: R<2>;
	let mut v956: R<1>;
	let mut v962: R<1>;
	let mut v964: R<2>;
	let mut v966: R<1>;
	let mut v972: R<1>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v980: R<1>;
	let mut v982: R<2>;
	let mut v987: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v924: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v1109: bool;
	let mut v1013: R<2>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: bool;
	let mut v1022: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: bool;
	let mut v1111: R<1>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v1133: R<2>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<2>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: bool;
	let mut v1114: R<1>;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v1088: R<1>;
	let mut v1091: R<1>;
	let mut v1153: R<2>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: bool;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: bool;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: bool;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1183: R<1>;
	let mut v1187: R<1>;
	let mut v1193: R<1>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1201: R<1>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1209: R<1>;
	let mut v1210: bool;
	let mut v1052: R<1>;
	let mut v1055: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v1222: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: bool;
	let mut v1249: R<1>;
	let mut v1065: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1079: R<1>;
	let mut v1082: R<1>;
	let mut v1231: R<1>;
	let mut v1234: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1235: bool;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1242: R<1>;
	let mut v1245: R<1>;
	'b3: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v39 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = (v58 == 4294967295u32);
		if v61 {
			v67 = splat(if v61 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v64 = ie455c75107f9554f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v25, a0, splat(v58 as u32));
			v65 = cge_r(a2, v64);
			v67 = v65;
			break 'b3;
		}
	}
	'b6: {
		v68 = v67;
		v69 = bic_r(v25, v68);
		v70 = any(&v69);
		if v70 {
			v72 = i69198699c40bf27a(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v69, a0, splat(v58 as u32), a2);
			v74 = bsl_r(v69, ceq_r(v72, R([vdupq_n_u32(0); 1])), v67);
			v77 = v74;
			break 'b6;
		} else {
			v77 = v67;
			break 'b6;
		}
	}
	'b10: {
		v78 = v77;
		v79 = and_r(v25, v78);
		v80 = bic_r(v25, v79);
		v83 = ceq_r(bsl_r(v80, a2, splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
		v84 = and_r(v25, v83);
		v85 = bic_r(v25, v84);
		v86 = any(&v85);
		if v86 {
			v88 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, splat(v58 as u32), a2);
			v89 = fla((cx.fp as u64).wrapping_add(26880), 80);
			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v88);
			v91 = fla((cx.fp as u64).wrapping_add(38912), 80);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v93 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(0u32 as u32));
			v94 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, splat(v58 as u32), a2);
			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v94);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v97 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(1u32 as u32));
			v98 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, splat(v58 as u32), a2);
			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v98);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v101 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(2u32 as u32));
			v102 = i838c335197ae3c85(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, a1, v93, v97);
			v104 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v105 = (v104 as i64);
			v107 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v108 = (v107 as i64);
			v110 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v111 = (v110 as i64);
			v112 = fla((cx.fp as u64).wrapping_add(12288), 4);
			v113 = ib130268018cb1b70(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93, v97, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			{ let i = words1(iota(0)); stj_u32(v85, v113, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v119, v120, v121, v122, v123, v124, v125, v126) = (v85, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l9: loop {
				'b15: {
					v127 = any(&v119);
					if v127 {
						v204 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
						v206 = cne_r(v204, splat(4294967295u32 as u32));
						v207 = and_r(v119, v206);
						v208 = any(&v207);
						if v208 {
							v211 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
							v212 = ia0960f229318f5b4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a0, v211);
							v213 = bsl_w(v207, v212, v120);
							v214 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
							v215 = i055e93681bcf1934(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a0, v214);
							v216 = bsl_w(v207, v215, v121);
							v217 = bsl_r(v207, splat(if false { u32::MAX } else { 0 }), v122);
							v218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
							v219 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, a0, splat(v60 as u32), v218);
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, a0, v219);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v207, 80);
							v222 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, v89, v218, splat(4u32 as u32));
							v223 = i09944db6ec78cef7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a1, v222);
							v225 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
							v226 = and_r(v207, v225);
							v228 = bsl_r(v226, add_r(v123, splat(1u32 as u32)), v123);
							v229 = cgt_r(a3, splat(0u32 as u32));
							v232 = and_r(v229, ceq_r(v228, a3));
							v233 = and_r(v226, v232);
							v234 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
							v235 = bsl_r(v233, v234, v124);
							v236 = bsl_r(v233, v125, v126);
							v238 = bsl_r(v207, add_r(v125, splat(1u32 as u32)), v125);
							v239 = bic_r(v207, v84);
							v240 = any(&v239);
							if v240 {
								v243 = ib130268018cb1b70(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v239, a0, v93, v97, v217, v213, v216);
								{ let i = words1(iota(0)); stj_u32(v239, v243, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v119, v120, v121, v122, v123, v124, v125, v126) = (v239, v213, v216, v217, v228, v235, v238, v236);
								continue 'l9;
							} else {
								(v129, v130, v131, v132) = (v228, v236, v238, v235);
								break 'b15;
							}
						} else {
							(v129, v130, v131, v132) = (v123, v126, v125, v124);
							break 'b15;
						}
					} else {
						(v129, v130, v131, v132) = (v123, v126, v125, v124);
						break 'b15;
					}
				}
				'b21: {
					v133 = ceq_r(v102, R([vdupq_n_u32(0); 1]));
					v136 = and_r(v133, ceq_r(a3, add_r(v129, splat(1u32 as u32))));
					v137 = ((-1i64 as i32) as i64);
					v138 = i852f5785bf4fc3b7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93, v97, splat64(v137 as u64), splat64(v137 as u64));
					v139 = add_r(a4, splat(0u32 as u32));
					v141 = add64(splat64(a1 as u64), cat_w(v139, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v139); stj_u32(v85, (lo::<1, 2>(v93)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v144 = add_r(a4, splat(4u32 as u32));
					v146 = add64(splat64(a1 as u64), cat_w(v144, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v144); stj_u32(v85, (lo::<1, 2>(v97)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v149 = add_r(a4, splat(8u32 as u32));
					v151 = add64(splat64(a1 as u64), cat_w(v149, R([vdupq_n_u32(0); 1])));
					v152 = lo::<1, 2>(v101);
					{ let i = words1(v149); stj_u32(v85, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v154 = add_r(a4, splat(12u32 as u32));
					v156 = add64(splat64(a1 as u64), cat_w(v154, R([vdupq_n_u32(0); 1])));
					v157 = i4ae44a214dc0b806(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93);
					{ let i = words1(v154); stj_u32(v85, v157, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v159 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v159); stj_u32(v85, v130, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v163 = add_r(a4, splat(20u32 as u32));
					v165 = add64(splat64(a1 as u64), cat_w(v163, R([vdupq_n_u32(0); 1])));
					v166 = v102;
					v167 = bic_r(v85, v166);
					v168 = v136;
					v169 = bic_r(v167, v168);
					{ let i = words1(v163); stj_u32(v85, bsl_r(v167, bsl_r(v169, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v173 = add_r(a4, splat(24u32 as u32));
					v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 1])));
					v176 = bic_r(v85, v168);
					{ let i = words1(v173); stj_u32(v85, add_r(v131, bsl_r(v176, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(28u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v180); stj_u32(v85, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v184 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v184); stj_u32(v85, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v188 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v188); stj_u32(v85, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v192 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v192); stj_u32(v85, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v196 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v196); stj_u32(v85, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v85, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v201 = and_r(v85, v168);
					v202 = any(&v201);
					if v202 {
						v247 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v247); stj_u32(v201, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v251); stj_u32(v201, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v255 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v255); stj_u32(v201, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v259 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v259); stj_u32(v201, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v263 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v263); stj_u32(v201, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v267 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v267); stj_u32(v201, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v271 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v271); stj_u32(v201, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v284, v285, v286, v287, v288) = (v201, splat(0u32 as u32), splat(0u32 as u32), v84, splat(0u32 as u32));
						'l20: loop {
							'b28: {
								v289 = any(&v284);
								if v289 {
									v298 = clt_r(v285, v138);
									v299 = and_r(v284, v298);
									v300 = any(&v299);
									if v300 {
										'b38: {
											v304 = i48076d019811fd59(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v299, a0, v93, v97, splat64(v137 as u64), splat64(v137 as u64), cat_w(v285, R([vdupq_n_u32(0); 1])));
											v306 = ceq_r(v304, splat(4294967295u32 as u32));
											v307 = and_r(v299, v306);
											v308 = bsl_r(v307, splat(8u32 as u32), v286);
											v309 = orr_r(v287, v307);
											v310 = bic_r(v299, v309);
											v311 = any(&v310);
											if v311 {
												'b44: {
													v314 = cat_w(v304, R([vdupq_n_u32(0); 1]));
													v315 = fla((cx.fp as u64).wrapping_add(13824), 8);
													v316 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v310, splat64(a0 as u64), v93, v314, v315);
													v318 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v285));
													v320 = add_r(a4, mul_r(splat(4u32 as u32), v318));
													v322 = add64(splat64(a1 as u64), cat_w(v320, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v320); stj_u32(v310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v325 = ceq_r(v316, splat(1u32 as u32));
													v326 = and_r(v310, v325);
													v327 = bic_r(v310, v325);
													v328 = any(&v326);
													if v328 {
														v337 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														v338 = i78a4b7b1c9f9d31c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a1, a4, v318, v337);
														v340 = cne_r(v338, splat(4294967295u32 as u32));
														v341 = and_r(v326, v340);
														v342 = bic_r(v326, v340);
														v343 = bsl_r(v341, splat(3u32 as u32), v316);
														v346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v338, splat(1u32 as u32))));
														v349 = ld_u32(base_on(&v341, 0u64.wrapping_add((a1 as u64))), ix_on(v341, v346), 1);
														v350 = bsl_r(v341, v349, splat(0u32 as u32));
														v351 = any(&v342);
														if v351 {
															v372 = bsl_r(v342, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v350);
															(v354, v355) = (v343, v372);
															break 'b44;
														} else {
															(v354, v355) = (v343, v350);
															break 'b44;
														}
													} else {
														(v354, v355) = (v316, splat(0u32 as u32));
														break 'b44;
													}
												}
												v357 = ceq_r(v354, splat(6u32 as u32));
												v358 = and_r(v327, v357);
												v359 = bic_r(v327, v357);
												v360 = bsl_r(v358, splat(6u32 as u32), v308);
												v361 = orr_r(v309, v358);
												v363 = ceq_r(v354, splat(0u32 as u32));
												v364 = and_r(v359, v363);
												v365 = bsl_r(v364, splat(8u32 as u32), v360);
												v366 = orr_r(v361, v364);
												v367 = bic_r(v310, v366);
												v368 = any(&v367);
												if v368 {
													v375 = ceq_r(v354, splat(4u32 as u32));
													v378 = orr_r(v375, ceq_r(v354, splat(5u32 as u32)));
													v379 = and_r(v367, v378);
													v382 = bsl_r(v379, orr_r(v288, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v285.0[r], vdupq_n_u32(31))))))), v288);
													{ let i = words1(v320); stj_u32(v367, v354, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v386 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(1u32 as u32))));
													{ let i = words1(v386); stj_u32(v367, v355, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v392 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(2u32 as u32))));
													v394 = add64(splat64(a1 as u64), cat_w(v392, R([vdupq_n_u32(0); 1])));
													v395 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v392); stj_u32(v367, (lo::<1, 2>(v395)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v400 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(3u32 as u32))));
													v402 = add64(splat64(a1 as u64), cat_w(v400, R([vdupq_n_u32(0); 1])));
													v403 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v400); stj_u32(v367, (lo::<1, 2>(shr64(v403, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v331, v332, v333) = (v366, v365, v382);
													break 'b38;
												} else {
													(v331, v332, v333) = (v366, v365, v288);
													break 'b38;
												}
											} else {
												(v331, v332, v333) = (v309, v308, v288);
												break 'b38;
											}
										}
										v334 = bic_r(v299, v331);
										v335 = any(&v334);
										if v335 {
											v411 = bsl_r(v334, add_r(v285, splat(1u32 as u32)), v285);
											(v284, v285, v286, v287, v288) = (v334, v411, v332, v331, v333);
											continue 'l20;
										} else {
											(v291, v292, v293) = (v331, v333, v332);
											break 'b28;
										}
									} else {
										(v291, v292, v293) = (v287, v288, v286);
										break 'b28;
									}
								} else {
									(v291, v292, v293) = (v287, v288, v286);
									break 'b28;
								}
							}
							v294 = bic_r(v201, v291);
							v295 = any(&v294);
							if v295 {
								v414 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v414); stj_u32(v294, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v421 = bsl_r(v294, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v138))), splat(12u32 as u32));
								{ let i = words1(iota(0)); stj_u32(v294, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v423 = bsl_r(v294, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v277, v278, v279, v280) = (v291, v421, v293, v423);
								break 'b21;
							} else {
								(v277, v278, v279, v280) = (v291, splat(12u32 as u32), v293, splat(if true { u32::MAX } else { 0 }));
								break 'b21;
							}
						}
					} else {
						(v277, v278, v279, v280) = (v84, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b21;
					}
				}
				v281 = bic_r(v85, v277);
				v282 = any(&v281);
				if v282 {
					(v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v281, splat(0u32 as u32), splat64(0u64 as u64), v278, v277, v279, splat(v37 as u32), splat(v37 as u32), v280);
					'l29: loop {
						'b41: {
							v437 = any(&v428);
							if v437 {
								v446 = clt_r(v429, v131);
								v447 = and_r(v428, v446);
								v448 = any(&v447);
								if v448 {
									'b54: {
										v451 = ceq_r(v429, splat(0u32 as u32));
										v452 = cne_r(v132, splat(4294967295u32 as u32));
										v453 = and_r(v451, v452);
										v454 = v453;
										v455 = and_r(v447, v454);
										v456 = bic_r(v447, v454);
										v457 = bsl_r(v455, v130, splat(4294967295u32 as u32));
										v458 = any(&v456);
										if v458 {
											v463 = orr_r(orr_r(cgt_r(v429, splat(0u32 as u32)), v452), v136);
											(v491, v492, v493) = (v456, splat(0u32 as u32), v457);
											'l53: loop {
												'b64: {
													v494 = any(&v491);
													if v494 {
														v500 = clt_r(v492, v131);
														v504 = and_r(and_r(v500, ceq_r(v493, splat(4294967295u32 as u32))), v463);
														v505 = and_r(v491, v504);
														v506 = any(&v505);
														if v506 {
															'b74: {
																v512 = eq64(and_r(shrv64(v430, and_r(lo::<1, 2>(cat_w(v492, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v513 = v512;
																v514 = and_r(v505, v513);
																v515 = any(&v514);
																if v515 {
																	v518 = i7f896a0cfb6869af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v514, a0, v93, v97, v492);
																	v519 = i535c0242cdd70c1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v514, a0, a1, a4, v431, v93, v97, v518, v102, v136, v101);
																	v520 = bsl_r(v514, v519, v512);
																	v523 = v520;
																	break 'b74;
																} else {
																	v523 = v512;
																	break 'b74;
																}
															}
															v524 = v523;
															v525 = and_r(v505, v524);
															v526 = bsl_r(v525, v492, v493);
															v527 = bic_r(v505, v432);
															v528 = any(&v527);
															if v528 {
																v531 = bsl_r(v527, add_r(v492, splat(1u32 as u32)), v492);
																(v491, v492, v493) = (v527, v531, v526);
																continue 'l53;
															} else {
																v496 = v526;
																break 'b64;
															}
														} else {
															v496 = v493;
															break 'b64;
														}
													} else {
														v496 = v493;
														break 'b64;
													}
												}
												v497 = bic_r(v456, v432);
												v498 = cne_r(v496, splat(4294967295u32 as u32));
												(v534, v535, v536) = (v497, splat(0u32 as u32), v496);
												'l70: loop {
													'b85: {
														v537 = any(&v534);
														if v537 {
															v548 = clt_r(v535, v131);
															v551 = and_r(v548, ceq_r(v536, splat(4294967295u32 as u32)));
															v552 = and_r(v534, v551);
															v553 = any(&v552);
															if v553 {
																v560 = eq64(and_r(shrv64(v430, and_r(lo::<1, 2>(cat_w(v535, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v561 = and_r(v552, v560);
																v562 = bsl_r(v561, v535, v536);
																v563 = bic_r(v552, v432);
																v564 = any(&v563);
																if v564 {
																	v568 = bsl_r(v563, add_r(v535, splat(1u32 as u32)), v535);
																	(v534, v535, v536) = (v563, v568, v562);
																	continue 'l70;
																} else {
																	v539 = v562;
																	break 'b85;
																}
															} else {
																v539 = v536;
																break 'b85;
															}
														} else {
															v539 = v536;
															break 'b85;
														}
													}
													v541 = and_r(cne_r(v539, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v544 = and_r(v541, ceq_r(v498, R([vdupq_n_u32(0); 1])));
													v545 = and_r(v497, v544);
													v546 = any(&v545);
													if v546 {
														v571 = i7f896a0cfb6869af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v545, a0, v93, v97, v539);
														v572 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, a0, splat(v60 as u32), v571);
														ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, a0, v572);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v545, 80);
														v575 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, v89, v571, splat(4u32 as u32));
														v576 = ne64(v575, splat64(v105 as u64));
														v578 = and_r(v576, ne64(v575, splat64(v108 as u64)));
														v581 = and_r(v578, ne64(v575, splat64(v111 as u64)));
														v582 = and_r(v545, v581);
														v583 = any(&v582);
														if v583 {
															v586 = bsl_r(v582, splat(4294967295u32 as u32), v539);
															(v589, v590, v591) = (v582, splat(0u32 as u32), v586);
															'l113: loop {
																v592 = any(&v589);
																if v592 {
																	v594 = clt_r(v590, splat(64u32 as u32));
																	v597 = and_r(v594, ceq_r(v591, splat(4294967295u32 as u32)));
																	v598 = and_r(v589, v597);
																	v599 = any(&v598);
																	if v599 {
																		'b140: {
																			v602 = add_r(splat(a6 as u32), v590);
																			v605 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v598, v602), 1);
																			v606 = v605;
																			v607 = clt_r(v606, v131);
																			v608 = v607;
																			v609 = and_r(v598, v608);
																			v610 = bic_r(v598, v608);
																			v611 = any(&v609);
																			if v611 {
																				v614 = i7f896a0cfb6869af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v609, a0, v93, v97, v606);
																				v615 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, a0, splat(v60 as u32), v614);
																				ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, a0, v615);
																				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v609, 80);
																				v618 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, v89, v614, splat(4u32 as u32));
																				v621 = v618;
																				break 'b140;
																			} else {
																				v621 = splat64(v39 as u64);
																				break 'b140;
																			}
																		}
																		v622 = bsl_w(v610, splat64(v105 as u64), v621);
																		v627 = and_r(v607, eq64(and_r(shrv64(v430, and_r(lo::<1, 2>(cat_w(v605, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v629 = and_r(v627, ne64(v622, splat64(v105 as u64)));
																		v631 = and_r(v629, ne64(v622, splat64(v108 as u64)));
																		v634 = and_r(v631, ne64(v622, splat64(v111 as u64)));
																		v635 = and_r(v598, v634);
																		v636 = bsl_r(v635, v606, v591);
																		v637 = bic_r(v598, v432);
																		v638 = any(&v637);
																		if v638 {
																			v641 = bsl_r(v637, add_r(v590, splat(1u32 as u32)), v590);
																			(v589, v590, v591) = (v637, v641, v636);
																			continue 'l113;
																		} else {
																			v466 = v636;
																			break 'b54;
																		}
																	} else {
																		v466 = v591;
																		break 'b54;
																	}
																} else {
																	v466 = v591;
																	break 'b54;
																}
															}
														} else {
															v466 = v539;
															break 'b54;
														}
													} else {
														v466 = v539;
														break 'b54;
													}
												}
											}
										} else {
											v466 = v457;
											break 'b54;
										}
									}
									'b65: {
										v470 = bsl_w(v447, orr_r(v430, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v466, R([vdupq_n_u32(0); 1]))), splat(63)))), v430);
										v471 = i7f896a0cfb6869af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v93, v97, v466);
										v472 = fla((cx.fp as u64).wrapping_add(13824), 8);
										v473 = ia0960f229318f5b4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v471);
										{ let i = words1(iota(0)); stj_u64(v447, v473, |j| (((cx.fp as u64).wrapping_add(13824)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v475 = i055e93681bcf1934(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v471);
										v476 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, splat(v60 as u32), v471);
										ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v476);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v447, 80);
										v479 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, v89, v471, splat(4u32 as u32));
										v480 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, splat(v60 as u32), v471);
										ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v480);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v447, 80);
										v483 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, v89, v471, splat(5u32 as u32));
										v484 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
										v485 = i852f5785bf4fc3b7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v93, v97, v484, v475);
										v487 = eq64(v479, splat64(v111 as u64));
										v488 = and_r(v447, v487);
										v489 = any(&v488);
										if v489 {
											v644 = fla((cx.fp as u64).wrapping_add(15104), 4);
											{ let i = words1(iota(0)); stj_u32(v488, v431, |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v646 = i3ebf1d9614dfaa5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v488, splat64(a0 as u64), splat64(a1 as u64), a4, v431, v93, v97, v471, v112, v644);
											v648 = cne_r(v646, splat(0u32 as u32));
											v649 = and_r(v488, v648);
											v650 = bsl_r(v649, v646, v433);
											v651 = orr_r(v432, v649);
											v652 = bic_r(v488, v651);
											v653 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15104)) as *const u32).add(16 * r))));
											v654 = bsl_r(v652, v653, v431);
											(v657, v658, v659, v660) = (v652, v651, v654, v650);
											break 'b65;
										} else {
											(v657, v658, v659, v660) = (v34, v432, v431, v433);
											break 'b65;
										}
									}
									'b78: {
										v661 = bic_r(v447, v657);
										v662 = bic_r(v661, v658);
										v663 = any(&v662);
										if v663 {
											v665 = ceq_r(v132, splat(4294967295u32 as u32));
											v666 = eq64(v479, splat64(v105 as u64));
											v668 = orr_r(v665, v666);
											v669 = bic_r(v662, v668);
											v670 = bic_r(v669, v454);
											v672 = clt_r(v466, v130);
											v673 = bic_r(v670, v672);
											v676 = bsl_r(v669, bsl_r(v670, bsl_r(v673, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v688, v689, v690, v691, v692, v693, v694) = (v662, splat(0u32 as u32), v660, v658, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v434);
											'l77: loop {
												'b99: {
													v695 = any(&v688);
													if v695 {
														v706 = clt_r(v689, v485);
														v707 = and_r(v688, v706);
														v708 = any(&v707);
														if v708 {
															'b116: {
																v711 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v713 = i48076d019811fd59(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v707, a0, v93, v97, v711, v475, cat_w(v689, R([vdupq_n_u32(0); 1])));
																v715 = ceq_r(v713, splat(4294967295u32 as u32));
																v716 = and_r(v707, v715);
																v717 = bsl_r(v716, splat(8u32 as u32), v690);
																v718 = orr_r(v691, v716);
																v719 = bic_r(v707, v718);
																v720 = any(&v719);
																if v720 {
																	v723 = cat_w(v713, R([vdupq_n_u32(0); 1]));
																	v724 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v725 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v719, splat64(a0 as u64), v93, v723, v724);
																	v727 = ceq_r(v725, splat(0u32 as u32));
																	v728 = and_r(v719, v727);
																	v729 = bsl_r(v728, splat(8u32 as u32), v717);
																	v730 = orr_r(v718, v728);
																	v731 = bic_r(v719, v730);
																	v732 = any(&v731);
																	if v732 {
																		'b133: {
																			v742 = ceq_r(v725, splat(1u32 as u32));
																			v743 = v742;
																			v744 = and_r(v731, v743);
																			v745 = any(&v744);
																			if v745 {
																				v748 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v749 = i78a4b7b1c9f9d31c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v744, a1, a4, v659, v748);
																				v751 = bsl_r(v744, ceq_r(v749, splat(4294967295u32 as u32)), v742);
																				v754 = v751;
																				break 'b133;
																			} else {
																				v754 = v742;
																				break 'b133;
																			}
																		}
																		v755 = v754;
																		v756 = and_r(v731, v755);
																		v757 = bsl_r(v756, splat(if true { u32::MAX } else { 0 }), v692);
																		v759 = ceq_r(v725, splat(6u32 as u32));
																		v760 = and_r(v731, v759);
																		v761 = bsl_r(v760, splat(if true { u32::MAX } else { 0 }), v693);
																		(v735, v736, v737, v738) = (v730, v729, v757, v761);
																		break 'b116;
																	} else {
																		(v735, v736, v737, v738) = (v730, v729, v692, v693);
																		break 'b116;
																	}
																} else {
																	(v735, v736, v737, v738) = (v718, v717, v692, v693);
																	break 'b116;
																}
															}
															v739 = bic_r(v707, v735);
															v740 = any(&v739);
															if v740 {
																v764 = bsl_r(v739, add_r(v689, splat(1u32 as u32)), v689);
																(v688, v689, v690, v691, v692, v693, v694) = (v739, v764, v736, v735, v737, v738, v713);
																continue 'l77;
															} else {
																(v697, v698, v699, v700, v701) = (v735, v736, v737, v738, v713);
																break 'b99;
															}
														} else {
															(v697, v698, v699, v700, v701) = (v691, v690, v692, v693, v694);
															break 'b99;
														}
													} else {
														(v697, v698, v699, v700, v701) = (v691, v690, v692, v693, v694);
														break 'b99;
													}
												}
												v702 = bic_r(v662, v697);
												v703 = any(&v702);
												if v703 {
													'b128: {
														v767 = v666;
														v768 = bic_r(v702, v767);
														v769 = any(&v768);
														if v769 {
															v772 = i5faacd85f1ce78de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v768, a1, v483, v485);
															v773 = bsl_r(v768, v772, splat(4294967295u32 as u32));
															v776 = v773;
															break 'b128;
														} else {
															v776 = splat(4294967295u32 as u32);
															break 'b128;
														}
													}
													'b139: {
														v777 = and_r(v702, v767);
														v778 = any(&v777);
														if v778 {
															(v787, v788, v789) = (v777, splat(0u32 as u32), splat(4294967295u32 as u32));
															'l138: loop {
																'b149: {
																	v790 = any(&v787);
																	if v790 {
																		v811 = clt_r(v788, splat(6u32 as u32));
																		v814 = and_r(v811, ceq_r(v789, splat(4294967295u32 as u32)));
																		v815 = and_r(v787, v814);
																		v816 = any(&v815);
																		if v816 {
																			'b159: {
																				v821 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v788)));
																				v823 = add64(splat64(a1 as u64), cat_w(v821, R([vdupq_n_u32(0); 1])));
																				v824 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v815, v821), 1);
																				v826 = ne64(cat_w(v824, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																				v827 = v826;
																				v828 = and_r(v815, v827);
																				v829 = any(&v828);
																				if v829 {
																					v832 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v828, v821), 1);
																					v835 = bsl_r(v828, eq64(cat_w(v832, R([vdupq_n_u32(0); 1])), v483), v826);
																					v838 = v835;
																					break 'b159;
																				} else {
																					v838 = v826;
																					break 'b159;
																				}
																			}
																			v839 = v838;
																			v840 = and_r(v815, v839);
																			v841 = bsl_r(v840, v788, v789);
																			v842 = bic_r(v815, v697);
																			v843 = any(&v842);
																			if v843 {
																				v846 = bsl_r(v842, add_r(v788, splat(1u32 as u32)), v788);
																				(v787, v788, v789) = (v842, v846, v841);
																				continue 'l138;
																			} else {
																				v792 = v841;
																				break 'b149;
																			}
																		} else {
																			v792 = v789;
																			break 'b149;
																		}
																	} else {
																		v792 = v789;
																		break 'b149;
																	}
																}
																v793 = bic_r(v777, v697);
																v795 = ceq_r(v792, splat(4294967295u32 as u32));
																v796 = and_r(v793, v795);
																v797 = bsl_r(v796, splat(7u32 as u32), v698);
																v798 = orr_r(v697, v796);
																v799 = bic_r(v793, v657);
																v800 = bic_r(v799, v798);
																v802 = orr_r(v699, v700);
																v803 = and_r(v800, v802);
																v804 = bsl_r(v803, splat(5u32 as u32), v797);
																v805 = orr_r(v798, v803);
																v806 = bic_r(v800, v657);
																v807 = bic_r(v806, v805);
																v808 = bsl_r(v807, splat(5u32 as u32), v701);
																v809 = bsl_r(v807, v792, v435);
																(v782, v783, v784, v785) = (v804, v805, v808, v809);
																break 'b139;
															}
														} else {
															(v782, v783, v784, v785) = (v698, v697, v701, v435);
															break 'b139;
														}
													}
													'b152: {
														if v769 {
															v850 = eq64(v479, splat64(v108 as u64));
															v851 = and_r(v768, v850);
															v852 = bic_r(v768, v850);
															v855 = and_r(ceq_r(v453, R([vdupq_n_u32(0); 1])), v699);
															v856 = and_r(v851, v855);
															v857 = bsl_r(v856, splat(4u32 as u32), v782);
															v858 = orr_r(v783, v856);
															v859 = bic_r(v851, v657);
															v860 = bic_r(v859, v858);
															v861 = bic_r(v860, v454);
															v863 = bsl_r(v860, bsl_r(v861, splat(4u32 as u32), splat(1u32 as u32)), v784);
															v865 = ceq_r(v776, splat(4294967295u32 as u32));
															v866 = bic_r(v860, v865);
															v868 = bsl_r(v860, bsl_r(v866, v776, splat(255u32 as u32)), v785);
															v869 = bsl_r(v860, splat(1u32 as u32), splat(0u32 as u32));
															v870 = any(&v852);
															if v870 {
																'b162: {
																	v882 = and_r(v700, v133);
																	v885 = orr_r(v699, and_r(v882, ceq_r(v136, R([vdupq_n_u32(0); 1]))));
																	v886 = v885;
																	v887 = bic_r(v852, v886);
																	v888 = any(&v887);
																	if v888 {
																		'b169: {
																			v891 = v133;
																			v892 = and_r(v887, v891);
																			v893 = any(&v892);
																			if v893 {
																				'b173: {
																					v910 = eq64(v483, v101);
																					v911 = v910;
																					v912 = bic_r(v892, v911);
																					v913 = any(&v912);
																					if v913 {
																						v919 = i654648a1334e406c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v912, a0, v483);
																						v920 = bsl_r(v912, v919, v910);
																						v923 = v920;
																						break 'b173;
																					} else {
																						v923 = v910;
																						break 'b173;
																					}
																				}
																				v924 = bsl_r(v892, v923, v133);
																				v916 = v924;
																				break 'b169;
																			} else {
																				v916 = v133;
																				break 'b169;
																			}
																		}
																		v917 = bsl_r(v887, v916, v885);
																		v896 = v917;
																		break 'b162;
																	} else {
																		v896 = v885;
																		break 'b162;
																	}
																}
																v899 = orr_r(v453, and_r(v896, v436));
																v900 = bic_r(v852, v899);
																v901 = v896;
																v902 = bic_r(v900, v901);
																v905 = bsl_r(v852, bsl_r(v900, bsl_r(v902, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v863);
																v906 = bic_r(v852, v865);
																v908 = bsl_r(v852, bsl_r(v906, v776, splat(255u32 as u32)), v868);
																(v873, v874, v875, v876, v877) = (v858, v905, v908, v869, v857);
																break 'b152;
															} else {
																(v873, v874, v875, v876, v877) = (v858, v863, v868, v869, v857);
																break 'b152;
															}
														} else {
															(v873, v874, v875, v876, v877) = (v783, v784, v785, splat(0u32 as u32), v782);
															break 'b152;
														}
													}
													v878 = bic_r(v702, v657);
													v879 = bic_r(v878, v873);
													v880 = any(&v879);
													if v880 {
														'b172: {
															v926 = ceq_r(v874, splat(1u32 as u32));
															v929 = orr_r(v926, ceq_r(v874, splat(2u32 as u32)));
															v930 = and_r(v879, v929);
															v931 = any(&v930);
															if v931 {
																'b174: {
																	v935 = ceq_r(v776, splat(4294967295u32 as u32));
																	v936 = bic_r(v930, v935);
																	v937 = any(&v936);
																	if v937 {
																		v993 = ceq_r(v776, splat(2u32 as u32));
																		v994 = bic_r(v936, v993);
																		v996 = ceq_r(v776, splat(3u32 as u32));
																		v997 = bic_r(v994, v996);
																		v999 = ceq_r(v776, splat(6u32 as u32));
																		v1000 = bic_r(v997, v999);
																		v1004 = bsl_r(v936, bsl_r(v994, bsl_r(v997, bsl_r(v1000, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1007 = v1004;
																		break 'b174;
																	} else {
																		v1007 = splat(4294967295u32 as u32);
																		break 'b174;
																	}
																}
																'b182: {
																	v1009 = cne_r(v1007, splat(4294967295u32 as u32));
																	v1010 = and_r(v930, v1009);
																	v1011 = any(&v1010);
																	if v1011 {
																		'b186: {
																			v1013 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1015 = i48076d019811fd59(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1010, a0, v93, v97, v1013, v475, cat_w(v1007, R([vdupq_n_u32(0); 1])));
																			v1016 = cne_r(v1015, splat(4294967295u32 as u32));
																			v1017 = v1016;
																			v1018 = and_r(v1010, v1017);
																			v1019 = any(&v1018);
																			if v1019 {
																				v1029 = cat_w(v1015, R([vdupq_n_u32(0); 1]));
																				v1030 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1031 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1018, splat64(a0 as u64), v93, v1029, v1030);
																				v1033 = bsl_r(v1018, ceq_r(v1031, splat(1u32 as u32)), v1016);
																				v1036 = v1033;
																				break 'b186;
																			} else {
																				v1036 = v1016;
																				break 'b186;
																			}
																		}
																		v1037 = v1036;
																		v1038 = and_r(v1010, v1037);
																		v1039 = any(&v1038);
																		if v1039 {
																			v1041 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1042 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			v1043 = i78a4b7b1c9f9d31c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1038, a1, a4, v659, v1042);
																			v1045 = cne_r(v1043, splat(4294967295u32 as u32));
																			v1046 = and_r(v1038, v1045);
																			v1047 = any(&v1046);
																			if v1047 {
																				'b207: {
																					v1052 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1043, splat(1u32 as u32))));
																					v1055 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1046, v1052), 1);
																					v1057 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1055.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1058 = clt_r(v1057, splat(6u32 as u32));
																					v1059 = v1058;
																					v1060 = and_r(v1046, v1059);
																					v1061 = any(&v1060);
																					if v1061 {
																						v1065 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1055.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1067 = ceq_r(v1057, splat(2u32 as u32));
																						v1068 = bic_r(v1060, v1067);
																						v1070 = ceq_r(v1057, splat(3u32 as u32));
																						v1071 = bic_r(v1068, v1070);
																						v1073 = ceq_r(v1057, splat(6u32 as u32));
																						v1074 = bic_r(v1071, v1073);
																						v1079 = bsl_r(v1060, ceq_r(v1065, bsl_r(v1068, bsl_r(v1071, bsl_r(v1074, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1058);
																						v1082 = v1079;
																						break 'b207;
																					} else {
																						v1082 = v1058;
																						break 'b207;
																					}
																				}
																				v1083 = v1082;
																				v1084 = and_r(v1046, v1083);
																				v1085 = bsl_r(v1084, v1055, splat(4294967295u32 as u32));
																				v1022 = v1085;
																				break 'b182;
																			} else {
																				v1022 = splat(4294967295u32 as u32);
																				break 'b182;
																			}
																		} else {
																			v1022 = splat(4294967295u32 as u32);
																			break 'b182;
																		}
																	} else {
																		v1022 = splat(4294967295u32 as u32);
																		break 'b182;
																	}
																}
																'b193: {
																	v1024 = cne_r(v1022, splat(4294967295u32 as u32));
																	v1025 = and_r(v930, v1024);
																	v1026 = bic_r(v930, v1024);
																	v1027 = any(&v1025);
																	if v1027 {
																		v1088 = bsl_r(v1025, and_r(v1022, splat(255u32 as u32)), splat(255u32 as u32));
																		v1091 = v1088;
																		break 'b193;
																	} else {
																		v1091 = splat(255u32 as u32);
																		break 'b193;
																	}
																}
																v1096 = orr_r(ceq_r(and_r(v102, ceq_r(v776, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v453);
																v1097 = and_r(v1026, v1096);
																v1098 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
																v1099 = bsl_r(v1097, v1098, splat(4294967295u32 as u32));
																v1100 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
																v1101 = bsl_r(v1097, v1100, v1091);
																v1102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stj_u32(v1097, add_r(v1102, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v940, v941) = (v1099, v1101);
																break 'b172;
															} else {
																(v940, v941) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b172;
															}
														}
														v943 = add_r(a4, mul_r(splat(4u32 as u32), v659));
														{ let i = words1(v943); stj_u32(v879, v874, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v949 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(1u32 as u32))));
														v951 = add64(splat64(a1 as u64), cat_w(v949, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v949); stj_u32(v879, (lo::<1, 2>(v483)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v956 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(2u32 as u32))));
														{ let i = words1(v956); stj_u32(v879, v485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v962 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(3u32 as u32))));
														v964 = add64(splat64(a1 as u64), cat_w(v962, R([vdupq_n_u32(0); 1])));
														v966 = orr_r(v875, R(core::array::from_fn(|r| vshlq_u32(v676.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v962); stj_u32(v879, orr_r(v966, R(core::array::from_fn(|r| vshlq_u32(v876.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v972 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(4u32 as u32))));
														v974 = add64(splat64(a1 as u64), cat_w(v972, R([vdupq_n_u32(0); 1])));
														v975 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														{ let i = words1(v972); stj_u32(v879, (lo::<1, 2>(v975)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v980 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(5u32 as u32))));
														v982 = add64(splat64(a1 as u64), cat_w(v980, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v980); stj_u32(v879, (lo::<1, 2>(v475)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v987 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(6u32 as u32))));
														{ let i = words1(v987); stj_u32(v879, v940, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1106, v1107, v1108) = (v879, splat(0u32 as u32), splat(0u32 as u32));
														'l175: loop {
															'b185: {
																v1109 = any(&v1106);
																if v1109 {
																	v1128 = clt_r(v1107, v485);
																	v1129 = and_r(v1106, v1128);
																	v1130 = any(&v1129);
																	if v1130 {
																		'b196: {
																			v1133 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1135 = i48076d019811fd59(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1129, a0, v93, v97, v1133, v475, cat_w(v1107, R([vdupq_n_u32(0); 1])));
																			v1136 = cat_w(v1135, R([vdupq_n_u32(0); 1]));
																			v1137 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1138 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1129, splat64(a0 as u64), v93, v1136, v1137);
																			v1139 = add_r(v659, splat(8u32 as u32));
																			v1141 = add_r(v1139, mul_r(splat(4u32 as u32), v1107));
																			v1143 = add_r(a4, mul_r(splat(4u32 as u32), v1141));
																			v1145 = add64(splat64(a1 as u64), cat_w(v1143, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1143); stj_u32(v1129, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1148 = ceq_r(v1138, splat(1u32 as u32));
																			v1149 = and_r(v1129, v1148);
																			v1150 = any(&v1149);
																			if v1150 {
																				v1153 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1154 = i78a4b7b1c9f9d31c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1149, a1, a4, v1141, v1153);
																				v1155 = cne_r(v1154, splat(4294967295u32 as u32));
																				v1158 = and_r(v1155, cge_r(v1154, v659));
																				v1159 = and_r(v1149, v1158);
																				v1160 = bic_r(v1149, v1158);
																				v1161 = bsl_r(v1159, splat(3u32 as u32), v1138);
																				v1164 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(1u32 as u32))));
																				v1166 = add64(splat64(a1 as u64), cat_w(v1164, R([vdupq_n_u32(0); 1])));
																				v1167 = ld_u32(base_on(&v1159, 0u64.wrapping_add((a1 as u64))), ix_on(v1159, v1164), 1);
																				v1168 = bsl_r(v1159, v1167, splat(0u32 as u32));
																				v1169 = any(&v1160);
																				if v1169 {
																					v1212 = v1155;
																					v1213 = and_r(v1160, v1212);
																					v1214 = bic_r(v1160, v1212);
																					v1215 = bsl_r(v1213, splat(2u32 as u32), v1161);
																					v1216 = ld_u32(base_on(&v1213, 0u64.wrapping_add((a1 as u64))), ix_on(v1213, v1164), 1);
																					v1217 = bsl_r(v1213, v1216, v1168);
																					v1218 = any(&v1214);
																					if v1218 {
																						'b208: {
																							v1222 = and_r(v102, cne_r(v776, splat(4294967295u32 as u32)));
																							v1225 = and_r(v1222, ceq_r(v1107, splat(0u32 as u32)));
																							v1226 = and_r(v1214, v1225);
																							v1227 = bic_r(v1214, v1225);
																							v1228 = any(&v1226);
																							if v1228 {
																								v1231 = bsl_r(v1226, splat(65535u32 as u32), v1217);
																								v1234 = v1231;
																								break 'b208;
																							} else {
																								v1234 = v1217;
																								break 'b208;
																							}
																						}
																						v1235 = any(&v1227);
																						if v1235 {
																							v1238 = ceq_r(v776, splat(4294967295u32 as u32));
																							v1239 = bic_r(v1227, v1238);
																							v1242 = orr_r(v941, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1239, v776, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1245 = bsl_r(v1227, orr_r(v1242, R(core::array::from_fn(|r| vshlq_u32(v1107.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1234);
																							(v1172, v1173) = (v1215, v1245);
																							break 'b196;
																						} else {
																							(v1172, v1173) = (v1215, v1234);
																							break 'b196;
																						}
																					} else {
																						(v1172, v1173) = (v1215, v1217);
																						break 'b196;
																					}
																				} else {
																					(v1172, v1173) = (v1161, v1168);
																					break 'b196;
																				}
																			} else {
																				(v1172, v1173) = (v1138, splat(0u32 as u32));
																				break 'b196;
																			}
																		}
																		v1174 = ceq_r(v1172, splat(2u32 as u32));
																		v1176 = orr_r(v1174, ceq_r(v1172, splat(4u32 as u32)));
																		v1179 = orr_r(v1176, ceq_r(v1172, splat(5u32 as u32)));
																		v1180 = and_r(v1129, v1179);
																		v1183 = bsl_r(v1180, orr_r(v1108, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1107.0[r], vdupq_n_u32(31))))))), v1108);
																		{ let i = words1(v1143); stj_u32(v1129, v1172, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1187 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(1u32 as u32))));
																		{ let i = words1(v1187); stj_u32(v1129, v1173, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(2u32 as u32))));
																		v1195 = add64(splat64(a1 as u64), cat_w(v1193, R([vdupq_n_u32(0); 1])));
																		v1196 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1193); stj_u32(v1129, (lo::<1, 2>(v1196)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1201 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(3u32 as u32))));
																		v1203 = add64(splat64(a1 as u64), cat_w(v1201, R([vdupq_n_u32(0); 1])));
																		v1204 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1201); stj_u32(v1129, (lo::<1, 2>(shr64(v1204, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1209 = bic_r(v1129, v873);
																		v1210 = any(&v1209);
																		if v1210 {
																			v1249 = bsl_r(v1209, add_r(v1107, splat(1u32 as u32)), v1107);
																			(v1106, v1107, v1108) = (v1209, v1249, v1183);
																			continue 'l175;
																		} else {
																			v1111 = v1183;
																			break 'b185;
																		}
																	} else {
																		v1111 = v1108;
																		break 'b185;
																	}
																} else {
																	v1111 = v1108;
																	break 'b185;
																}
															}
															v1114 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(7u32 as u32))));
															{ let i = words1(v1114); stj_u32(v879, v1111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1121 = bsl_r(v879, add_r(v659, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v485))), v659);
															v1123 = ne64(v479, splat64(v105 as u64));
															v1124 = and_r(v879, v1123);
															v1125 = bsl_r(v1124, splat(if false { u32::MAX } else { 0 }), v436);
															(v679, v680, v681, v682, v683, v684) = (v873, v1121, v877, v874, v875, v1125);
															break 'b78;
														}
													} else {
														(v679, v680, v681, v682, v683, v684) = (v873, v659, v877, v874, v875, v436);
														break 'b78;
													}
												} else {
													(v679, v680, v681, v682, v683, v684) = (v697, v659, v698, v701, v435, v436);
													break 'b78;
												}
											}
										} else {
											(v679, v680, v681, v682, v683, v684) = (v658, v659, v660, v434, v435, v436);
											break 'b78;
										}
									}
									v685 = bic_r(v447, v679);
									v686 = any(&v685);
									if v686 {
										v1253 = bsl_r(v685, add_r(v429, splat(1u32 as u32)), v429);
										(v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v685, v1253, v470, v680, v679, v681, v682, v683, v684);
										continue 'l29;
									} else {
										(v439, v440, v441) = (v679, v680, v681);
										break 'b41;
									}
								} else {
									(v439, v440, v441) = (v432, v431, v433);
									break 'b41;
								}
							} else {
								(v439, v440, v441) = (v432, v431, v433);
								break 'b41;
							}
						}
						v442 = bic_r(v281, v439);
						v443 = any(&v442);
						if v443 {
							'b61: {
								v1256 = and_r(v442, v168);
								v1257 = any(&v1256);
								if v1257 {
									v1261 = add_r(a4, mul_r(splat(4u32 as u32), v440));
									{ let i = words1(v1261); stj_u32(v1256, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1267 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
									{ let i = words1(v1267); stj_u32(v1256, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1273 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
									{ let i = words1(v1273); stj_u32(v1256, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1279 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
									{ let i = words1(v1279); stj_u32(v1256, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1285 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
									{ let i = words1(v1285); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1291 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
									{ let i = words1(v1291); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1297 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
									{ let i = words1(v1297); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1303 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
									{ let i = words1(v1303); stj_u32(v1256, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1307 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
									{ let i = words1(v180); stj_u32(v1256, v1307, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1309 = bsl_r(v1256, splat(0u32 as u32), v441);
									v1310 = orr_r(v439, v1256);
									(v1313, v1314) = (v1310, v1309);
									break 'b61;
								} else {
									(v1313, v1314) = (v439, v441);
									break 'b61;
								}
							}
							v1315 = bic_r(v442, v1313);
							v1316 = any(&v1315);
							if v1316 {
								v1319 = add_r(a4, mul_r(splat(4u32 as u32), v440));
								{ let i = words1(v1319); stj_u32(v1315, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1325 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
								{ let i = words1(v1325); stj_u32(v1315, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1331 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
								{ let i = words1(v1331); stj_u32(v1315, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1337 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
								{ let i = words1(v1337); stj_u32(v1315, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1343 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
								{ let i = words1(v1343); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1349 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
								{ let i = words1(v1349); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1355 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
								{ let i = words1(v1355); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1361, v1362, v1363, v1364, v1365) = (v1315, splat(0u32 as u32), v1314, v1313, splat(0u32 as u32));
								'l73: loop {
									'b92: {
										v1366 = any(&v1361);
										if v1366 {
											v1375 = clt_r(v1362, v138);
											v1376 = and_r(v1361, v1375);
											v1377 = any(&v1376);
											if v1377 {
												'b112: {
													v1381 = i48076d019811fd59(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1376, a0, v93, v97, splat64(v137 as u64), splat64(v137 as u64), cat_w(v1362, R([vdupq_n_u32(0); 1])));
													v1383 = ceq_r(v1381, splat(4294967295u32 as u32));
													v1384 = and_r(v1376, v1383);
													v1385 = bsl_r(v1384, splat(8u32 as u32), v1363);
													v1386 = orr_r(v1364, v1384);
													v1387 = bic_r(v1376, v1386);
													v1388 = any(&v1387);
													if v1388 {
														'b119: {
															v1391 = cat_w(v1381, R([vdupq_n_u32(0); 1]));
															v1392 = fla((cx.fp as u64).wrapping_add(13824), 8);
															v1393 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1387, splat64(a0 as u64), v93, v1391, v1392);
															v1394 = add_r(v440, splat(8u32 as u32));
															v1396 = add_r(v1394, mul_r(splat(4u32 as u32), v1362));
															v1398 = ceq_r(v1393, splat(1u32 as u32));
															v1399 = and_r(v1387, v1398);
															v1400 = bic_r(v1387, v1398);
															v1401 = any(&v1399);
															if v1401 {
																v1410 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v1411 = i78a4b7b1c9f9d31c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1399, a1, a4, v440, v1410);
																v1413 = ceq_r(v1411, splat(4294967295u32 as u32));
																v1414 = and_r(v1399, v1413);
																v1415 = bsl_r(v1414, splat(6u32 as u32), v1385);
																v1416 = orr_r(v1386, v1414);
																v1417 = bic_r(v1399, v1416);
																v1418 = bsl_r(v1417, splat(2u32 as u32), v1393);
																v1421 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1411, splat(1u32 as u32))));
																v1424 = ld_u32(base_on(&v1417, 0u64.wrapping_add((a1 as u64))), ix_on(v1417, v1421), 1);
																v1425 = bsl_r(v1417, v1424, splat(0u32 as u32));
																(v1428, v1429, v1430, v1431) = (v1418, v1415, v1416, v1425);
																break 'b119;
															} else {
																(v1428, v1429, v1430, v1431) = (v1393, v1385, v1386, splat(0u32 as u32));
																break 'b119;
															}
														}
														v1433 = ceq_r(v1428, splat(6u32 as u32));
														v1434 = and_r(v1400, v1433);
														v1435 = bic_r(v1400, v1433);
														v1436 = bsl_r(v1434, splat(6u32 as u32), v1429);
														v1437 = orr_r(v1430, v1434);
														v1439 = ceq_r(v1428, splat(0u32 as u32));
														v1440 = and_r(v1435, v1439);
														v1441 = bsl_r(v1440, splat(8u32 as u32), v1436);
														v1442 = orr_r(v1437, v1440);
														v1443 = bic_r(v1387, v1442);
														v1444 = any(&v1443);
														if v1444 {
															v1448 = bsl_r(v1443, orr_r(v1365, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1362.0[r], vdupq_n_u32(31))))))), v1365);
															v1450 = add_r(a4, mul_r(splat(4u32 as u32), v1396));
															{ let i = words1(v1450); stj_u32(v1443, v1428, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(1u32 as u32))));
															{ let i = words1(v1456); stj_u32(v1443, v1431, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1462 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(2u32 as u32))));
															v1464 = add64(splat64(a1 as u64), cat_w(v1462, R([vdupq_n_u32(0); 1])));
															v1465 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1462); stj_u32(v1443, (lo::<1, 2>(v1465)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1470 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(3u32 as u32))));
															v1472 = add64(splat64(a1 as u64), cat_w(v1470, R([vdupq_n_u32(0); 1])));
															v1473 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1470); stj_u32(v1443, (lo::<1, 2>(shr64(v1473, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1404, v1405, v1406) = (v1442, v1441, v1448);
															break 'b112;
														} else {
															(v1404, v1405, v1406) = (v1442, v1441, v1365);
															break 'b112;
														}
													} else {
														(v1404, v1405, v1406) = (v1386, v1385, v1365);
														break 'b112;
													}
												}
												v1407 = bic_r(v1376, v1404);
												v1408 = any(&v1407);
												if v1408 {
													v1481 = bsl_r(v1407, add_r(v1362, splat(1u32 as u32)), v1362);
													(v1361, v1362, v1363, v1364, v1365) = (v1407, v1481, v1405, v1404, v1406);
													continue 'l73;
												} else {
													(v1368, v1369, v1370) = (v1404, v1406, v1405);
													break 'b92;
												}
											} else {
												(v1368, v1369, v1370) = (v1364, v1365, v1363);
												break 'b92;
											}
										} else {
											(v1368, v1369, v1370) = (v1364, v1365, v1363);
											break 'b92;
										}
									}
									v1371 = bic_r(v1315, v1368);
									v1372 = any(&v1371);
									if v1372 {
										v1486 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
										{ let i = words1(v1486); stj_u32(v1371, v1369, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1490 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
										{ let i = words1(v180); stj_u32(v1371, v1490, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1492 = bsl_r(v1371, splat(0u32 as u32), v1370);
										v117 = v1492;
										break 'b10;
									} else {
										v117 = v1370;
										break 'b10;
									}
								}
							} else {
								v117 = v1314;
								break 'b10;
							}
						} else {
							v117 = v441;
							break 'b10;
						}
					}
				} else {
					v117 = v279;
					break 'b10;
				}
			}
		} else {
			v117 = splat(0u32 as u32);
			break 'b10;
		}
	}
	return v117;
}

/// `wave_map_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00b1a747fd8307c7(cx: Cx) {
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	if9f86743e23f0a08(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00b8d32773c15635(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

