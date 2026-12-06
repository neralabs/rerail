//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_flipped`, called.
pub(super) unsafe extern "C" fn i566a4315f66192d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: R<4>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b3: {
		v1 = k;
		v68 = fla((fp as u64).wrapping_add(0), 4);
		v69 = (fp as u64).wrapping_add(0);
		v70 = a5.wrapping_sub(v69);
		v71 = add64(v68, splat64(v70 as u64));
		v10 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v15 = v10;
			break 'b3;
		} else {
			v15 = v11;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v19 = v11;
			break 'b6;
		} else {
			v19 = v10;
			break 'b6;
		}
	}
	'b9: {
		v20 = i75b04350b1e755d2(cx, fp.wrapping_add(8192), v1[0], v1[1], a0, v15, a4[0], a4[1]);
		v21 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v22 = v21;
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i75b04350b1e755d2(cx, fp.wrapping_add(8192), v23[0], v23[1], a0, v19, a4[0], a4[1]);
			v27 = bsl_r(v23, v26, v21);
			v30 = v27;
			break 'b9;
		} else {
			v30 = v21;
			break 'b9;
		}
	}
	'b14: {
		v31 = v30;
		v32 = and_r(v1, v31);
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			'b15: {
				v36 = i4ae91675fdedd301(cx, fp.wrapping_add(17920), v33[0], v33[1], a0, v15, a4[0], a4[1]);
				v37 = fla((fp as u64).wrapping_add(14592), 80);
				i203b8aaa65fa6a26(cx, fp.wrapping_add(17920), v33[0], v33[1], a0, v36[0], v36[1]);
				v39 = fla((fp as u64).wrapping_add(26624), 80);
				cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v33, 80);
				v41 = { let c0: R<2> = splat(a2 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(17920), v33[0], v33[1], v37[0], v37[1], v37[2], v37[3], a4[0], a4[1], c0[0], c0[1]) };
				{ let v: R<4> = v41; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v33, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v33, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v43 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
				v44 = i8cb4406a9af53490(cx, fp.wrapping_add(8192), v33[0], v33[1], a0, v19, a2, v43[0], v43[1], v43[2], v43[3]);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
				v46 = v45;
				v47 = and_r(v33, v46);
				v48 = any(&v47);
				if v48 {
					v53 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v54 = fla((fp as u64).wrapping_add(14592), 352);
					v55 = fla((fp as u64).wrapping_add(25856), 352);
					i1f9b5cb4b2172045(cx, fp.wrapping_add(37888), v47[0], v47[1], a0, v15, a2, v53[0], v53[1], v53[2], v53[3]);
					v57 = fla((fp as u64).wrapping_add(67072), 352);
					cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(67072), &v47, 352);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(25856), &v47, 352);
					v60 = i1817308504ce928b(cx, fp.wrapping_add(37888), v47[0], v47[1], v54[0], v54[1], v54[2], v54[3]);
					v62 = bsl_r(v47, ceq_r(v60, a4), v45);
					v65 = v62;
					break 'b15;
				} else {
					v65 = v45;
					break 'b15;
				}
			}
			v66 = bsl_r(v33, v65, splat(if false { u32::MAX } else { 0 }));
			v51 = v66;
			break 'b14;
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v51;
}

