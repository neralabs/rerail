//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_places_inner`, called.
pub(super) unsafe fn ifc7e3039b715da9f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v170: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v208: u64;
	let mut v210: u64;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v224: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(143360);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (cx.fp as u64).wrapping_add(19968);
					v109 = (cx.fp as u64).wrapping_add(26624);
					i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v70, v73, true);
					v111 = (cx.fp as u64).wrapping_add(145920);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v118 = (cx.fp as u64).wrapping_add(33280);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v120);
					v122 = (cx.fp as u64).wrapping_add(35328);
					i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v121, v117);
					v124 = (cx.fp as u64).wrapping_add(129536);
					core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 64);
					core::ptr::copy((v122 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v128 = (((v122.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v129);
					v131 = (cx.fp as u64).wrapping_add(37632);
					v133 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v133);
					v135 = (cx.fp as u64).wrapping_add(126464);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (cx.fp as u64).wrapping_add(40960);
					if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v134, v108, v139);
					v142 = (cx.fp as u64).wrapping_add(152064);
					core::ptr::copy((v142 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v140 as u64) as *const u8, (v131 as u64) as *mut u8, 104);
					v146 = (((v140.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v148 = (((v140.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v128.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((v150 != 0u32)) {
						v156 = v148;
						break 'b12;
					} else {
						v156 = v146;
						break 'b12;
					}
				}
				'b15: {
					v157 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v159 = (((v135 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v164 = clt_r(v96, splat(v157.wrapping_mul(v161) as u32));
					v165 = and_r(v105, v164);
					v166 = any(&v165);
					if v166 {
						v168 = (cx.fp as u64).wrapping_add(44544);
						i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130);
						v170 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 472);
						ib6daf33b2958aaf4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130, v168, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v176 = (((v135 as u64)) as *const u64).read_unaligned();
					v178 = (((v176.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v180 = clt_r(v96, splat(v178 as u32));
					v181 = and_r(v105, v180);
					v182 = any(&v181);
					if v182 {
						i5f5955d76d128a31(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v181, v108, v118, v130, v96);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v187 = (cx.fp as u64).wrapping_add(59648);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					v189 = (cx.fp as u64).wrapping_add(141824);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 216);
					v191 = (((v187 as u64)) as *const u32).read_unaligned();
					v192 = (cx.fp as u64).wrapping_add(66560);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					core::ptr::copy((v189 as u64) as *const u8, (v192 as u64) as *mut u8, 216);
					v196 = (((v192.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = v191.wrapping_add(v196);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v199 = (((v135 as u64)) as *const u64).read_unaligned();
					v201 = (((v199.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v204 = clt_r(v96, splat(v197.wrapping_mul(v201) as u32));
					v205 = and_r(v105, v204);
					v206 = any(&v205);
					if v206 {
						v208 = (cx.fp as u64).wrapping_add(73472);
						i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v108, v130);
						v210 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v210 as u64) as *const u8, (v208 as u64) as *mut u8, 472);
						i5c48b2d455f99f78(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v130, v131, v208, v156, v96);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v215 = (cx.fp as u64).wrapping_add(88576);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
				core::ptr::copy((v189 as u64) as *const u8, (v215 as u64) as *mut u8, 216);
				v218 = (((v215 as u64)) as *const u32).read_unaligned();
				v219 = (cx.fp as u64).wrapping_add(95488);
				i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108, v130);
				v221 = (cx.fp as u64).wrapping_add(163328);
				core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 472);
				v224 = (((v219.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v228 = clt_r(v96, splat(v218.wrapping_mul(v224.wrapping_add(1u32)) as u32));
				v229 = and_r(v105, v228);
				v230 = any(&v229);
				if v230 {
					v232 = (cx.fp as u64).wrapping_add(110592);
					i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v108, v130);
					core::ptr::copy((v221 as u64) as *const u8, (v232 as u64) as *mut u8, 472);
					ia1ae0aa85aa3fe61(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v130, v131, v232, v156, v96);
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

/// `sk_rank_put`, called.
pub(super) unsafe fn ifc8785e48fa36c0b(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `house_adds`, called.
pub(super) unsafe fn ifcb40560ac41e52c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v109: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v107: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v115: bool;
	let mut v67: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v74: R<4>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v102: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v129: u64;
	let mut v135: i32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v94: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v194: R<2>;
	let mut v160: i64;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v188: u32;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v219: bool;
	let mut v180: u32;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: u32;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v289: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v281: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, 0u32, splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(splat(v24 as u32), a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					'b12: {
						if v39 {
							(v44, v45, v46, v47, v48) = (v38, splat(if true { u32::MAX } else { 0 }), 0u32, v25, v26);
							'l11: loop {
								'b21: {
									v49 = v45;
									v50 = and_r(v44, v49);
									v51 = any(&v50);
									if v51 {
										v67 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v68 = 8u32.wrapping_mul(v46);
										v72 = (((a1.wrapping_add(((v67.wrapping_add(v68) as u64))) as u64)) as *const u64).read_unaligned();
										v74 = bsl_w(v50, splat64(((v72 as i64)) as u64), v47);
										v77 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v68 as u32));
										v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v77), 1);
										v82 = bsl_w(v50, v80, v48);
										v84 = bsl_r(v50, eq64(v74, v82), v45);
										(v87, v88, v89) = (v84, v74, v82);
										break 'b21;
									} else {
										(v87, v88, v89) = (v45, v47, v48);
										break 'b21;
									}
								}
								v90 = bsl_r(v44, v87, v45);
								v91 = bic_r(v44, v27);
								v92 = any(&v91);
								if v92 {
									v94 = v46.wrapping_add(1u32);
									if v92 {
										if ((v94 < 4u32)) {
											(v44, v45, v46, v47, v48) = (v91, v90, v94, v88, v89);
											continue 'l11;
										} else {
											(v53, v54, v55) = (v90, v88, v89);
											break 'b12;
										}
									} else {
										(v53, v54, v55) = (v90, v88, v89);
										break 'b12;
									}
								} else {
									(v53, v54, v55) = (v90, v88, v89);
									break 'b12;
								}
							}
						} else {
							(v53, v54, v55) = (splat(if true { u32::MAX } else { 0 }), v25, v26);
							break 'b12;
						}
					}
					v56 = bic_r(v38, v27);
					v57 = v53;
					v58 = and_r(v56, v57);
					v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v28);
					v60 = orr_r(v27, v58);
					v61 = bic_r(v38, v60);
					v62 = any(&v61);
					if v62 {
						v102 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28) = (v61, v102, v54, v55, v60, v59);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v59);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b14: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v109, v110, v111, v112, v113, v114) = (v33, 0u32, splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l13: loop {
					'b24: {
						v115 = any(&v109);
						if v115 {
							v123 = clt_r(splat(v110 as u32), a3);
							v124 = and_r(v109, v123);
							v125 = any(&v124);
							if v125 {
								'b34: {
									v129 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v135 = (((a2.wrapping_add(((v129.wrapping_add(((4u32.wrapping_mul(v110) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v136 = bsl_r(v124, splat(v135 as u32), v111);
									v137 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v136.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									if v125 {
										(v140, v141, v142, v143) = (v124, v137, 0u32, v112);
										'l33: loop {
											'b45: {
												v144 = v141;
												v145 = and_r(v140, v144);
												v146 = any(&v145);
												if v146 {
													v160 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v145, a2, v110, v142);
													v162 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v163 = 8u32.wrapping_mul(v142);
													v164 = add_r(v162, splat(v163 as u32));
													v167 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v145, v164), 1);
													v169 = bsl_w(v145, v167, v143);
													v171 = bsl_r(v145, eq64(splat64(v160 as u64), v169), v141);
													(v174, v175) = (v171, v169);
													break 'b45;
												} else {
													(v174, v175) = (v141, v143);
													break 'b45;
												}
											}
											v176 = bsl_r(v140, v174, v141);
											v177 = bic_r(v140, v113);
											v178 = any(&v177);
											if v178 {
												v180 = v142.wrapping_add(1u32);
												if v178 {
													if ((v180 < 4u32)) {
														(v140, v141, v142, v143) = (v177, v176, v180, v175);
														continue 'l33;
													} else {
														(v148, v149) = (v176, v175);
														break 'b34;
													}
												} else {
													(v148, v149) = (v176, v175);
													break 'b34;
												}
											} else {
												(v148, v149) = (v176, v175);
												break 'b34;
											}
										}
									} else {
										(v148, v149) = (v137, v112);
										break 'b34;
									}
								}
								v150 = bic_r(v124, v113);
								v151 = v148;
								v152 = and_r(v150, v151);
								v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v114);
								v154 = orr_r(v113, v152);
								v155 = bic_r(v124, v154);
								v156 = any(&v155);
								if v156 {
									v188 = v110.wrapping_add(1u32);
									(v109, v110, v111, v112, v113, v114) = (v155, v188, v136, v149, v154, v153);
									continue 'l13;
								} else {
									(v117, v118) = (v154, v153);
									break 'b24;
								}
							} else {
								(v117, v118) = (v113, v114);
								break 'b24;
							}
						} else {
							(v117, v118) = (v113, v114);
							break 'b24;
						}
					}
					v119 = bic_r(v33, v117);
					v120 = any(&v119);
					if v120 {
						if ((a4 == 4294967295u32)) {
							v194 = bsl_r(v119, splat(if true { u32::MAX } else { 0 }), v118);
							v107 = v194;
							break 'b14;
						} else {
							if v120 {
								v197 = fla((cx.fp as u64).wrapping_add(6912), 352);
								v199 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v200 = add_r(v199, splat(0u32 as u32));
								v203 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v200), 1);
								v204 = v203;
								v205 = fla((cx.fp as u64).wrapping_add(18176), 352);
								ia1dbc95440457e2b(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v119, a0, a4, 0u32, v204);
								v207 = fla((cx.fp as u64).wrapping_add(59904), 352);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v119, 352);
								cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v119, 352);
								v210 = i500331883cf954c0(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v119, v197);
								(v213, v214, v215, v216, v217, v218) = (v119, v210, splat64(v19 as u64), splat64(v19 as u64), v117, v118);
								'l46: loop {
									'b55: {
										v219 = any(&v213);
										if v219 {
											v227 = cne_r(v214, splat(4294967295u32 as u32));
											v228 = and_r(v213, v227);
											v229 = any(&v228);
											if v229 {
												'b61: {
													if v229 {
														(v234, v235, v236, v237, v238) = (v228, splat(if true { u32::MAX } else { 0 }), 1u32, v215, v216);
														'l60: loop {
															'b66: {
																v239 = v235;
																v240 = and_r(v234, v239);
																v241 = any(&v240);
																if v241 {
																	v256 = i997796c9cc004588(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, a0, a4, v214);
																	v257 = fla((cx.fp as u64).wrapping_add(37120), 80);
																	i2a20df105a2db0ef(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, a0, v256);
																	v259 = fla((cx.fp as u64).wrapping_add(49152), 80);
																	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(49152), &v240, 80);
																	v261 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, v257, v214, splat(v236 as u32));
																	v262 = bsl_w(v240, v261, v237);
																	v263 = 8u32.wrapping_mul(v236);
																	v264 = add_r(v199, splat(v263 as u32));
																	v267 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v240, v264), 1);
																	v269 = bsl_w(v240, v267, v238);
																	v271 = bsl_r(v240, eq64(v262, v269), v235);
																	(v274, v275, v276) = (v271, v262, v269);
																	break 'b66;
																} else {
																	(v274, v275, v276) = (v235, v237, v238);
																	break 'b66;
																}
															}
															v277 = bsl_r(v234, v274, v235);
															v278 = bic_r(v234, v217);
															v279 = any(&v278);
															if v279 {
																v281 = v236.wrapping_add(1u32);
																if v279 {
																	if ((v281 < 4u32)) {
																		(v234, v235, v236, v237, v238) = (v278, v277, v281, v275, v276);
																		continue 'l60;
																	} else {
																		(v243, v244, v245) = (v277, v275, v276);
																		break 'b61;
																	}
																} else {
																	(v243, v244, v245) = (v277, v275, v276);
																	break 'b61;
																}
															} else {
																(v243, v244, v245) = (v277, v275, v276);
																break 'b61;
															}
														}
													} else {
														(v243, v244, v245) = (splat(if true { u32::MAX } else { 0 }), v215, v216);
														break 'b61;
													}
												}
												v246 = bic_r(v228, v217);
												v247 = v243;
												v248 = and_r(v246, v247);
												v249 = bsl_r(v248, splat(if false { u32::MAX } else { 0 }), v218);
												v250 = orr_r(v217, v248);
												v251 = bic_r(v228, v250);
												v252 = any(&v251);
												if v252 {
													v289 = i500331883cf954c0(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v251, v197);
													(v213, v214, v215, v216, v217, v218) = (v251, v289, v244, v245, v250, v249);
													continue 'l46;
												} else {
													(v221, v222) = (v250, v249);
													break 'b55;
												}
											} else {
												(v221, v222) = (v217, v218);
												break 'b55;
											}
										} else {
											(v221, v222) = (v217, v218);
											break 'b55;
										}
									}
									v223 = bic_r(v119, v221);
									v224 = bsl_r(v223, splat(if true { u32::MAX } else { 0 }), v222);
									v107 = v224;
									break 'b14;
								}
							} else {
								v107 = v118;
								break 'b14;
							}
						}
					} else {
						v107 = v118;
						break 'b14;
					}
				}
			} else {
				v107 = v32;
				break 'b14;
			}
		}
		return v107;
	}
}

