//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_rank_inner`, called.
pub(super) unsafe fn ic1579269d045015c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v4: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	v4 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v4, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v4, v92);
		v94 = bic_r(v4, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v107 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i3d72772757c8c659(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v61, v64);
			v109 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v94, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v94, 144);
			v113 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v114 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v113);
			v115 = ie4fe79b120927e2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106);
			v116 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v118 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v94) as u64 * 144)) as *const u32).read_unaligned();
			v119 = i5af89b17e56da967(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106, v118, v75);
			v121 = add_r(v115, mul_r(splat(4u32 as u32), v119));
			v123 = add64(splat64(v114 as u64), cat_w(v121, R([vdupq_n_u32(0); 2])));
			v124 = fla((cx.fp as u64).wrapping_add(20012), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
			{ let i = words2(v121); stj_u32(v94, add_r(v125, v75), |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `po_line`, called.
pub(super) unsafe fn ic1c49d156ec7a5f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v151: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v164: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v278: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v280: R<2>;
	let mut v196: u32;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v197: bool;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v325: R<2>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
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
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words2(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
			{ let i = words2(v86); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
			i1d914cdac87954f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, a3, a2, a5, v47);
			v99 = fla((cx.fp as u64).wrapping_add(31232), 64);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v93, 64);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12288), &v93, 64);
			v103 = ceq_r(v53, splat(4294967295u32 as u32));
			v104 = bic_r(v93, v103);
			v107 = bsl_w(v104, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v53, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v108 = add_r(v49, splat(420u32 as u32));
			v111 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v108), 1);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 2]));
			v114 = eq64(v112, splat64(0u64 as u64));
			v115 = and_r(v93, v114);
			v116 = bsl_w(v115, splat64(1u64 as u64), v112);
			v117 = fla((cx.fp as u64).wrapping_add(14848), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v119 = fla((cx.fp as u64).wrapping_add(15104), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v121 = fla((cx.fp as u64).wrapping_add(15360), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v123 = fla((cx.fp as u64).wrapping_add(15616), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v125 = fla((cx.fp as u64).wrapping_add(16128), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v127 = fla((cx.fp as u64).wrapping_add(16384), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v129 = fla((cx.fp as u64).wrapping_add(16640), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v131 = fla((cx.fp as u64).wrapping_add(16896), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v133 = fla((cx.fp as u64).wrapping_add(17152), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v135 = fla((cx.fp as u64).wrapping_add(17408), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v137 = fla((cx.fp as u64).wrapping_add(17664), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v139 = fla((cx.fp as u64).wrapping_add(17920), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			if ((a6 != 0u64)) {
				ie3a99a40cc19eb4f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a2, v49, a6, a5);
				v151 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v146 = ifb6db2057e1920a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, splat64(a0 as u64), v96, v107, splat(0u32 as u32), v119, v133, splat64(a2 as u64), false, v127);
					v147 = v146;
					v148 = and_r(v93, v147);
					v149 = any(&v148);
					if v149 {
						v179 = ifb6db2057e1920a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v148, splat64(a0 as u64), v96, v107, splat(1u32 as u32), v121, v135, splat64(a2 as u64), false, v129);
						v180 = bsl_r(v148, v179, v146);
						v183 = v180;
						break 'b12;
					} else {
						v183 = v146;
						break 'b12;
					}
				}
				'b20: {
					v184 = ceq_r(v146, R([vdupq_n_u32(0); 2]));
					v187 = orr_r(v184, ceq_r(v183, R([vdupq_n_u32(0); 2])));
					v188 = and_r(v93, v187);
					v189 = bic_r(v93, v187);
					v190 = any(&v188);
					if v190 {
						ibfa429f3e0cb4575(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, a2, v49);
						{ let i = words2(iota(0)); stj_u64(v188, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
						v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(4 * r))));
						v200 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(4 * r))));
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
						v215 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(4 * r))));
						v216 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(4 * r))));
						v217 = bsl_r(v209, v216, v215);
						v219 = bsl_r(v189, bsl_r(v209, splat(1u32 as u32), splat(2u32 as u32)), splat(v196 as u32));
						v220 = ceq_r(v69, splat(2u32 as u32));
						v221 = v220;
						v222 = bic_r(v189, v221);
						v223 = any(&v222);
						if v223 {
							v226 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
							v228 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v222, shr64(v226, (16u64 as u32) % 64), v116);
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
							v240 = i4ee80781266f8916(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, splat64(a0 as u64), v96, v107, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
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
							v249 = ifb6db2057e1920a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, splat64(a0 as u64), v96, v107, splat(2u32 as u32), v123, v137, splat64(a2 as u64), false, v131);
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
							v258 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17664)) as *const u32).add(4 * r))));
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
					v273 = ifb6db2057e1920a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, splat64(a0 as u64), v96, v107, v271, v117, v139, splat64(a2 as u64), true, v125);
					v151 = v272;
					break 'b8;
				} else {
					v151 = splat(v196 as u32);
					break 'b8;
				}
			}
		}
		v152 = add_r(v49, splat(0u32 as u32));
		v154 = add64(splat64(a2 as u64), cat_w(v152, R([vdupq_n_u32(0); 2])));
		v155 = ld64n((cx.fp as u64).wrapping_add(14848) as u64);
		{ let i = words2(v152); stj_u64(v93, shr64(v155, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v158 = add_r(v49, splat(8u32 as u32));
		v160 = add64(splat64(a2 as u64), cat_w(v158, R([vdupq_n_u32(0); 2])));
		v161 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
		{ let i = words2(v158); stj_u64(v93, shr64(v161, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v164 = add_r(v49, splat(16u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v164); stj_u32(v93, v151, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v168 = add_r(v49, splat(20u32 as u32));
		v170 = add64(splat64(a2 as u64), cat_w(v168, R([vdupq_n_u32(0); 2])));
		v171 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(16128)) as *const u32).add(4 * r))));
		{ let i = words2(v168); stj_u32(v93, v171, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v173 = add_r(v47, splat(44u32 as u32));
		v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 2])));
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
				v283 = add64(splat64(a1 as u64), cat_w(v281, R([vdupq_n_u32(0); 2])));
				v284 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
				v285 = and_r(v284, splat(16777216u32 as u32));
				v286 = add_r(v49, splat(24u32 as u32));
				v287 = iff95e213e45b060e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, v61, v65, v47, a2, v286, true);
				v289 = cne_r(v287, splat(0u32 as u32));
				v290 = and_r(v93, v289);
				v291 = any(&v290);
				if v291 {
					v320 = iff95e213e45b060e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v290, a0, a1, v61, v65, v47, a2, v286, false);
					{ let i = words2(v164); stj_u32(v290, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words2(v173); stj_u32(v93, v176, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v325 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
			{ let i = words2(v281); stj_u32(v93, orr_r(v325, v285), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_encplan`'s chunk of every lane.
pub(super) unsafe fn ic1d3affe586369c9(cx: Cx) {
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
	if0146984107f3959(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_runs_end`, called.
pub(super) unsafe fn ic2489a6b80268fe5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i8760d7083dbadf09(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn ic284d5a0d2944b9b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i08408ede27728d16(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i50b6a7ce65031cda(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `clif_col_at`, called.
pub(super) unsafe fn ic289ab779ac8d4e9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `order_passes_items_n`, called.
pub(super) unsafe fn ic2a7188c512b0ea9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(7424), 144);
		v7 = fla((cx.fp as u64).wrapping_add(12032), 144);
		i3d72772757c8c659(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = fla((cx.fp as u64).wrapping_add(31744), 144);
		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(31744), &v0, 144);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(12032), &v0, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = fla((cx.fp as u64).wrapping_add(7560), 144);
		v16 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla((cx.fp as u64).wrapping_add(7552), 144);
			v22 = ld_u32(((cx.fp as u64).wrapping_add(7552)) as *const u8, iota(0), 144);
			v23 = fla((cx.fp as u64).wrapping_add(7532), 144);
			v24 = ld_u32(((cx.fp as u64).wrapping_add(7532)) as *const u8, iota(0), 144);
			v27 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v18, v22), 1);
			v29 = clt_r(v27, v24);
			v30 = bic_r(v18, v29);
			v32 = bsl_r(v18, bsl_r(v30, splat(0u32 as u32), v24), splat(0u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `sk_label_add`, called.
pub(super) unsafe fn ic2a7e8c5c2733d47(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: R<2>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i25043b7f8aa4ed06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v26, a0, a1);
					v42 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					i8ec0376e3cec7632(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0);
					v54 = i25043b7f8aa4ed06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words2(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words2(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `wv_adder`, called.
pub(super) unsafe fn ic32a0fe76b389615(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v56: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(v25, v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = i068f508edfe86a40(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v56 = bsl_r(v51, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v51, v56, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `wave_head_size_items`'s chunk of every lane.
pub(super) unsafe fn ic335bac89a95cc79(cx: Cx) {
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
	i75d27951d44a9938(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_sketch`'s chunk of every lane.
pub(super) unsafe fn ic33fc1fcfa3fefe0(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i9a3121bf3eb710e2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_walk`, called.
pub(super) unsafe fn ic351da81cff112df(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v57: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: u64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v178: i64;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v276: i64;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v314: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v374: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v347: i64;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: R<4>;
	let mut v409: i64;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v600: i64;
	let mut v601: R<4>;
	let mut v602: i64;
	let mut v604: i64;
	let mut v605: R<4>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v613: bool;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v460: bool;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v473: i64;
	let mut v474: R<4>;
	let mut v475: i64;
	let mut v477: i64;
	let mut v478: R<4>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v583: i64;
	let mut v584: R<4>;
	let mut v585: i64;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v643: i64;
	let mut v644: R<4>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v519: i64;
	let mut v520: R<4>;
	let mut v521: i64;
	let mut v523: i64;
	let mut v524: R<4>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v532: bool;
	let mut v661: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: u32;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v562: i64;
	let mut v563: R<4>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v580: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v53 = i548ce8d8241b6813(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v53 {
			v55 = i9359678644a4b2f2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i56fd61b9d6aaf369(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v11);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v94, a0, v79);
								v103 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i8aa7ea35888eb386(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v112, a0, a2, v79);
									v117 = bsl_r(v112, v116, v79);
									(v78, v79, v80, v81) = (v112, v117, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v121 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v122 = orr_r(v67, v89);
							(v125, v126) = (v122, v121);
							break 'b19;
						} else {
							(v125, v126) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v127 = bic_r(v86, v125);
					v128 = any(&v127);
					if v128 {
						'b24: {
							v130 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v127, a0, v85, 29u32);
							v132 = cne_r(v130, splat(4294967295u32 as u32));
							v133 = and_r(v127, v132);
							v134 = any(&v133);
							if v134 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v85)[last(&v133)] as u32));
								v138 = bsl_r(v133, splat(6u32 as u32), v126);
								v139 = orr_r(v125, v133);
								(v142, v143) = (v139, v138);
								break 'b24;
							} else {
								(v142, v143) = (v125, v126);
								break 'b24;
							}
						}
						v144 = bic_r(v127, v142);
						v145 = any(&v144);
						if v145 {
							'b29: {
								v147 = i267278803e6458b2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v144, a0, a2, 28u32);
								v149 = cne_r(v147, splat(4294967295u32 as u32));
								v150 = and_r(v144, v149);
								v151 = any(&v150);
								if v151 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v155 = bsl_r(v150, splat(7u32 as u32), v143);
									v156 = orr_r(v142, v150);
									(v159, v160) = (v156, v155);
									break 'b29;
								} else {
									(v159, v160) = (v142, v143);
									break 'b29;
								}
							}
							v161 = bic_r(v144, v159);
							v162 = any(&v161);
							if v162 {
								v164 = (cx.fp as u64).wrapping_add(1792);
								v165 = ie8426316093c9222(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v161, a0, v85, v164, a3);
								v167 = cne_r(v165, splat(4294967295u32 as u32));
								v168 = and_r(v161, v167);
								v169 = bsl_r(v168, v165, v160);
								v170 = orr_r(v159, v168);
								v171 = bic_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b36: {
										v175 = a0.wrapping_add(176u64);
										v176 = (((v175 as u64)) as *const i64).read_unaligned();
										v177 = (a2 as i64);
										v178 = (((v164 as u64)) as *const i64).read_unaligned();
										id9267f57bbb9cfde(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a1, 0u32, splat64(v176 as u64), splat64(v177 as u64), splat64(v178 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v180 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a0, v85, 30u32);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v171, v182);
										v184 = any(&v183);
										if v184 {
											v187 = i8cd8f6d4ca32da05(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v183, a0, a1, a2, (-1i64 as i32), v180, a3);
											v189 = cne_r(v187, splat(4294967295u32 as u32));
											v190 = and_r(v183, v189);
											v191 = bsl_r(v190, v187, v169);
											v192 = orr_r(v170, v190);
											(v195, v196) = (v192, v191);
											break 'b36;
										} else {
											(v195, v196) = (v170, v169);
											break 'b36;
										}
									}
									v197 = bic_r(v171, v195);
									v198 = any(&v197);
									if v198 {
										v200 = i267278803e6458b2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a2, 27u32);
										v202 = ceq_r(v200, splat(4294967295u32 as u32));
										v203 = and_r(v197, v202);
										v204 = bsl_r(v203, splat(4294967295u32 as u32), v196);
										v205 = orr_r(v195, v203);
										v206 = bic_r(v197, v205);
										v207 = any(&v206);
										if v207 {
											'b43: {
												v210 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v206, a0, v200);
												v213 = cne_r(and_r(v210, splat(65535u32 as u32)), splat(23u32 as u32));
												v214 = and_r(v206, v213);
												v215 = any(&v214);
												if v215 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v200)[last(&v214)] as u32));
													v219 = bsl_r(v214, splat(8u32 as u32), v204);
													v220 = orr_r(v205, v214);
													(v223, v224) = (v220, v219);
													break 'b43;
												} else {
													(v223, v224) = (v205, v204);
													break 'b43;
												}
											}
											v225 = bic_r(v206, v223);
											v226 = any(&v225);
											if v226 {
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = (((v71 as u64)) as *const u64).read_unaligned();
												v230 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v225, v228, v73, v229, v200);
												(v233, v234, v235, v236, v237) = (v225, v230, v223, splat((0i64 as i32) as u32), v224);
												'l46: loop {
													'b51: {
														v238 = any(&v233);
														if v238 {
															v246 = cne_r(v234, splat(4294967295u32 as u32));
															v247 = and_r(v233, v246);
															v248 = any(&v247);
															if v248 {
																'b56: {
																	v251 = i39171da231cefe6e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v247, a0, v234);
																	v253 = ceq_r(v251, R([vdupq_n_u32(0); 2]));
																	v254 = and_r(v247, v253);
																	v255 = bic_r(v247, v254);
																	v256 = bic_r(v255, v235);
																	v257 = any(&v256);
																	if v257 {
																		'b57: {
																			v260 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v256, a0, v234);
																			v261 = and_r(v260, splat(65535u32 as u32));
																			v263 = ceq_r(v261, splat(25u32 as u32));
																			v264 = and_r(v256, v263);
																			v265 = bic_r(v256, v263);
																			v266 = any(&v264);
																			if v266 {
																				v276 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v277 = i2a8e5d51fe7090c7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v264, a0, a1, a2, v236, v276, v234, a3);
																				v279 = cne_r(v277, splat(4294967295u32 as u32));
																				v280 = and_r(v264, v279);
																				v281 = bsl_r(v280, v277, v237);
																				v282 = orr_r(v235, v280);
																				(v285, v286) = (v281, v282);
																				break 'b57;
																			} else {
																				(v285, v286) = (v237, v235);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v287 = any(&v265);
																			if v287 {
																				'b67: {
																					v290 = ceq_r(v261, splat(26u32 as u32));
																					v291 = and_r(v265, v290);
																					v292 = bic_r(v265, v290);
																					v293 = any(&v291);
																					if v293 {
																						'b68: {
																							v305 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v291, a0, v234, 33u32);
																							v307 = ceq_r(v305, splat(4294967295u32 as u32));
																							v308 = and_r(v291, v307);
																							v309 = any(&v308);
																							if v309 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v308)] as u32));
																								v317 = bsl_r(v308, splat(9u32 as u32), v285);
																								v318 = orr_r(v286, v308);
																								(v321, v322) = (v318, v317);
																								break 'b68;
																							} else {
																								(v321, v322) = (v286, v285);
																								break 'b68;
																							}
																						}
																						v323 = bic_r(v291, v254);
																						v324 = bic_r(v323, v321);
																						v325 = any(&v324);
																						if v325 {
																							'b80: {
																								v327 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v324, a0, v305);
																								v330 = cne_r(and_r(v327, splat(65535u32 as u32)), splat(25u32 as u32));
																								v331 = and_r(v324, v330);
																								v332 = any(&v331);
																								if v332 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v305)[last(&v331)] as u32));
																									v336 = bsl_r(v331, splat(10u32 as u32), v322);
																									v337 = orr_r(v321, v331);
																									(v340, v341) = (v337, v336);
																									break 'b80;
																								} else {
																									(v340, v341) = (v321, v322);
																									break 'b80;
																								}
																							}
																							v342 = bic_r(v324, v254);
																							v343 = bic_r(v342, v340);
																							v344 = any(&v343);
																							if v344 {
																								v347 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v348 = i2a8e5d51fe7090c7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v343, a0, a1, a2, v236, v347, v305, a3);
																								v350 = cne_r(v348, splat(4294967295u32 as u32));
																								v351 = and_r(v343, v350);
																								v352 = bsl_r(v351, v348, v341);
																								v353 = orr_r(v340, v351);
																								(v312, v313) = (v352, v353);
																								break 'b67;
																							} else {
																								(v312, v313) = (v341, v340);
																								break 'b67;
																							}
																						} else {
																							(v312, v313) = (v322, v321);
																							break 'b67;
																						}
																					} else {
																						(v312, v313) = (v285, v286);
																						break 'b67;
																					}
																				}
																				v314 = any(&v292);
																				if v314 {
																					'b79: {
																						v357 = ceq_r(v261, splat(27u32 as u32));
																						v358 = and_r(v292, v357);
																						v359 = bic_r(v292, v357);
																						v360 = any(&v358);
																						if v360 {
																							'b81: {
																								v363 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v358, a0, v234, 35u32);
																								v365 = ceq_r(v363, splat(4294967295u32 as u32));
																								v366 = and_r(v358, v365);
																								v367 = any(&v366);
																								if v367 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v366)] as u32));
																									v377 = bsl_r(v366, splat(11u32 as u32), v312);
																									v378 = orr_r(v313, v366);
																									(v381, v382) = (v378, v377);
																									break 'b81;
																								} else {
																									(v381, v382) = (v313, v312);
																									break 'b81;
																								}
																							}
																							v383 = bic_r(v358, v254);
																							v384 = bic_r(v383, v381);
																							v385 = any(&v384);
																							if v385 {
																								'b90: {
																									v387 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, a0, v234, 36u32);
																									v389 = ceq_r(v387, splat(4294967295u32 as u32));
																									v390 = bic_r(v384, v389);
																									v391 = any(&v390);
																									if v391 {
																										v394 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v390, a0, v387);
																										v396 = bsl_r(v390, and_r(v394, splat(65535u32 as u32)), splat(0u32 as u32));
																										v399 = v396;
																										break 'b90;
																									} else {
																										v399 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v400 = ceq_r(v399, splat(31u32 as u32));
																									v402 = orr_r(v400, ceq_r(v399, splat(32u32 as u32)));
																									v403 = v402;
																									v404 = and_r(v384, v403);
																									v405 = any(&v404);
																									if v405 {
																										v407 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v404, a0, v363);
																										v409 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v411 = bsl_r(v404, eq64(v407, splat64(v409 as u64)), v402);
																										v414 = v411;
																										break 'b93;
																									} else {
																										v414 = v402;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v415 = v414;
																									v416 = and_r(v384, v415);
																									v417 = any(&v416);
																									if v417 {
																										'b99: {
																											v419 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v416, a0, v234, 34u32);
																											v421 = ceq_r(v419, splat(4294967295u32 as u32));
																											v422 = and_r(v416, v421);
																											v423 = any(&v422);
																											if v423 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v422)] as u32));
																												v435 = bsl_r(v422, splat(12u32 as u32), v382);
																												v436 = orr_r(v381, v422);
																												(v439, v440) = (v436, v435);
																												break 'b99;
																											} else {
																												(v439, v440) = (v381, v382);
																												break 'b99;
																											}
																										}
																										v441 = bic_r(v416, v254);
																										v442 = bic_r(v441, v439);
																										v443 = any(&v442);
																										if v443 {
																											'b111: {
																												v445 = v400;
																												v446 = and_r(v442, v445);
																												v447 = bic_r(v442, v445);
																												v448 = any(&v446);
																												if v448 {
																													'b114: {
																														v451 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v446, a0, v387, 39u32);
																														v453 = ceq_r(v451, splat(4294967295u32 as u32));
																														v454 = and_r(v446, v453);
																														v455 = any(&v454);
																														if v455 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v454)] as u32));
																															v463 = bsl_r(v454, splat(16u32 as u32), v440);
																															v464 = orr_r(v439, v454);
																															(v467, v468) = (v464, v463);
																															break 'b114;
																														} else {
																															(v467, v468) = (v439, v440);
																															break 'b114;
																														}
																													}
																													v469 = bic_r(v446, v254);
																													v470 = bic_r(v469, v467);
																													v471 = any(&v470);
																													if v471 {
																														v473 = (((v175 as u64)) as *const i64).read_unaligned();
																														v474 = sx64(v236);
																														v475 = ((-1i64 as i32) as i64);
																														v477 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v478 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v451);
																														ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a1, 1u32, v473, v177, v474, v475, v477, v478);
																														v480 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v387, 30u32);
																														v482 = cne_r(v480, splat(4294967295u32 as u32));
																														v483 = and_r(v470, v482);
																														v484 = any(&v483);
																														if v484 {
																															v487 = ibb430979a07e3b1a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v483, a0, a1, a2, v236, v480, a3);
																															v489 = cne_r(v487, splat(4294967295u32 as u32));
																															v490 = and_r(v483, v489);
																															v491 = bsl_r(v490, v487, v468);
																															v492 = orr_r(v467, v490);
																															(v458, v459) = (v491, v492);
																															break 'b111;
																														} else {
																															(v458, v459) = (v468, v467);
																															break 'b111;
																														}
																													} else {
																														(v458, v459) = (v468, v467);
																														break 'b111;
																													}
																												} else {
																													(v458, v459) = (v440, v439);
																													break 'b111;
																												}
																											}
																											'b123: {
																												v460 = any(&v447);
																												if v460 {
																													'b127: {
																														v495 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v447, a0, v387, 35u32);
																														v497 = ceq_r(v495, splat(4294967295u32 as u32));
																														v498 = and_r(v447, v497);
																														v499 = any(&v498);
																														if v499 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v498)] as u32));
																															v509 = bsl_r(v498, splat(17u32 as u32), v458);
																															v510 = orr_r(v459, v498);
																															(v513, v514) = (v510, v509);
																															break 'b127;
																														} else {
																															(v513, v514) = (v459, v458);
																															break 'b127;
																														}
																													}
																													v515 = bic_r(v447, v254);
																													v516 = bic_r(v515, v513);
																													v517 = any(&v516);
																													if v517 {
																														v519 = (((v175 as u64)) as *const i64).read_unaligned();
																														v520 = sx64(v236);
																														v521 = ((-1i64 as i32) as i64);
																														v523 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v524 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a0, v495);
																														ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a1, 1u32, v519, v177, v520, v521, v523, v524);
																														(v528, v529, v530, v531) = (v516, splat(0u32 as u32), v514, v513);
																														'l135: loop {
																															v532 = any(&v528);
																															if v532 {
																																v535 = clt_r(v529, splat(2u32 as u32));
																																v536 = and_r(v528, v535);
																																v537 = any(&v536);
																																if v537 {
																																	'b144: {
																																		v541 = ceq_r(v529, splat(0u32 as u32));
																																		v542 = bic_r(v536, v541);
																																		v544 = (words2(bsl_r(v542, splat(36u32 as u32), splat(34u32 as u32)))[first(&v536) & 7] as u32);
																																		v545 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v536, a0, v387, v544);
																																		v547 = ceq_r(v545, splat(4294967295u32 as u32));
																																		v548 = and_r(v536, v547);
																																		v549 = any(&v548);
																																		if v549 {
																																			(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v548)] as u32));
																																			v553 = bsl_r(v548, splat(18u32 as u32), v530);
																																			v554 = orr_r(v531, v548);
																																			(v557, v558) = (v554, v553);
																																			break 'b144;
																																		} else {
																																			(v557, v558) = (v531, v530);
																																			break 'b144;
																																		}
																																	}
																																	'b147: {
																																		v559 = bic_r(v536, v557);
																																		v560 = any(&v559);
																																		if v560 {
																																			v562 = (((v175 as u64)) as *const i64).read_unaligned();
																																			v563 = cat_w(v529, R([vdupq_n_u32(0); 2]));
																																			ic6b7d10986fec2be(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a1, 2u32, v562, v177, v520, v521, v563, cat_w(v545, R([vdupq_n_u32(0); 2])));
																																			v566 = i5157047f752da76b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a0, a1, v545, a3);
																																			v568 = cne_r(v566, splat(4294967295u32 as u32));
																																			v569 = and_r(v559, v568);
																																			v570 = bsl_r(v569, v566, v558);
																																			v571 = orr_r(v557, v569);
																																			(v574, v575) = (v571, v570);
																																			break 'b147;
																																		} else {
																																			(v574, v575) = (v557, v558);
																																			break 'b147;
																																		}
																																	}
																																	v576 = bic_r(v536, v574);
																																	v577 = any(&v576);
																																	if v577 {
																																		v580 = bsl_r(v576, add_r(v529, splat(1u32 as u32)), v529);
																																		(v528, v529, v530, v531) = (v576, v580, v575, v574);
																																		continue 'l135;
																																	} else {
																																		(v502, v503) = (v574, v575);
																																		break 'b123;
																																	}
																																} else {
																																	(v502, v503) = (v531, v530);
																																	break 'b123;
																																}
																															} else {
																																(v502, v503) = (v531, v530);
																																break 'b123;
																															}
																														}
																													} else {
																														(v502, v503) = (v513, v514);
																														break 'b123;
																													}
																												} else {
																													(v502, v503) = (v459, v458);
																													break 'b123;
																												}
																											}
																											v504 = bic_r(v442, v254);
																											v505 = bic_r(v504, v502);
																											v506 = any(&v505);
																											if v506 {
																												v583 = (((v175 as u64)) as *const i64).read_unaligned();
																												v584 = sx64(v236);
																												v585 = ((-1i64 as i32) as i64);
																												ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a1, 2u32, v583, v177, v584, v585, v585, cat_w(v419, R([vdupq_n_u32(0); 2])));
																												v588 = i5157047f752da76b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a0, a1, v419, a3);
																												v590 = cne_r(v588, splat(4294967295u32 as u32));
																												v591 = and_r(v505, v590);
																												v592 = bsl_r(v591, v588, v503);
																												v593 = orr_r(v502, v591);
																												v594 = bic_r(v505, v593);
																												v596 = bsl_r(v594, add_r(v236, splat((1i64 as i32) as u32)), v236);
																												v597 = orr_r(v254, v594);
																												(v426, v427, v428, v429) = (v597, v593, v596, v592);
																												break 'b98;
																											} else {
																												(v426, v427, v428, v429) = (v254, v502, v236, v503);
																												break 'b98;
																											}
																										} else {
																											(v426, v427, v428, v429) = (v254, v439, v236, v440);
																											break 'b98;
																										}
																									} else {
																										(v426, v427, v428, v429) = (v254, v381, v236, v382);
																										break 'b98;
																									}
																								}
																								v430 = bic_r(v384, v426);
																								v431 = bic_r(v430, v427);
																								v432 = any(&v431);
																								if v432 {
																									v600 = (((v175 as u64)) as *const i64).read_unaligned();
																									v601 = sx64(v428);
																									v602 = ((-1i64 as i32) as i64);
																									v604 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v605 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a0, v363);
																									ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a1, 1u32, v600, v177, v601, v602, v604, v605);
																									(v609, v610, v611, v612) = (v431, splat(0u32 as u32), v429, v427);
																									'l104: loop {
																										v613 = any(&v609);
																										if v613 {
																											v616 = clt_r(v610, splat(2u32 as u32));
																											v617 = and_r(v609, v616);
																											v618 = any(&v617);
																											if v618 {
																												'b124: {
																													v622 = ceq_r(v610, splat(0u32 as u32));
																													v623 = bic_r(v617, v622);
																													v625 = (words2(bsl_r(v623, splat(36u32 as u32), splat(34u32 as u32)))[first(&v617) & 7] as u32);
																													v626 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v617, a0, v234, v625);
																													v628 = ceq_r(v626, splat(4294967295u32 as u32));
																													v629 = and_r(v617, v628);
																													v630 = any(&v629);
																													if v630 {
																														(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v629)] as u32));
																														v634 = bsl_r(v629, splat(12u32 as u32), v611);
																														v635 = orr_r(v612, v629);
																														(v638, v639) = (v635, v634);
																														break 'b124;
																													} else {
																														(v638, v639) = (v612, v611);
																														break 'b124;
																													}
																												}
																												'b134: {
																													v640 = bic_r(v617, v638);
																													v641 = any(&v640);
																													if v641 {
																														v643 = (((v175 as u64)) as *const i64).read_unaligned();
																														v644 = cat_w(v610, R([vdupq_n_u32(0); 2]));
																														ic6b7d10986fec2be(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a1, 2u32, v643, v177, v601, v602, v644, cat_w(v626, R([vdupq_n_u32(0); 2])));
																														v647 = i5157047f752da76b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a0, a1, v626, a3);
																														v649 = cne_r(v647, splat(4294967295u32 as u32));
																														v650 = and_r(v640, v649);
																														v651 = bsl_r(v650, v647, v639);
																														v652 = orr_r(v638, v650);
																														(v655, v656) = (v652, v651);
																														break 'b134;
																													} else {
																														(v655, v656) = (v638, v639);
																														break 'b134;
																													}
																												}
																												v657 = bic_r(v617, v655);
																												v658 = any(&v657);
																												if v658 {
																													v661 = bsl_r(v657, add_r(v610, splat(1u32 as u32)), v610);
																													(v609, v610, v611, v612) = (v657, v661, v656, v655);
																													continue 'l104;
																												} else {
																													(v370, v371, v372, v373) = (v426, v656, v655, v428);
																													break 'b79;
																												}
																											} else {
																												(v370, v371, v372, v373) = (v426, v611, v612, v428);
																												break 'b79;
																											}
																										} else {
																											(v370, v371, v372, v373) = (v426, v611, v612, v428);
																											break 'b79;
																										}
																									}
																								} else {
																									(v370, v371, v372, v373) = (v426, v429, v427, v428);
																									break 'b79;
																								}
																							} else {
																								(v370, v371, v372, v373) = (v254, v382, v381, v236);
																								break 'b79;
																							}
																						} else {
																							(v370, v371, v372, v373) = (v254, v312, v313, v236);
																							break 'b79;
																						}
																					}
																					v374 = any(&v359);
																					if v374 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v359)] as u32));
																						v665 = bsl_r(v359, splat(13u32 as u32), v371);
																						v666 = orr_r(v372, v359);
																						(v296, v297, v298, v299) = (v370, v666, v373, v665);
																						break 'b64;
																					} else {
																						(v296, v297, v298, v299) = (v370, v372, v373, v371);
																						break 'b64;
																					}
																				} else {
																					(v296, v297, v298, v299) = (v254, v313, v236, v312);
																					break 'b64;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v254, v286, v236, v285);
																				break 'b64;
																			}
																		}
																		v300 = bic_r(v256, v296);
																		v301 = bic_r(v300, v297);
																		v303 = bsl_r(v301, add_r(v298, splat((1i64 as i32) as u32)), v298);
																		(v269, v270, v271) = (v297, v303, v299);
																		break 'b56;
																	} else {
																		(v269, v270, v271) = (v235, v236, v237);
																		break 'b56;
																	}
																}
																v272 = bic_r(v247, v269);
																v273 = any(&v272);
																if v273 {
																	v669 = ia17ea73a029a856b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v272, a0, v200, v234);
																	v670 = bsl_r(v272, v669, v234);
																	(v233, v234, v235, v236, v237) = (v272, v670, v269, v270, v271);
																	continue 'l46;
																} else {
																	(v240, v241) = (v269, v271);
																	break 'b51;
																}
															} else {
																(v240, v241) = (v235, v237);
																break 'b51;
															}
														} else {
															(v240, v241) = (v235, v237);
															break 'b51;
														}
													}
													v242 = bic_r(v225, v240);
													v243 = bsl_r(v242, splat(4294967295u32 as u32), v241);
													v61 = v243;
													break 'b3;
												}
											} else {
												v61 = v224;
												break 'b3;
											}
										} else {
											v61 = v204;
											break 'b3;
										}
									} else {
										v61 = v196;
										break 'b3;
									}
								} else {
									v61 = v169;
									break 'b3;
								}
							} else {
								v61 = v160;
								break 'b3;
							}
						} else {
							v61 = v143;
							break 'b3;
						}
					} else {
						v61 = v126;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `wv_run_key`, called.
pub(super) unsafe fn ic378ea87ccefceef(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b4: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a2)[first(&v1) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = add64(a0, splat64(176u64 as u64));
			v23 = lda_u64(v22, v1);
			v24 = ic093e51de0185dc5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v23, a1);
			(v30, v31, v32) = (v1, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				v33 = any(&v30);
				if v33 {
					v35 = lda_u64(v22, v30);
					v39 = lda_u32(add64(v35, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v30);
					v42 = and_r(clt_r(v31, v39), v32);
					v43 = and_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v50 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v24.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v31.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v51 = and_r(v43, v50);
							v52 = any(&v51);
							if v52 {
								v55 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v51, a2, a3, v31);
								v60 = i47258e557e2d96e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v51, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v31)))));
								v62 = bsl_r(v51, eq64(v55, v60), v32);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v32;
								break 'b11;
							}
						}
						if v44 {
							v68 = bsl_r(v43, add_r(v31, splat(1u32 as u32)), v31);
							(v30, v31, v32) = (v43, v68, v65);
							continue 'l3;
						} else {
							v28 = v65;
							break 'b4;
						}
					} else {
						v28 = v32;
						break 'b4;
					}
				} else {
					v28 = v32;
					break 'b4;
				}
			}
		} else {
			v26 = ibc82395088ffb220(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, v15, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `semi_change_header_inner`, called.
pub(super) unsafe fn ic3979f6a9c66d7ee(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v137: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64).wrapping_add(7936);
	v81 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(8u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id7434d327b2510db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id7434d327b2510db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_writer`, called.
pub(super) unsafe fn ic3af75f240802f9a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = i321f87edc96bbf3a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `runs_net_at`, called.
pub(super) unsafe fn ic3c4cb46b5a0693f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `uglycl_gate_run_items`'s chunk of every lane.
pub(super) unsafe fn ic3d4c27bf1ac63f8(cx: Cx) {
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
	i46c3b64149606ba8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