/// `k0_pass_scan_inner`, called.
pub(super) unsafe extern "C" fn i569c883488eb6521(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let mut v14: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: u32;
	let mut v132: R<2>;
	let mut v159: bool;
	let mut v165: bool;
	let mut v161: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: u32;
	let mut v218: R<4>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v235: R<4>;
	let mut v237: u64;
	let mut v238: u64;
	let mut v239: u64;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v243: u64;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: u64;
	let mut v252: u64;
	let mut v253: i64;
	let mut v257: R<2>;
	let mut v216: bool;
	let mut v202: u32;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v204: u32;
	let mut v264: R<4>;
	let mut v266: u64;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v272: R<2>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v276: u32;
	let mut v288: bool;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v386: R<2>;
	let mut v387: u32;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v400: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v379: u32;
	let mut v392: R<4>;
	let mut v394: u64;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: u32;
	let mut v401: R<2>;
	let mut v402: u64;
	let mut v462: bool;
	let mut v332: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v408: R<2>;
	let mut v421: R<2>;
	let mut v414: u32;
	let mut v415: u64;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v419: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v343: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v352: u64;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v360: R<2>;
	let mut v427: u64;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: u32;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v443: u32;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v361: R<4>;
	let mut v363: u64;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v449: u32;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: u32;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v371: u32;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<4>;
	let mut v489: u64;
	let mut v490: u32;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v501: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v503: u32;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v526: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v518: u32;
	v14 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 2]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(34816), v14[0], v14[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i386f64506821c5ba(cx, fp.wrapping_add(34816), v14[0], v14[1], a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(34816), v14[0], v14[1], a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = ie1a04c412fb097b9(cx, fp.wrapping_add(34816), v14[0], v14[1], v66, v136);
			v138 = (fp as u64).wrapping_add(34816);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(41472), v14[0], v14[1], v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = ie1a04c412fb097b9(cx, fp.wrapping_add(34816), v14[0], v14[1], v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156, v157, v158) = (0u32, splat(v47 as u32), splat(v47 as u32), 4294967295u32);
			'l14: loop {
				'b19: {
					v159 = any(&v14);
					if v159 {
						v165 = ((v155 < v153));
						if v165 {
							'b24: {
								v168 = add_r(splat(v155 as u32), a30);
								v169 = clt_r(v168, splat(v153 as u32));
								v170 = v169;
								v171 = and_r(v14, v170);
								v172 = any(&v171);
								if v172 {
									v178 = bsl_r(v171, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v156);
									v182 = add_r(v178, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(0u32 as u32))));
									v185 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v171, v182), 1);
									v187 = bsl_r(v171, ceq_r(v185, splat(4294967295u32 as u32)), v169);
									(v190, v191) = (v187, v178);
									break 'b24;
								} else {
									(v190, v191) = (v169, v156);
									break 'b24;
								}
							}
							'b32: {
								v192 = v190;
								v193 = and_r(v14, v192);
								v194 = bic_r(v14, v192);
								v196 = bsl_r(v194, splat(4294967295u32 as u32), bsl_r(v193, v168, v157));
								v197 = iec737b80efd6f1af(cx, fp.wrapping_add(34816), v14[0], v14[1], v196[0], v196[1], a30[0], a30[1], a31, a27);
								if ((v197 < v158)) {
									v202 = v197;
									break 'b32;
								} else {
									v202 = v158;
									break 'b32;
								}
							}
							if v159 {
								v204 = v155.wrapping_add(a31);
								(v155, v156, v157, v158) = (v204, v191, v196, v202);
								continue 'l14;
							} else {
								v161 = v202;
								break 'b19;
							}
						} else {
							v161 = v158;
							break 'b19;
						}
					} else {
						v161 = v158;
						break 'b19;
					}
				}
				'b27: {
					if ((v161 != 4294967295u32)) {
						v208 = cne_r(a30, splat(0u32 as u32));
						v209 = and_r(v14, v208);
						v210 = bic_r(v14, v209);
						v211 = any(&v210);
						if v211 {
							v218 = fla((fp as u64).wrapping_add(29184), 4);
							stj_u32(v210, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(29184)).wrapping_add(j as u64 * 4)) as *mut u8);
							v220 = (fp as u64).wrapping_add(22528);
							v221 = (fp as u64).wrapping_add(28928);
							v222 = ibbe6d0327823a1b5(cx, fp.wrapping_add(34816), v210[0], v210[1], v66, v80, v83, v161, v220, v221);
							v223 = fla((fp as u64).wrapping_add(29696), 136);
							zrob((fp as u64).wrapping_add(29696), &v210, 136);
							zro(at((fp as u64).wrapping_add(29696), iota(0), 136), &v210, 32);
							stj_u32(v210, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(29696)).wrapping_add(j as u64 * 136)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(29728), 136);
							zro(at((fp as u64).wrapping_add(29728), iota(0), 136), &v210, 32);
							stj_u32(v210, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(29728)).wrapping_add(j as u64 * 136)) as *mut u8);
							v230 = fla((fp as u64).wrapping_add(29760), 136);
							zro(at((fp as u64).wrapping_add(29760), iota(0), 136), &v210, 64);
							stj_u64(v210, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(29760)).wrapping_add(j as u64 * 136)) as *mut u8);
							v233 = fla((fp as u64).wrapping_add(29824), 136);
							stj_u8(v210, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(29824)).wrapping_add(j as u64 * 136)) as *mut u8);
							v235 = fla((fp as u64).wrapping_add(29828), 136);
							stj_u32(v210, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(29828)).wrapping_add(j as u64 * 136)) as *mut u8);
							v237 = v137.wrapping_add(328u64);
							v238 = (l64(v223)[first(&v210) & 7] as u64);
							v239 = (l64(v218)[first(&v210) & 7] as u64);
							v240 = ibac3bc332cfa8390(cx, fp.wrapping_add(34816), v210[0], v210[1], v220, v238, v222, v239);
							v241 = (words2(v240)[first(&v210) & 7] as u32);
							(((v237 as u64)) as *mut u32).write_unaligned(v241);
							v243 = v137.wrapping_add(320u64);
							v244 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(29184)) as *const u32).add(4 * r))));
							v245 = (((fp as u64).wrapping_add(29184).wrapping_add(first(&v210) as u64 * 4)) as *const u32).read_unaligned();
							(((v243 as u64)) as *mut u64).write_unaligned(((v245 as u64)));
							v248 = v137.wrapping_add(332u64);
							v249 = (((v221 as u64)) as *const u32).read_unaligned();
							(((v248 as u64)) as *mut u32).write_unaligned(v249);
							v251 = v137.wrapping_add(344u64);
							v252 = (fp as u64).wrapping_add(22696);
							v253 = (((v252 as u64)) as *const i64).read_unaligned();
							(((v251 as u64)) as *mut i64).write_unaligned(v253);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v257 = orr_r(v209, v210);
							(v214, v215) = (v49, v257);
							break 'b27;
						} else {
							(v214, v215) = (v210, v209);
							break 'b27;
						}
					} else {
						(v214, v215) = (v14, v49);
						break 'b27;
					}
				}
				v216 = any(&v214);
				if v216 {
					'b38: {
						if v216 {
							(v262, v263) = (v214, 0u32);
							'l37: loop {
								v264 = fla((fp as u64).wrapping_add(22528), 32);
								v266 = ((v263 as u64)).wrapping_mul(4u64);
								stj_u32(v262, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v266 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
								v269 = bic_r(v262, v215);
								v270 = any(&v269);
								if v270 {
									v276 = v263.wrapping_add(1u32);
									if v270 {
										if ((v276 < 8u32)) {
											(v262, v263) = (v269, v276);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v272 = bic_r(v214, v215);
					(v284, v285, v286, v287) = (0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
					'l41: loop {
						'b50: {
							v288 = any(&v272);
							if v288 {
								v294 = ((v284 < v153));
								if v294 {
									'b56: {
										v297 = add_r(splat(v284 as u32), a30);
										if v288 {
											(v300, v301, v302, v303) = (v285, 0u32, v286, v287);
											'l55: loop {
												'b67: {
													v305 = clt_r(v297, splat(v153 as u32));
													v306 = and_r(v272, v305);
													v307 = bic_r(v272, v305);
													v308 = any(&v306);
													if v308 {
														v319 = bsl_r(v306, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v300);
														v323 = add_r(v319, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v297), splat(v301 as u32))));
														v326 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v306, v323), 1);
														v327 = bsl_r(v306, v326, v302);
														(v330, v331) = (v327, v319);
														break 'b67;
													} else {
														(v330, v331) = (v302, v300);
														break 'b67;
													}
												}
												'b77: {
													v332 = bsl_r(v307, splat(0u32 as u32), v330);
													v333 = fla((fp as u64).wrapping_add(24576), 8);
													v334 = fla((fp as u64).wrapping_add(24832), 8);
													i2b9c99b53d268848(cx, fp.wrapping_add(34816), v272[0], v272[1], v332[0], v332[1], a30[0], a30[1], a31, a27);
													v336 = fla((fp as u64).wrapping_add(37888), 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(37888), &v272, 8);
													cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(24832), &v272, 8);
													if v308 {
														v343 = bsl_r(v306, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v303);
														v347 = add_r(v343, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v297), splat(v301 as u32))));
														v349 = add64(splat64(v137 as u64), cat_w(v347, R([vdupq_n_u32(0); 2])));
														v350 = fla((fp as u64).wrapping_add(22528), 32);
														v352 = ((v301 as u64)).wrapping_mul(4u64);
														v354 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v352 as u64))) as *const u8, iota(0), 32);
														v355 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 8);
														{ let i = words2(v347); stj_u32(v306, add_r(v354, v355), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v360 = v343;
														break 'b77;
													} else {
														v360 = v303;
														break 'b77;
													}
												}
												v361 = fla((fp as u64).wrapping_add(22528), 32);
												v363 = ((v301 as u64)).wrapping_mul(4u64);
												v364 = add64(v361, splat64(v363 as u64));
												v365 = fla((fp as u64).wrapping_add(24580), 8);
												v366 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 8);
												v367 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v363 as u64))) as *const u8, iota(0), 32);
												stj_u32(v272, add_r(v367, v366), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v363 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
												if v288 {
													v371 = v301.wrapping_add(1u32);
													if v288 {
														if ((v371 < 8u32)) {
															(v300, v301, v302, v303) = (v331, v371, v332, v360);
															continue 'l55;
														} else {
															(v310, v311, v312) = (v331, v332, v360);
															break 'b56;
														}
													} else {
														(v310, v311, v312) = (v331, v332, v360);
														break 'b56;
													}
												} else {
													(v310, v311, v312) = (v331, v332, v360);
													break 'b56;
												}
											}
										} else {
											(v310, v311, v312) = (v285, v286, v287);
											break 'b56;
										}
									}
									if v288 {
										v379 = v284.wrapping_add(a31);
										(v284, v285, v286, v287) = (v379, v310, v311, v312);
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v290 = and_r(v272, v94);
							v291 = any(&v290);
							if v291 {
								'b65: {
									if v291 {
										(v386, v387, v388, v389, v390, v391) = (v290, 0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v392 = fla((fp as u64).wrapping_add(22528), 32);
												v394 = ((v387 as u64)).wrapping_mul(4u64);
												v395 = add64(v392, splat64(v394 as u64));
												v396 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
												v397 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v386) as u64 * 32)) as *const u32).read_unaligned();
												if ((v397 == 0u32)) {
													v408 = bsl_r(v386, splat(0u32 as u32), v388);
													v421 = v408;
													break 'b74;
												} else {
													v414 = (((base_on(&v386, (v80.wrapping_add((((4u32.wrapping_add(v387) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v415 = ie1a04c412fb097b9(cx, fp.wrapping_add(34816), v386[0], v386[1], v66, v414);
													v416 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
													v417 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v386) as u64 * 32)) as *const u32).read_unaligned();
													v418 = i4302870f757a2200(cx, fp.wrapping_add(34816), v386[0], v386[1], v415, v417);
													v419 = bsl_r(v386, splat(v418 as u32), v388);
													v421 = v419;
													break 'b74;
												}
											}
											if any(&v386) { (((a28.wrapping_add(v394) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v386)] as u32)); }
											v427 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v387)) as u64)));
											v429 = ceq_r(v421, splat(4294967295u32 as u32));
											v430 = and_r(v386, v429);
											v431 = bic_r(v386, v429);
											v432 = bsl_r(v430, splat(4294967295u32 as u32), v389);
											v433 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
											v434 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v431) as u64 * 32)) as *const u32).read_unaligned();
											v436 = bsl_r(v431, add_r(v421, splat(v434 as u32)), v432);
											v437 = (words2(v436)[first(&v386) & 7] as u32);
											if any(&v386) { (((v427 as u64)) as *mut u32).write_unaligned(v437); }
											v439 = bsl_r(v430, splat(0u32 as u32), v390);
											v440 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
											v441 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v431) as u64 * 32)) as *const u32).read_unaligned();
											v442 = bsl_r(v431, splat(v441 as u32), v439);
											v443 = (words2(v442)[first(&v386) & 7] as u32);
											v445 = bsl_r(v386, add_r(v391, splat(v443 as u32)), v391);
											v446 = bic_r(v386, v215);
											v447 = any(&v446);
											if v447 {
												v449 = v387.wrapping_add(1u32);
												if v447 {
													if ((v449 < 8u32)) {
														(v386, v387, v388, v389, v390, v391) = (v446, v449, v421, v436, v442, v445);
														continue 'l64;
													} else {
														v400 = v445;
														break 'b65;
													}
												} else {
													v400 = v445;
													break 'b65;
												}
											} else {
												v400 = v445;
												break 'b65;
											}
										}
									} else {
										v400 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v401 = bic_r(v290, v215);
								v402 = v137.wrapping_add(336u64);
								if any(&v401) { (((v402 as u64)) as *mut u64).write_unaligned((l64(cat_w(v400, R([vdupq_n_u32(0); 2])))[last(&v401)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v457, v458, v459, v460, v461) = (v272, a30, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
						'l66: loop {
							v462 = any(&v457);
							if v462 {
								v465 = clt_r(v458, splat(v153 as u32));
								v466 = and_r(v457, v465);
								v467 = any(&v466);
								if v467 {
									'b87: {
										if v467 {
											(v472, v473, v474, v475, v476) = (v466, v459, 0u32, v460, v461);
											'l86: loop {
												'b98: {
													v479 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v480 = bsl_r(v472, splat(v479 as u32), v473);
													v483 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v458), splat(v474 as u32)));
													v484 = add_r(v480, v483);
													v486 = add64(splat64(v137 as u64), cat_w(v484, R([vdupq_n_u32(0); 2])));
													v489 = a28.wrapping_add((((v474 as u64)).wrapping_mul(4u64)));
													v490 = (((base_on(&v472, (v489 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v490 == 4294967295u32)) {
														v501 = bsl_r(v472, splat(4294967295u32 as u32), v475);
														(v512, v513) = (v501, v476);
														break 'b98;
													} else {
														v503 = (((base_on(&v472, (v489 as u64)) as u64)) as *const u32).read_unaligned();
														v504 = bsl_r(v472, splat(v479 as u32), v476);
														v505 = add_r(v504, v483);
														v508 = ld_u32(base_on(&v472, 0u64.wrapping_add((v137 as u64))), ix_on(v472, v505), 1);
														v510 = bsl_r(v472, add_r(splat(v503 as u32), v508), v475);
														(v512, v513) = (v510, v504);
														break 'b98;
													}
												}
												{ let i = words2(v484); stj_u32(v472, v512, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v515 = bic_r(v472, v215);
												v516 = any(&v515);
												if v516 {
													v518 = v474.wrapping_add(1u32);
													if v516 {
														if ((v518 < 8u32)) {
															(v472, v473, v474, v475, v476) = (v515, v480, v518, v512, v513);
															continue 'l86;
														} else {
															(v493, v494, v495) = (v480, v512, v513);
															break 'b87;
														}
													} else {
														(v493, v494, v495) = (v480, v512, v513);
														break 'b87;
													}
												} else {
													(v493, v494, v495) = (v480, v512, v513);
													break 'b87;
												}
											}
										} else {
											(v493, v494, v495) = (v459, v460, v461);
											break 'b87;
										}
									}
									v496 = bic_r(v466, v215);
									v497 = any(&v496);
									if v497 {
										v526 = add_r(v458, splat(a31 as u32));
										(v457, v458, v459, v460, v461) = (v496, v526, v493, v494, v495);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_ranks_inner`, called.
pub(super) unsafe extern "C" fn i56b2a3dea46d64c5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<2>;
	let mut v239: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(97280), v6[0], v6[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i386f64506821c5ba(cx, fp.wrapping_add(97280), v6[0], v6[1], a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(97280), v6[0], v6[1], a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (fp as u64).wrapping_add(19968);
					v106 = (fp as u64).wrapping_add(26624);
					ic55cce682c4e3bad(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v67, v70, false);
					v108 = (fp as u64).wrapping_add(116736);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v106 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v115);
					v117 = (fp as u64).wrapping_add(35328);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(97280), v102[0], v102[1], v116, v112);
					v119 = (fp as u64).wrapping_add(100352);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v117 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v125 = (((v117.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v126);
					v128 = (fp as u64).wrapping_add(37632);
					v130 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v130);
					v132 = (fp as u64).wrapping_add(97280);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(40960);
					if646ffe564e7d69c(cx, fp.wrapping_add(97280), v102[0], v102[1], v131, v105, v136);
					v139 = (fp as u64).wrapping_add(122880);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v143 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v145 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v147 = (((v123.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v149 = clt_r(v93, splat(v147 as u32));
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						i2056a9af117265a1(cx, fp.wrapping_add(97280), v150[0], v150[1], v105, v113, v128, v127, v93[0], v93[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v158 = (((v132 as u64)) as *const u64).read_unaligned();
					v160 = (((v158.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = clt_r(v93, splat(v160 as u32));
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v167 = (((v132 as u64)) as *const u64).read_unaligned();
						v168 = (fp as u64).wrapping_add(97304);
						v169 = (((v168 as u64)) as *const u32).read_unaligned();
						v170 = (fp as u64).wrapping_add(97324);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						v172 = fla((fp as u64).wrapping_add(99840), 16);
						stj_u64(v163, splat64(v167 as u64), |j| (((fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v169 as u32), |j| (((fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v171 as u32), |j| (((fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v179 = fla((fp as u64).wrapping_add(44288), 16);
						cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(99840), &v163, 16);
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v182 = (((v132 as u64)) as *const u64).read_unaligned();
						v184 = (((v182.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v185 = { let c0: R<2> = splat(v184 as u32); iab917a0eebadf4fa(cx, fp.wrapping_add(97280), v163[0], v163[1], v179[0], v179[1], v179[2], v179[3], c0[0], c0[1], v93[0], v93[1]) };
						v187 = add_r(splat(v125 as u32), mul_r(splat(4u32 as u32), v185));
						stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v187, 1, v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = (fp as u64).wrapping_add(44800);
				i4faca9d74034b983(cx, fp.wrapping_add(97280), v102[0], v102[1], v105);
				v195 = (fp as u64).wrapping_add(112640);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 216);
				v197 = (((v193 as u64)) as *const u32).read_unaligned();
				v198 = (fp as u64).wrapping_add(51712);
				i4faca9d74034b983(cx, fp.wrapping_add(97280), v102[0], v102[1], v105);
				core::ptr::copy((v195 as u64) as *const u8, (v198 as u64) as *mut u8, 216);
				v202 = (((v198.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = v197.wrapping_add(v202);
				core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
				v205 = (((v132 as u64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v210 = clt_r(v93, splat(v203.wrapping_mul(v207) as u32));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = (fp as u64).wrapping_add(67584);
					i38bb5f5d0497942e(cx, fp.wrapping_add(97280), v211[0], v211[1], v105, v127);
					v216 = (fp as u64).wrapping_add(134144);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 472);
					v218 = (fp as u64).wrapping_add(58624);
					i7aa100186ca90a75(cx, fp.wrapping_add(97280), v211[0], v211[1], v128, v214, v127);
					v220 = (fp as u64).wrapping_add(124928);
					core::ptr::copy((v220 as u64) as *const u8, (v218 as u64) as *mut u8, 280);
					v222 = (fp as u64).wrapping_add(82688);
					i4faca9d74034b983(cx, fp.wrapping_add(97280), v211[0], v211[1], v105);
					core::ptr::copy((v195 as u64) as *const u8, (v222 as u64) as *mut u8, 216);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = (fp as u64).wrapping_add(89600);
					i4faca9d74034b983(cx, fp.wrapping_add(97280), v211[0], v211[1], v105);
					core::ptr::copy((v195 as u64) as *const u8, (v226 as u64) as *mut u8, 216);
					v230 = (((v226.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v231 = v225.wrapping_add(v230);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v233 = (((v132 as u64)) as *const u64).read_unaligned();
					v235 = (((v233.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v237 = i328b7f6aa24a8580(cx, fp.wrapping_add(97280), v211[0], v211[1], v218, v231.wrapping_mul(v235), v93[0], v93[1]);
					v239 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v237));
					stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v239, 1, v211, v93);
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

/// `enc_row`, called.
pub(super) unsafe extern "C" fn i56bf8b4517fefe6a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ldg_u32_o((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `sk_add`, called.
pub(super) unsafe extern "C" fn i56c11877d02781e2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v11: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: bool;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u8;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v94: u32;
	let mut v84: i64;
	let mut v86: u64;
	let mut v89: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v101: u32;
	let mut v105: bool;
	let mut v107: u64;
	let mut v111: i64;
	let mut v113: u32;
	let mut v189: bool;
	let mut v191: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: bool;
	let mut v195: bool;
	let mut v295: bool;
	let mut v126: u32;
	let mut v197: bool;
	let mut v200: bool;
	let mut v122: u64;
	let mut v123: u64;
	let mut v134: u32;
	let mut v203: u64;
	let mut v204: bool;
	let mut v207: bool;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: i64;
	let mut v169: u32;
	let mut v148: u64;
	let mut v149: i64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v173: u8;
	let mut v230: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v153: i64;
	let mut v154: i64;
	let mut v181: u32;
	let mut v231: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v215: u64;
	let mut v220: bool;
	let mut v159: u32;
	let mut v222: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v240: bool;
	let mut v245: i64;
	let mut v251: i64;
	let mut v256: u32;
	let mut v266: bool;
	let mut v269: i64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u64;
	let mut v275: u64;
	let mut v276: u8;
	let mut v279: u64;
	let mut v287: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b6: {
			v37 = (a1 as u64);
			v38 = if8af43e2f46016c2(cx, fp.wrapping_add(4096), v11[0], v11[1], 0u64, 0u32, v37);
			v40 = (((v38 as i64)) as u64);
			v42 = (v40.wrapping_shr(56u64 as u32) as u32);
			v44 = (v40.wrapping_shl(8u64 as u32) | 128u64);
			if ((((v44 & 9223372036854775808u64)) == 0u64)) {
				(v48, v49) = (v44, 0u32);
				'l5: loop {
					v50 = v48.wrapping_shl(1u64 as u32);
					v51 = v49.wrapping_add(1u32);
					v52 = any(&v11);
					if v52 {
						if ((((v50 & 9223372036854775808u64)) == 0u64)) {
							(v48, v49) = (v50, v51);
							continue 'l5;
						} else {
							v54 = v51;
							break 'b6;
						}
					} else {
						v54 = v51;
						break 'b6;
					}
				}
			} else {
				v54 = 0u32;
				break 'b6;
			}
		}
		'b13: {
			v55 = v54.wrapping_add(1u32);
			v56 = a0.wrapping_add(80u64);
			v58 = v56.wrapping_add(((v42 as u64)));
			v59 = (((v58 as u64)) as *const u8).read_unaligned();
			if ((v55 > ((v59 as u32)))) {
				(((v58 as u64)) as *mut u8).write_unaligned(((v55 as u8)));
				break 'b13;
			} else {
				break 'b13;
			}
		}
		'b18: {
			v75 = a0.wrapping_add(8u64);
			v76 = (((v75 as u64)) as *const u64).read_unaligned();
			if ((v76 == 3u64)) {
				'b19: {
					v79 = a0.wrapping_add(51536u64);
					v80 = v42.wrapping_mul(32u32);
					if ((v55 < 32u32)) {
						v94 = v55;
						break 'b19;
					} else {
						v94 = 32u32;
						break 'b19;
					}
				}
				v99 = v79.wrapping_add((((v80.wrapping_add(v94).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
				v100 = (a2 as u32);
				v101 = (((v99 as u64)) as *const u32).read_unaligned();
				(((v99 as u64)) as *mut u32).write_unaligned(v101.wrapping_add(v100));
				break 'b18;
			} else {
				break 'b18;
			}
		}
		v84 = (a2 as i64);
		i84ab72dcfb586f30(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, v38, v84);
		v86 = (((a0 as u64)) as *const u64).read_unaligned();
		(((a0 as u64)) as *mut u64).write_unaligned(v86.wrapping_add(a2));
		v89 = (((v75 as u64)) as *const u64).read_unaligned();
		if ((v89 == 2u64)) {
			v105 = i0ec3a8dc59ec6395(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1, a2);
			if v105 {
				return ;
			} else {
				v111 = (a0 as i64);
				v113 = 0u32;
				'l26: loop {
					'b39: {
						v114 = (v111 as u64);
						v115 = v114.wrapping_add(51536u64);
						(((v115.wrapping_add((((v113 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						v120 = any(&v11);
						if v120 {
							v126 = v113.wrapping_add(1u32);
							if v120 {
								if ((v126 < 8192u32)) {
									v113 = v126;
									continue 'l26;
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v122 = a0.wrapping_add(48u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						if ((0u64 < v123)) {
							v134 = 0u32;
							'l47: loop {
								'b57: {
									v135 = a0.wrapping_add(18768u64);
									v138 = v135.wrapping_add((((v134 as u64)).wrapping_mul(16u64)));
									v139 = v138.wrapping_add(0u64);
									v140 = (((v139 as u64)) as *const i64).read_unaligned();
									if ((v140 != (-1i64 as i64))) {
										v148 = v138.wrapping_add(8u64);
										v149 = (((v148 as u64)) as *const i64).read_unaligned();
										if ((v149 > (0i64 as i64))) {
											v153 = (((v139 as u64)) as *const i64).read_unaligned();
											v154 = (((v148 as u64)) as *const i64).read_unaligned();
											i3688bb905b0d290d(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, v153, ((v154 as u64)));
											break 'b57;
										} else {
											break 'b57;
										}
									} else {
										break 'b57;
									}
								}
								if v120 {
									v159 = v134.wrapping_add(1u32);
									if v120 {
										v162 = (v159 as u64);
										v163 = (((v122 as u64)) as *const u64).read_unaligned();
										if ((v162 < v163)) {
											v134 = v159;
											continue 'l47;
										} else {
											break 'b48;
										}
									} else {
										break 'b48;
									}
								} else {
									break 'b48;
								}
							}
						} else {
							break 'b48;
						}
					}
					i3688bb905b0d290d(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1, a2);
					v169 = 0u32;
					'l52: loop {
						'b66: {
							v170 = v114.wrapping_add(80u64);
							v172 = v170.wrapping_add(((v169 as u64)));
							v173 = i7d2d60db3a1a8e11(cx, fp.wrapping_add(4096), v11[0], v11[1], v114, v169);
							(((v172 as u64)) as *mut u8).write_unaligned(v173);
							if v120 {
								v181 = v169.wrapping_add(1u32);
								if v120 {
									if ((v181 < 256u32)) {
										v169 = v181;
										continue 'l52;
									} else {
										break 'b66;
									}
								} else {
									break 'b66;
								}
							} else {
								break 'b66;
							}
						}
						(((v114.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
						(((v114.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
						return ;
					}
				}
			}
		} else {
			v107 = (((v75 as u64)) as *const u64).read_unaligned();
			if ((v107 == 1u64)) {
				v189 = i2b9a933b53749320(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1, a2);
				if v189 {
					return ;
				} else {
					'b40: {
						v195 = (a1 >= (0i64 as i64));
						if v195 {
							v197 = (v37 < 4294967296u64);
							v200 = v197;
							break 'b40;
						} else {
							v200 = v195;
							break 'b40;
						}
					}
					'b49: {
						if v200 {
							v203 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
							v204 = (v203 < 1024u64);
							v207 = v204;
							break 'b49;
						} else {
							v207 = v200;
							break 'b49;
						}
					}
					'b60: {
						if v207 {
							i87aa60ef1b81029b(cx, fp.wrapping_add(3072), v11[0], v11[1], a0);
							v230 = 0u32;
							break 'b60;
						} else {
							v211 = (a0 as i64);
							v213 = 0u32;
							'l61: loop {
								v215 = ((v211 as u64)).wrapping_add(51536u64);
								(((v215.wrapping_add((((v213 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								v220 = any(&v11);
								if v220 {
									v222 = v213.wrapping_add(1u32);
									if v220 {
										if ((v222 < 8192u32)) {
											v213 = v222;
											continue 'l61;
										} else {
											v230 = 0u32;
											break 'b60;
										}
									} else {
										v230 = 0u32;
										break 'b60;
									}
								} else {
									v230 = 0u32;
									break 'b60;
								}
							}
						}
					}
					'l60: loop {
						'b75: {
							v231 = a0.wrapping_add(2384u64);
							v235 = (((v231.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v236 = (v235 as u64);
							if ((v236 == 0u64)) {
								break 'b75;
							} else {
								if v207 {
									v245 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									if8f66ef7334bead1(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, v245.wrapping_add(((v230 as i64))), v236);
									break 'b75;
								} else {
									v251 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									i3688bb905b0d290d(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, v251.wrapping_add(((v230 as i64))), v236);
									break 'b75;
								}
							}
						}
						'b88: {
							v240 = any(&v11);
							if v240 {
								v256 = v230.wrapping_add(1u32);
								if v240 {
									if ((v256 < 4096u32)) {
										v230 = v256;
										continue 'l60;
									} else {
										break 'b88;
									}
								} else {
									break 'b88;
								}
							} else {
								break 'b88;
							}
						}
						if v240 {
							if v207 {
								v266 = i0ec3a8dc59ec6395(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1, a2);
								return ;
							} else {
								'b98: {
									i3688bb905b0d290d(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1, a2);
									v269 = (a0 as i64);
									if v240 {
										v271 = 0u32;
										'l97: loop {
											v272 = (v269 as u64);
											v273 = v272.wrapping_add(80u64);
											v275 = v273.wrapping_add(((v271 as u64)));
											v276 = i7d2d60db3a1a8e11(cx, fp.wrapping_add(4096), v11[0], v11[1], v272, v271);
											(((v275 as u64)) as *mut u8).write_unaligned(v276);
											if v240 {
												v287 = v271.wrapping_add(1u32);
												if v240 {
													if ((v287 < 256u32)) {
														v271 = v287;
														continue 'l97;
													} else {
														break 'b98;
													}
												} else {
													break 'b98;
												}
											} else {
												break 'b98;
											}
										}
									} else {
										break 'b98;
									}
								}
								v279 = (v269 as u64);
								(((v279.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v279.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
								return ;
							}
						} else {
							return ;
						}
					}
				}
			} else {
				v191 = (((v75 as u64)) as *const u64).read_unaligned();
				if ((v191 == 0u64)) {
					v295 = ia80e717d9d29950c(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1, v84);
					if ((!v295)) {
						i7694e476bab08eb1(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1, a2);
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
}

/// `anti_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i56ead9d792c9b173(cx: Cx) {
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
	i09d7a995f62de142(cx, fp.wrapping_add(8192), v1[0], v1[1], v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64[0], v64[1]);
	return;
}

/// `same_key`, called.
pub(super) unsafe extern "C" fn i56f645942c1b957a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<2, 4>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = iff06ca1a26d8577a(cx, fp.wrapping_add(8704), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v36[0], v36[1]);
					v38 = iff06ca1a26d8577a(cx, fp.wrapping_add(8704), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v36[0], v36[1]);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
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

/// `consolidate_ranks_inner`, called.
pub(super) unsafe extern "C" fn i5701bdf3c2eab25a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<2>;
	let mut v239: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(97280), v6[0], v6[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i386f64506821c5ba(cx, fp.wrapping_add(97280), v6[0], v6[1], a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(97280), v6[0], v6[1], a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (fp as u64).wrapping_add(19968);
					v106 = (fp as u64).wrapping_add(26624);
					ic55cce682c4e3bad(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v67, v70, true);
					v108 = (fp as u64).wrapping_add(116736);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v106 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v115);
					v117 = (fp as u64).wrapping_add(35328);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(97280), v102[0], v102[1], v116, v112);
					v119 = (fp as u64).wrapping_add(100352);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v117 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v125 = (((v117.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v126);
					v128 = (fp as u64).wrapping_add(37632);
					v130 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v130);
					v132 = (fp as u64).wrapping_add(97280);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(40960);
					if646ffe564e7d69c(cx, fp.wrapping_add(97280), v102[0], v102[1], v131, v105, v136);
					v139 = (fp as u64).wrapping_add(122880);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v143 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v145 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v147 = (((v123.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v149 = clt_r(v93, splat(v147 as u32));
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						i2056a9af117265a1(cx, fp.wrapping_add(97280), v150[0], v150[1], v105, v113, v128, v127, v93[0], v93[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v158 = (((v132 as u64)) as *const u64).read_unaligned();
					v160 = (((v158.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = clt_r(v93, splat(v160 as u32));
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v167 = (((v132 as u64)) as *const u64).read_unaligned();
						v168 = (fp as u64).wrapping_add(97304);
						v169 = (((v168 as u64)) as *const u32).read_unaligned();
						v170 = (fp as u64).wrapping_add(97324);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						v172 = fla((fp as u64).wrapping_add(99840), 16);
						stj_u64(v163, splat64(v167 as u64), |j| (((fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v169 as u32), |j| (((fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v171 as u32), |j| (((fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v179 = fla((fp as u64).wrapping_add(44288), 16);
						cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(99840), &v163, 16);
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v182 = (((v132 as u64)) as *const u64).read_unaligned();
						v184 = (((v182.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v185 = { let c0: R<2> = splat(v184 as u32); iab917a0eebadf4fa(cx, fp.wrapping_add(97280), v163[0], v163[1], v179[0], v179[1], v179[2], v179[3], c0[0], c0[1], v93[0], v93[1]) };
						v187 = add_r(splat(v125 as u32), mul_r(splat(4u32 as u32), v185));
						stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v187, 1, v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = (fp as u64).wrapping_add(44800);
				i4faca9d74034b983(cx, fp.wrapping_add(97280), v102[0], v102[1], v105);
				v195 = (fp as u64).wrapping_add(112640);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 216);
				v197 = (((v193 as u64)) as *const u32).read_unaligned();
				v198 = (fp as u64).wrapping_add(51712);
				i4faca9d74034b983(cx, fp.wrapping_add(97280), v102[0], v102[1], v105);
				core::ptr::copy((v195 as u64) as *const u8, (v198 as u64) as *mut u8, 216);
				v202 = (((v198.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = v197.wrapping_add(v202);
				core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
				v205 = (((v132 as u64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v210 = clt_r(v93, splat(v203.wrapping_mul(v207) as u32));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = (fp as u64).wrapping_add(67584);
					i38bb5f5d0497942e(cx, fp.wrapping_add(97280), v211[0], v211[1], v105, v127);
					v216 = (fp as u64).wrapping_add(134144);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 472);
					v218 = (fp as u64).wrapping_add(58624);
					i7aa100186ca90a75(cx, fp.wrapping_add(97280), v211[0], v211[1], v128, v214, v127);
					v220 = (fp as u64).wrapping_add(124928);
					core::ptr::copy((v220 as u64) as *const u8, (v218 as u64) as *mut u8, 280);
					v222 = (fp as u64).wrapping_add(82688);
					i4faca9d74034b983(cx, fp.wrapping_add(97280), v211[0], v211[1], v105);
					core::ptr::copy((v195 as u64) as *const u8, (v222 as u64) as *mut u8, 216);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = (fp as u64).wrapping_add(89600);
					i4faca9d74034b983(cx, fp.wrapping_add(97280), v211[0], v211[1], v105);
					core::ptr::copy((v195 as u64) as *const u8, (v226 as u64) as *mut u8, 216);
					v230 = (((v226.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v231 = v225.wrapping_add(v230);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v233 = (((v132 as u64)) as *const u64).read_unaligned();
					v235 = (((v233.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v237 = i328b7f6aa24a8580(cx, fp.wrapping_add(97280), v211[0], v211[1], v218, v231.wrapping_mul(v235), v93[0], v93[1]);
					v239 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v237));
					stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v239, 1, v211, v93);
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

/// `wave_filter_write_inner`, called.
pub(super) unsafe extern "C" fn i571ea68ccf1bd3be(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v10: R<2>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: R<2>;
	v10 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(25088), v10[0], v10[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i386f64506821c5ba(cx, fp.wrapping_add(25088), v10[0], v10[1], a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(25088), v10[0], v10[1], a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = (fp as u64).wrapping_add(19712);
			v98 = v73.wrapping_add(24u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v10[0], v10[1], v59, v99);
			v102 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v103 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v10[0], v10[1], v59, v102);
			v105 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (fp as u64).wrapping_add(21248);
			i93a820c1c2c08525(cx, fp.wrapping_add(25088), v10[0], v10[1], v73, v100, v103, 8u32, v105, v107);
			v110 = (fp as u64).wrapping_add(28160);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 48);
			core::ptr::copy((v108 as u64) as *const u8, (v97 as u64) as *mut u8, 48);
			v115 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v120 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v10, v122);
			v124 = bic_r(v10, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v59, v128);
				v131 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v59, v131);
				v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v115), splat(3u32 as u32))));
				v141 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v124, v138), 1);
				v142 = (((v76 as u64)) as *const u32).read_unaligned();
				v145 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
				v146 = and_r(v124, v145);
				v147 = orr_r(v123, v146);
				v148 = bic_r(v124, v147);
				v149 = any(&v148);
				if v149 {
					v152 = v73.wrapping_add(20u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v148[0], v148[1], v59, v153);
					v155 = ibbb3d4af87395426(cx, fp.wrapping_add(25088), v148[0], v148[1], v129, v154, v132, v115[0], v115[1], v142, 5u32);
					v157 = ceq_r(v155, splat(4294967295u32 as u32));
					v158 = and_r(v148, v157);
					v159 = orr_r(v147, v158);
					v160 = bic_r(v148, v159);
					v161 = any(&v160);
					if v161 {
						'b16: {
							v164 = ic47bb35bfddba300(cx, fp.wrapping_add(25088), v160[0], v160[1], v129, v132, v115[0], v115[1], v142);
							v165 = v164;
							v166 = and_r(v160, v165);
							v167 = bic_r(v160, v165);
							v168 = any(&v166);
							if v168 {
								v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v173 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v172);
								v175 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v176 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v175);
								v177 = (((v152 as u64)) as *const u32).read_unaligned();
								v178 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v177);
								v179 = (((v98 as u64)) as *const u32).read_unaligned();
								v180 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v179);
								v182 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v182);
								v185 = { let c0: R<2> = and_r(v141, splat(268435455u32 as u32)); i2f8fef8fdd6d5337(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v129, v173, v176, v178, v180, v97, v132, v115[0], v115[1], v155[0], v155[1], 5u32, v183, c0[0], c0[1]) };
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v188 = any(&v167);
						if v188 {
							v191 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v192 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v191);
							v194 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v195 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v194);
							v196 = (((v152 as u64)) as *const u32).read_unaligned();
							v197 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v196);
							v198 = (((v98 as u64)) as *const u32).read_unaligned();
							v199 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v198);
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v201);
							v204 = { let c0: R<2> = and_r(v141, splat(268435455u32 as u32)); i2f8fef8fdd6d5337(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v129, v192, v195, v197, v199, v97, v132, v115[0], v115[1], v155[0], v155[1], 5u32, v202, c0[0], c0[1]) };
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
}

/// `probe_order`, called.
pub(super) unsafe extern "C" fn i5739d4afe6c9ead0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v96: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v168: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v177: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v120: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v197: R<4>;
	let mut v201: R<4>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v317: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v163: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v213: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v341: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v258: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v245: R<2>;
	let mut v266: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v284: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v29 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
		v30 = a1;
		v32 = sub64(v30, v29);
		v34 = lo::<2, 4>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v39 = lda_u32_o(add64(v29, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v40 = add_r(v34, splat(56u32 as u32));
		v44 = lda_u32_o(add64(v29, cat_w(add_r(v40, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v45 = add64(a0, splat64(336u64 as u64));
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v51 = lda_u32_o(add64(v29, cat_w(v35, R([vdupq_n_u32(0); 2]))), v6);
		sta_u32(v45, v6, (lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v67 = lda_u32_o(add64(v29, cat_w(v40, R([vdupq_n_u32(0); 2]))), v59);
			v71 = lo::<2, 4>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v95)), R([vdupq_n_u32(0); 2]))), v100);
								v109 = ib9497e70db111300(cx, fp.wrapping_add(4608), v100[0], v100[1], a0[0], a0[1], a0[2], a0[3], 0u32);
								v111 = bsl_r(v100, lt64s(v108, v109), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v151 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v124)), R([vdupq_n_u32(0); 2]))), v143);
									v152 = ib9497e70db111300(cx, fp.wrapping_add(4608), v143[0], v143[1], a0[0], a0[1], a0[2], a0[3], 0u32);
									v154 = bsl_r(v143, eq64(v151, v152), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v82 = lda_u32_o(add64(v29, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = add64(a0, splat64(300u64 as u64));
		v87 = lda_u32(v86, v85);
		v90 = and_r(v83, cge_r(v87, v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = ib9497e70db111300(cx, fp.wrapping_add(4608), v193[0], v193[1], a0[0], a0[1], a0[2], a0[3], v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, v197), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v183 = lda_u32_o(add64(v29, cat_w(v78, R([vdupq_n_u32(0); 2]))), v91);
				v187 = lo::<2, 4>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<2, 4>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v224 = lda_u8(add64(v29, cat_w(add_r(v187, v208), R([vdupq_n_u32(0); 2]))), v217);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = i1fc75c51b1fc3420(cx, fp.wrapping_add(4608), v228[0], v228[1], a0[0], a0[1], a0[2], a0[3], v208[0], v208[1], v77[0], v77[1]);
										v234 = bsl_r(v228, ceq_r(v232, splat((0i64 as i32) as u32)), v226);
										v237 = v234;
										break 'b55;
									} else {
										v237 = v226;
										break 'b55;
									}
								}
								v238 = v237;
								v239 = and_r(v217, v238);
								v240 = bsl_r(v239, v208, v209);
								v241 = orr_r(v210, v239);
								v242 = bic_r(v217, v241);
								v243 = any(&v242);
								if v243 {
									v245 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v242, v245, v240, v241);
									continue 'l33;
								} else {
									v213 = v240;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v249 = clt_r(v213, v74);
							v250 = and_r(v91, v249);
							v251 = any(&v250);
							if v251 {
								v254 = add_r(v213, splat(1u32 as u32));
								v255 = bsl_r(v250, v254, v213);
								(v264, v265) = (v250, v255);
								'l61: loop {
									'b69: {
										v266 = any(&v264);
										if v266 {
											v268 = clt_r(v265, v74);
											v269 = v268;
											v270 = and_r(v264, v269);
											v274 = lda_u8(add64(v29, cat_w(add_r(v187, v265), R([vdupq_n_u32(0); 2]))), v270);
											v278 = and_r(v268, ceq_r(v274, v189));
											v279 = and_r(v264, v278);
											v280 = any(&v279);
											if v280 {
												v284 = bsl_r(v279, add_r(v265, splat(1u32 as u32)), v265);
												(v264, v265) = (v279, v284);
												continue 'l61;
											} else {
												(v287, v288) = (v250, v265);
												break 'b69;
											}
										} else {
											(v287, v288) = (v250, v265);
											break 'b69;
										}
									}
									'l69: loop {
										v289 = any(&v287);
										if v289 {
											'b74: {
												v291 = cgt_r(v288, v254);
												v292 = v291;
												v293 = and_r(v287, v292);
												v294 = any(&v293);
												if v294 {
													v298 = { let c0: R<2> = sub_r(v288, splat(1u32 as u32)); i1fc75c51b1fc3420(cx, fp.wrapping_add(4608), v293[0], v293[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], v77[0], v77[1]) };
													v300 = bsl_r(v293, cne_r(v298, splat((0i64 as i32) as u32)), v291);
													v303 = v300;
													break 'b74;
												} else {
													v303 = v291;
													break 'b74;
												}
											}
											v304 = v303;
											v305 = and_r(v287, v304);
											v306 = any(&v305);
											if v306 {
												v309 = bsl_r(v305, sub_r(v288, splat(1u32 as u32)), v288);
												(v287, v288) = (v305, v309);
												continue 'l69;
											} else {
												v258 = v288;
												break 'b62;
											}
										} else {
											v258 = v288;
											break 'b62;
										}
									}
								}
							} else {
								v258 = v213;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(324u64 as u64)), v91, v213);
						sta_u32(add64(a0, splat64(328u64 as u64)), v91, v258);
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v314, v315, v316) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v317 = any(&v314);
				if v317 {
					v320 = clt_r(v315, v316);
					v321 = and_r(v314, v320);
					v322 = any(&v321);
					if v322 {
						v326 = R(core::array::from_fn(|r| vshlq_u32(add_r(v315, v316).0[r], vdupq_n_s32(-1))));
						v327 = lda_u32(v86, v321);
						v328 = i1fc75c51b1fc3420(cx, fp.wrapping_add(4608), v321[0], v321[1], a0[0], a0[1], a0[2], a0[3], v326[0], v326[1], v327[0], v327[1]);
						v330 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v328.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v331 = and_r(v321, v330);
						v332 = bic_r(v321, v330);
						v334 = bsl_r(v331, add_r(v326, splat(1u32 as u32)), v315);
						v335 = bsl_r(v332, v326, v316);
						v336 = bic_r(v321, v168);
						(v314, v315, v316) = (v336, v334, v335);
						continue 'l29;
					} else {
						(v339, v340) = (v169, v315);
						break 'b42;
					}
				} else {
					(v339, v340) = (v169, v315);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v341 = any(&v339);
					if v341 {
						'b58: {
							v348 = clt_r(v340, v39);
							v349 = v348;
							v350 = and_r(v339, v349);
							v351 = any(&v350);
							if v351 {
								v354 = lda_u32(v86, v350);
								v355 = i1fc75c51b1fc3420(cx, fp.wrapping_add(4608), v350[0], v350[1], a0[0], a0[1], a0[2], a0[3], v340[0], v340[1], v354[0], v354[1]);
								v357 = bsl_r(v350, ceq_r(v355, splat((0i64 as i32) as u32)), v348);
								v360 = v357;
								break 'b58;
							} else {
								v360 = v348;
								break 'b58;
							}
						}
						v361 = v360;
						v362 = and_r(v339, v361);
						v363 = any(&v362);
						if v363 {
							v366 = bsl_r(v362, add_r(v340, splat(1u32 as u32)), v340);
							v367 = bic_r(v362, v168);
							(v339, v340) = (v367, v366);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(324u64 as u64)), v169, v315);
				sta_u32(add64(a0, splat64(328u64 as u64)), v169, v340);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `clif_f17_start`, called.
#[inline]
pub(super) unsafe extern "C" fn i576eecbbeba4af17(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i703169638b860bd7(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
	v13 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v15 = clt_r(v8, v13);
	v16 = bic_r(v0, v15);
	return bsl_r(v16, v13, v8);
}

/// `consolidate_open_inner`, called.
pub(super) unsafe extern "C" fn i577bc7bee7c866ef(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v119: R<2>;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u32;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: bool;
	let mut v187: bool;
	let mut v184: u32;
	let mut v185: bool;
	let mut v190: u64;
	let mut v192: u64;
	let mut v197: u32;
	let mut v198: bool;
	let mut v205: bool;
	let mut v202: u32;
	let mut v203: bool;
	let mut v208: u64;
	let mut v210: u64;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(76288), v7[0], v7[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (fp as u64).wrapping_add(93184);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i386f64506821c5ba(cx, fp.wrapping_add(76288), v7[0], v7[1], a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(76288), v7[0], v7[1], a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			'b16: {
				v122 = (fp as u64).wrapping_add(20992);
				v123 = (fp as u64).wrapping_add(27648);
				ic55cce682c4e3bad(cx, fp.wrapping_add(76288), v7[0], v7[1], v53, v67, v70, true);
				v125 = (fp as u64).wrapping_add(95744);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
				core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
				v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v130 = (fp as u64).wrapping_add(34304);
				v131 = v67.wrapping_add(4u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = ie1a04c412fb097b9(cx, fp.wrapping_add(76288), v7[0], v7[1], v53, v132);
				v134 = (fp as u64).wrapping_add(36352);
				i9bfe04c43c9cc5c3(cx, fp.wrapping_add(76288), v7[0], v7[1], v133, v129);
				v136 = (fp as u64).wrapping_add(79360);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
				core::ptr::copy((v134 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
				v139 = (((v131 as u64)) as *const u32).read_unaligned();
				v140 = ie1a04c412fb097b9(cx, fp.wrapping_add(76288), v7[0], v7[1], v53, v139);
				id36e72ab165f603f(cx, fp.wrapping_add(76288), v7[0], v7[1], v130, a30[0], a30[1], a31, a27);
				v142 = cne_r(a30, splat(0u32 as u32));
				v143 = v142;
				v144 = bic_r(v7, v143);
				v145 = any(&v144);
				if v145 {
					v147 = (fp as u64).wrapping_add(76288);
					core::ptr::copy((v130 as u64) as *const u8, (v147 as u64) as *mut u8, 64);
					v149 = (((v147 as u64)) as *const u64).read_unaligned();
					v151 = (((v149.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = bsl_r(v144, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), v142);
					v156 = v153;
					break 'b16;
				} else {
					v156 = v142;
					break 'b16;
				}
			}
			v157 = v156;
			v158 = and_r(v7, v157);
			v159 = bic_r(v7, v158);
			v160 = any(&v159);
			if v160 {
				'b21: {
					v162 = (fp as u64).wrapping_add(38656);
					v164 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v165 = ie1a04c412fb097b9(cx, fp.wrapping_add(76288), v159[0], v159[1], v53, v164);
					v166 = (fp as u64).wrapping_add(76288);
					core::ptr::copy((v130 as u64) as *const u8, (v166 as u64) as *mut u8, 64);
					v168 = (((v166 as u64)) as *const u64).read_unaligned();
					v170 = (((v168.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v171 = (fp as u64).wrapping_add(41984);
					if646ffe564e7d69c(cx, fp.wrapping_add(76288), v159[0], v159[1], v165, v122, v170);
					v173 = (fp as u64).wrapping_add(101888);
					core::ptr::copy((v173 as u64) as *const u8, (v171 as u64) as *mut u8, 104);
					core::ptr::copy((v171 as u64) as *const u8, (v162 as u64) as *mut u8, 104);
					i9d7ea00a2248c9ac(cx, fp.wrapping_add(76288), v159[0], v159[1], v122, v130, v140, v162, 3u32, v78);
					v177 = v78.wrapping_add(360u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					v179 = (v178 != 0u32);
					if v179 {
						v187 = v179;
						break 'b21;
					} else {
						v184 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v185 = (v184 != 0u32);
						v187 = v185;
						break 'b21;
					}
				}
				'b24: {
					if ((!v187)) {
						v190 = (fp as u64).wrapping_add(45312);
						i38bb5f5d0497942e(cx, fp.wrapping_add(76288), v159[0], v159[1], v122, v140);
						v192 = (fp as u64).wrapping_add(113152);
						core::ptr::copy((v192 as u64) as *const u8, (v190 as u64) as *mut u8, 472);
						ic35f5ed8ec437d40(cx, fp.wrapping_add(76288), v159[0], v159[1], v140, v190, v78);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v197 = (((v177 as u64)) as *const u32).read_unaligned();
					v198 = (v197 != 0u32);
					if v198 {
						v205 = v198;
						break 'b27;
					} else {
						v202 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v203 = (v202 != 0u32);
						v205 = v203;
						break 'b27;
					}
				}
				if ((!v205)) {
					v208 = (fp as u64).wrapping_add(60416);
					i38bb5f5d0497942e(cx, fp.wrapping_add(76288), v159[0], v159[1], v122, v140);
					v210 = (fp as u64).wrapping_add(113152);
					core::ptr::copy((v210 as u64) as *const u8, (v208 as u64) as *mut u8, 472);
					ic331b81586dbf367(cx, fp.wrapping_add(76288), v159[0], v159[1], v122, v140, v208, v78);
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

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn i5793ec6c16195f48(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i6dd0aaea10bba260(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `packed_col`, called.
pub(super) unsafe extern "C" fn i57b0c8c4a34f60d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i71b77df53d5e168a(cx, fp.wrapping_add(0), v3[0], v3[1], v8, a1[0], a1[1]);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