/// `wave_join_scan_items`'s chunk of every lane.
pub(super) unsafe fn ifd5350bbd4e407d6(cx: Cx) {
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
	i4196cee976838c8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atom_hash`, called.
pub(super) unsafe fn ifd6864e16fcb1357(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v93: R<4>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	let mut v84: R<2>;
	v2 = k;
	v7 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 4)) as *mut u8);
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = i03133d0bf0b30f93(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(4 * r))));
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v93;
	}
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn ifd938e66064df2fa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: i64;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i6d81a54d447e5a6a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = (((v16 as i64)) as u32);
			v19 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = (cx.fp as u64).wrapping_add(14592);
			i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = (cx.fp as u64).wrapping_add(26624);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
			v24 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, a5);
			i22399b802ce3fb06(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
						continue 'l3;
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
}

/// `consolidate_encsum_inner`, called.
pub(super) unsafe fn ifdc193bbd9829d6f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u64;
	let mut v135: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = (cx.fp as u64).wrapping_add(19968);
				v101 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v48, v62, v65, true);
				v103 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v103 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				core::ptr::copy((v101 as u64) as *const u8, (v100 as u64) as *mut u8, 208);
				v107 = (((v101.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v108 = (cx.fp as u64).wrapping_add(33280);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v48, v110);
				v112 = (cx.fp as u64).wrapping_add(35328);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v111, v107);
				v114 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v114 as u64) as *const u8, (v112 as u64) as *mut u8, 64);
				core::ptr::copy((v112 as u64) as *const u8, (v108 as u64) as *mut u8, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v48, v117);
				v119 = (cx.fp as u64).wrapping_add(37632);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v48, v121);
				v123 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v108 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
				v125 = (((v123 as u64)) as *const u64).read_unaligned();
				v127 = (((v125.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v128 = (cx.fp as u64).wrapping_add(40960);
				if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v122, v100, v127);
				v130 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
				core::ptr::copy((v128 as u64) as *const u8, (v119 as u64) as *mut u8, 104);
				v133 = (cx.fp as u64).wrapping_add(44288);
				ifad3c780efe13f73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v100, v108, v118, v119);
				v135 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 352);
				ifde7f2d213a32947(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `claim`, called.
pub(super) unsafe fn ifdd4f685f4fa5cfb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v8);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v19, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v19, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v19, v35, v18);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v40, v38);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `phase_encsum`, called.
pub(super) unsafe fn ifde7f2d213a32947(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v12 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v13 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v14 = bsl_r(v0, { let w0 = words2(v13); let w1 = words2(splat(v9 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = bsl_r(v0, { let w0 = words2(v13); let w1 = words2(splat(v9 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v16 = a0.wrapping_add(240u64);
	v17 = id438824751a49d32(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v16, v11, v15);
	v19 = cge_r(v12, v17);
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v22 = any(&v21);
	if v22 {
		v24 = fla((cx.fp as u64).wrapping_add(12288), 32);
		i7f350dfefcfbcfb0(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, v16, v15, v12, v14);
		v26 = fla((cx.fp as u64).wrapping_add(18944), 32);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(18944), &v21, 32);
		v28 = (cx.fp as u64).wrapping_add(13824);
		core::ptr::copy((v16 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		v30 = (cx.fp as u64).wrapping_add(13864);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v32 = (cx.fp as u64).wrapping_add(13920);
		v33 = (((v32 as u64)) as *const u32).read_unaligned();
		i7e4bf406b4789ff2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, splat64(a0 as u64), v24, add_r(splat(v31 as u32), mul_r(add_r(mul_r(add_r(mul_r(v15, splat(v33 as u32)), v14), splat(6u32 as u32)), v12), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_width`, called.
pub(super) unsafe fn ifded0be02466ea8d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	v2 = k;
	v8 = add_r(a1, splat(24u32 as u32));
	v11 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v8), 1);
	v13 = v11;
	v15 = and_r(v8, splat(((18446744073709551608u64 as u32)) as u32));
	v17 = add_r(v15, mul_r(v13, splat(8u32 as u32)));
	v18 = a2.wrapping_mul(776u32);
	v19 = add_r(v17, splat(v18 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	return v22;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn ife19d9a32bf2fdf8(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<4>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<2, 4>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<2, 4>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i6076b6cd8933ffe8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, splat(a3 as u32));
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = i862678e0098f7e1c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `wv_xemit`, called.
pub(super) unsafe fn ife460e1e385d3e6f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(a6, a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			i1c584a64ab899c05(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, a1, a5, v20, a4, v24, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `fx_own`, called.
pub(super) unsafe fn ife48066622647028(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `clif_f16_first_child`, called.
pub(super) unsafe fn ife9a8c937e76ad40(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = i2f87bb8829a640be(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `src_item`, called.
pub(super) unsafe fn ifec32d8ec660d296(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	v2 = k;
	v12 = 0u32;
	v14 = R([vdupq_n_u32(0); 2]);
	v17 = 0i64;
	v19 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v22 = fla((cx.fp as u64).wrapping_add(7424), 80);
	v23 = (cx.fp as u64).wrapping_add(9984);
	i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v19);
	v25 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 80);
	cpy(at((cx.fp as u64).wrapping_add(7424), iota(0), 80), [(v23 as u64); 8], &v2, 80);
	v29 = (((v23.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v31 = (((v23.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v23.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v35 = (((v23.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v2, splat(v33 as u32), splat(v31 as u32), a1, 0u32, splat64(v29 as u64), splat(v12 as u32), splat64(v17 as u64), splat(v12 as u32), v14, splat(v35 as u32));
	'l1: loop {
		'b6: {
			v48 = sub_r(v38, v39);
			v49 = if804fffb506e0af0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v37, v22);
			v50 = add_r(v48, v49);
			v51 = clt_r(v40, v50);
			v52 = v41.wrapping_add(1u32);
			v55 = orr_r(v51, splat(if ((v52 == v21)) { u32::MAX } else { 0 }));
			v56 = and_r(v37, v55);
			v57 = any(&v56);
			if v57 {
				'b7: {
					sta_u8(a3, v56, and_r(cge_r(v40, v48), splat(1)));
					v61 = cne_r(lda_u8(a3, v56), R([vdupq_n_u32(0); 2]));
					v62 = v61;
					v63 = and_r(v56, v62);
					v64 = bic_r(v56, v62);
					v65 = any(&v63);
					if v65 {
						v76 = lda_u32(add64(v42, splat64(8u64 as u64)), v63);
						v77 = bsl_r(v63, v76, v43);
						v80 = i72569ecd878ae903(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, v42, 0u32, sub_r(add_r(v77, v40), v48), splat(1u32 as u32), 0u64);
						v82 = bsl_w(v63, v80, v44);
						v84 = bsl_r(v63, (lo::<2, 4>(v82)), v45);
						(v87, v88, v89) = (v84, v77, v82);
						break 'b7;
					} else {
						(v87, v88, v89) = (v45, v43, v44);
						break 'b7;
					}
				}
				v91 = bsl_r(v64, add_r(v39, v40), v87);
				sta_u32(a2, v56, v91);
				v93 = fla((cx.fp as u64).wrapping_add(15872), 80);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(7424), &v56, 80);
				v95 = orr_r(v46, v56);
				(v68, v69, v70, v71) = (v95, v88, v89, v91);
				break 'b6;
			} else {
				(v68, v69, v70, v71) = (v46, v43, v44, v45);
				break 'b6;
			}
		}
		'b10: {
			v72 = bic_r(v37, v68);
			v73 = any(&v72);
			if v73 {
				v98 = bsl_r(v72, sub_r(v40, v50), v40);
				v99 = fla((cx.fp as u64).wrapping_add(13312), 80);
				i20e84aa10109a482(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v72, splat64(a0 as u64), v47);
				v101 = fla((cx.fp as u64).wrapping_add(27136), 80);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v72, 80);
				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(13312), &v72, 80);
				v105 = ld_u64(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v107 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v109 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v111 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v112 = bsl_w(v72, v105, v42);
				v113 = bsl_r(v72, v107, v39);
				v114 = bsl_r(v72, v109, v38);
				v115 = bsl_r(v72, v111, v47);
				(v118, v119, v120, v121, v122) = (v114, v113, v98, v112, v115);
				break 'b10;
			} else {
				(v118, v119, v120, v121, v122) = (v38, v39, v40, v42, v47);
				break 'b10;
			}
		}
		if v73 {
			if v73 {
				(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v72, v118, v119, v120, v52, v121, v69, v70, v71, v68, v122);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_form`, called.
pub(super) unsafe fn ifec66faf3ca05934(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `wave_head_size_inner`, called.
pub(super) unsafe fn ifed315b8c9b6b860(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v137: u32;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v133: u32;
	let mut v172: u32;
	let mut v165: u32;
	let mut v146: u32;
	let mut v149: u32;
	let mut v162: u32;
	let mut v169: bool;
	let mut v163: u32;
	let mut v151: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v199: u32;
	let mut v192: u32;
	let mut v205: u32;
	v7 = k;
	v36 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v7, v98);
			v100 = bic_r(v7, v99);
			v101 = any(&v100);
			if v101 {
				v104 = cne_r(v91, splat(0u32 as u32));
				v105 = and_r(v100, v104);
				v106 = orr_r(v99, v105);
				v107 = bic_r(v100, v106);
				v108 = any(&v107);
				if v108 {
					'b16: {
						v112 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v113 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v107, v54, v112);
						if v108 {
							v139 = v113.wrapping_add(320u64);
							v140 = (((v139 as u64)) as *const u32).read_unaligned();
							if ((0u32 < v140)) {
								(v116, v117, v118, v119, v120) = (0u32, splat(v36 as u32), splat(v36 as u32), 0u32, splat(v36 as u32));
								'l17: loop {
									'b25: {
										v122 = (((v113.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v107, splat(v122 as u32), v117);
										v124 = v122;
										v128 = 384u32.wrapping_add(4u32.wrapping_mul(v124.wrapping_mul(v116).wrapping_add(3u32)));
										v129 = bsl_r(v107, splat(v128 as u32), v118);
										v130 = v128;
										v133 = (((v113.wrapping_add(((v130 as u64))) as u64)) as *const u32).read_unaligned();
										if ((v133.wrapping_shr(28u32 as u32) == 6u32)) {
											v146 = v119.wrapping_add(1u32);
											v149 = v146;
											break 'b25;
										} else {
											v149 = v119;
											break 'b25;
										}
									}
									if v108 {
										v151 = v116.wrapping_add(1u32);
										if v108 {
											v154 = (((v139 as u64)) as *const u32).read_unaligned();
											v155 = bsl_r(v107, splat(v154 as u32), v120);
											v156 = v154;
											if ((v151 < v156)) {
												(v116, v117, v118, v119, v120) = (v151, v123, v129, v149, v155);
												continue 'l17;
											} else {
												v137 = v149;
												break 'b16;
											}
										} else {
											v137 = v149;
											break 'b16;
										}
									} else {
										v137 = v149;
										break 'b16;
									}
								}
							} else {
								v137 = 0u32;
								break 'b16;
							}
						} else {
							v137 = 0u32;
							break 'b16;
						}
					}
					'b24: {
						if v108 {
							v172 = 2u32.wrapping_mul(v137);
							if ((16u32 < v172)) {
								v162 = 16u32;
								'l26: loop {
									v163 = v162.wrapping_mul(2u32);
									if v108 {
										if ((v163 < v172)) {
											v162 = v163;
											continue 'l26;
										} else {
											v165 = v163;
											break 'b24;
										}
									} else {
										v165 = v163;
										break 'b24;
									}
								}
							} else {
								v165 = 16u32;
								break 'b24;
							}
						} else {
							v165 = 16u32;
							break 'b24;
						}
					}
					v169 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v107, v76, 4u32, ((384u32.wrapping_add(16u32.wrapping_mul(v165)) as u64)));
					if ((!v169)) {
						return ;
					} else {
						if v108 {
							v186 = (((v68.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v107, v54, v186);
							(((v187.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v165);
							if v108 {
								v199 = 4u32.wrapping_mul(v165);
								if ((0u32 < v199)) {
									v192 = 0u32;
									'l45: loop {
										(((v187.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v192)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v108 {
											v205 = v192.wrapping_add(1u32);
											if v108 {
												if ((v205 < v199)) {
													v192 = v205;
													continue 'l45;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `layer_get`, called.
pub(super) unsafe fn iff6b96e2c607b59e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let a = l64(v23); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v26); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 2]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = iad635f823241ca11(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v39, v42, sub_r(a1, v44), a2);
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i72569ecd878ae903(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v58, v62, 0u32, a1, a2, 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = ia72412695dcfa19e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v78, v83, sub_r(a1, v85), a2);
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = idc779ac57ecd5194(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, v93, sub_r(a1, v95), a2);
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = i9a8022f2c32a4323(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `wv_fits`, called.
pub(super) unsafe fn iff911f8095f88ae8(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v41: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = false;
		v23 = add_r(a5, splat(12u32 as u32));
		v26 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v23), 1);
		v27 = and_r(v26, splat(255u32 as u32));
		v28 = add_r(a5, splat(8u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = idbc041845c5cea52(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v27, a6);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 2]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, 0u32, splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(splat(v44 as u32), v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v44))) as u32)), v45);
								v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
								v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v66), 1);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = i8520987d282c4ad1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, v44);
									v77 = add_r(v66, splat(4u32 as u32));
									v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v77), 1);
									v83 = i04fe2744831ec76e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v96, v66), 1);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = i8520987d282c4ad1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, v27, a6, v44);
											v118 = i07325f194f87b9c8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, a3, a4, v66);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v129 = v44.wrapping_add(1u32);
								(v43, v44, v45, v46, v47, v48) = (v114, v129, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `merge_rowsout_items_n`, called.
pub(super) unsafe fn iffbc459479ad99b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v17 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v19 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(20736);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v29, v25);
		v32 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39424);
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
				v49 = (cx.fp as u64).wrapping_add(25088);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				v51 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(32000);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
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
				v72 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23);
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

/// `merge_passes_inner`, called.
pub(super) unsafe fn iffc788d288491f4d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u32;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = (cx.fp as u64).wrapping_add(19968);
				v104 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v51, v65, v68, false);
				v106 = (cx.fp as u64).wrapping_add(57856);
				core::ptr::copy((v106 as u64) as *const u8, (v104 as u64) as *mut u8, 208);
				core::ptr::copy((v104 as u64) as *const u8, (v103 as u64) as *mut u8, 208);
				v110 = (((v104.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v51, v112);
				v114 = (cx.fp as u64).wrapping_add(35328);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v113, v110);
				v116 = (cx.fp as u64).wrapping_add(41472);
				core::ptr::copy((v116 as u64) as *const u8, (v114 as u64) as *mut u8, 64);
				v119 = (((v114.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v121 = (((v114.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v123 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v51, v124);
				i009d4d2d0b684458(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v103, v119, 12u32, v119, v121, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

