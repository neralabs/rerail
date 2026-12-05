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

/// `ch_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0061b3e9888bce32(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v39: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v20 = (((a0.wrapping_add(188u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		if ((v20 == 4294967295u32)) {
			v39 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = fla((cx.fp as u64).wrapping_add(14592), 352);
			v32 = fla((cx.fp as u64).wrapping_add(25856), 352);
			i3ddd6806beee67ac(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1, a0, v20, 0u32, a1, 1u32, a2);
			v34 = fla((cx.fp as u64).wrapping_add(67584), 352);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v1, 352);
			v37 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1, v31);
			v39 = v37;
			break 'b3;
		}
	}
	'b6: {
		v41 = cne_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v1, v41);
		v43 = any(&v42);
		if v43 {
			v45 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v20, v39);
			v46 = fla((cx.fp as u64).wrapping_add(14592), 80);
			id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v45);
			v48 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v42, 80);
			v50 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, v46, v39, splat(2u32 as u32));
			sta_u64(a3, v42, v50);
			(v54, v55) = (v42, 1u32);
			break 'b6;
		} else {
			(v54, v55) = (v7, v9);
			break 'b6;
		}
	}
	'b11: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			'b12: {
				if ((v22 == 4294967295u32)) {
					v66 = splat(4294967295u32 as u32);
					break 'b12;
				} else {
					if v57 {
						v72 = fla((cx.fp as u64).wrapping_add(14592), 352);
						v73 = fla((cx.fp as u64).wrapping_add(25856), 352);
						i3ddd6806beee67ac(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v56, a0, v22, 0u32, a1, 1u32, a2);
						v75 = fla((cx.fp as u64).wrapping_add(67584), 352);
						cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v56, 352);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v56, 352);
						v78 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v56, v72);
						v66 = v78;
						break 'b12;
					} else {
						v66 = splat(v9 as u32);
						break 'b12;
					}
				}
			}
			'b17: {
				v68 = cne_r(v66, splat(4294967295u32 as u32));
				v69 = and_r(v56, v68);
				v70 = any(&v69);
				if v70 {
					v81 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v69, a0, v22, v66);
					v82 = fla((cx.fp as u64).wrapping_add(14592), 80);
					id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v69, a0, v81);
					v84 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v69, 80);
					v86 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v69, v82, v66, splat(2u32 as u32));
					sta_u64(a3, v69, v86);
					v88 = bsl_r(v69, splat(4u32 as u32), splat(v55 as u32));
					v89 = orr_r(v54, v69);
					(v92, v93) = (v89, v88);
					break 'b17;
				} else {
					(v92, v93) = (v54, splat(v55 as u32));
					break 'b17;
				}
			}
			v94 = bic_r(v56, v92);
			v95 = any(&v94);
			if v95 {
				'b22: {
					if ((v24 == 4294967295u32)) {
						v102 = splat(4294967295u32 as u32);
						break 'b22;
					} else {
						if v95 {
							v108 = fla((cx.fp as u64).wrapping_add(14592), 352);
							v109 = fla((cx.fp as u64).wrapping_add(25856), 352);
							i3ddd6806beee67ac(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v94, a0, v24, 0u32, a1, 1u32, a2);
							v111 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v94, 352);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v94, 352);
							v114 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v94, v108);
							v102 = v114;
							break 'b22;
						} else {
							v102 = splat(v9 as u32);
							break 'b22;
						}
					}
				}
				'b27: {
					v104 = cne_r(v102, splat(4294967295u32 as u32));
					v105 = and_r(v94, v104);
					v106 = any(&v105);
					if v106 {
						v117 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v105, a0, v24, v102);
						v118 = fla((cx.fp as u64).wrapping_add(14592), 80);
						id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v105, a0, v117);
						v120 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v105, 80);
						v122 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v105, v118, v102, splat(2u32 as u32));
						sta_u64(a3, v105, v122);
						v124 = bsl_r(v105, splat(5u32 as u32), v93);
						v125 = orr_r(v92, v105);
						(v128, v129) = (v125, v124);
						break 'b27;
					} else {
						(v128, v129) = (v92, v93);
						break 'b27;
					}
				}
				v130 = bic_r(v94, v128);
				v131 = any(&v130);
				if v131 {
					'b32: {
						if ((v26 == 4294967295u32)) {
							v138 = splat(4294967295u32 as u32);
							break 'b32;
						} else {
							if v131 {
								v147 = fla((cx.fp as u64).wrapping_add(14592), 352);
								v148 = fla((cx.fp as u64).wrapping_add(25856), 352);
								i3ddd6806beee67ac(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v130, a0, v26, 0u32, a1, 1u32, a2);
								v150 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v130, 352);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v130, 352);
								v153 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v130, v147);
								v138 = v153;
								break 'b32;
							} else {
								v138 = splat(v9 as u32);
								break 'b32;
							}
						}
					}
					v140 = cne_r(v138, splat(4294967295u32 as u32));
					v141 = and_r(v130, v140);
					v142 = bsl_r(v141, splat(6u32 as u32), v129);
					v143 = orr_r(v128, v141);
					v144 = bic_r(v130, v143);
					v145 = bsl_r(v144, splat(0u32 as u32), v142);
					v62 = v145;
					break 'b11;
				} else {
					v62 = v129;
					break 'b11;
				}
			} else {
				v62 = v93;
				break 'b11;
			}
		} else {
			v62 = splat(v55 as u32);
			break 'b11;
		}
	}
	return v62;
}

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00a0b94812404cc3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v55: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v146: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v180: R<1>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v221: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v4);
		v30 = add64(a0, splat64(176u64 as u64));
		v31 = lda_u64(v30, v4);
		v35 = lda_u32(add64(v31, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
		v36 = i570f05e496b968e7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v29, v35);
		v37 = ceq_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = bic_r(v4, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(192u64 as u64));
			v43 = lda_u64(v42, v39);
			v44 = lda_u64(v42, v39);
			v46 = lda_u32(add64(a0, splat64(200u64 as u64)), v39);
			v48 = lda_u32(add64(v44, splat64(324u64 as u64)), v39);
			v55 = lda_u32(add64(v43, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v48, v46), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
			v62 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v55), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
			v64 = bsl_r(v39, cne_r(v62, v36), v37);
			v67 = v64;
			break 'b3;
		} else {
			v67 = v37;
			break 'b3;
		}
	}
	'b6: {
		v68 = v67;
		v69 = bic_r(v4, v68);
		v70 = any(&v69);
		if v70 {
			v72 = add64(a0, splat64(208u64 as u64));
			v73 = add64(a0, splat64(192u64 as u64));
			v74 = lda_u64(v73, v69);
			v75 = lda_u64(v73, v69);
			v77 = lda_u32(add64(a0, splat64(200u64 as u64)), v69);
			v79 = lda_u32(add64(v75, splat64(324u64 as u64)), v69);
			v86 = lda_u32(add64(v74, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v79, v77), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v69);
			v87 = idcda14a696a632c8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v69, v72, v86);
			v89 = bsl_r(v69, ceq_r(v87, R([vdupq_n_u32(0); 1])), v67);
			v92 = v89;
			break 'b6;
		} else {
			v92 = v67;
			break 'b6;
		}
	}
	'b11: {
		v93 = v92;
		v94 = and_r(v4, v93);
		v95 = bic_r(v4, v94);
		v96 = any(&v95);
		if v96 {
			v98 = lda_u64(v28, v95);
			v105 = lda_u32(add64(v98, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v36), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v95);
			v106 = add64(a0, splat64(192u64 as u64));
			v107 = lda_u64(v106, v95);
			v108 = lda_u64(v106, v95);
			v110 = lda_u32(add64(a0, splat64(200u64 as u64)), v95);
			v112 = lda_u32(add64(v108, splat64(324u64 as u64)), v95);
			v119 = lda_u32(add64(v107, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v112, v110), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v95);
			v121 = ceq_r(v105, splat(4294967295u32 as u32));
			v122 = and_r(v95, v121);
			v123 = orr_r(v94, v122);
			v124 = bic_r(v95, v123);
			v125 = any(&v124);
			if v125 {
				(v132, v133, v134, v135, v136, v137, v138) = (v124, 0u32, splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v123, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v139 = any(&v132);
						if v139 {
							v146 = lda_u64(v30, v132);
							v150 = lda_u32(add64(v146, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v132);
							v151 = bsl_r(v132, v150, v134);
							v153 = clt_r(splat(v133 as u32), v151);
							v154 = and_r(v132, v153);
							v155 = any(&v154);
							if v155 {
								'b20: {
									v162 = bsl_r(v154, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v133))) as u32)), v135);
									v163 = lda_u64(v30, v154);
									v166 = lda_u32(add64(v163, cat_w(v162, R([vdupq_n_u32(0); 1]))), v154);
									v167 = ceq_r(v166, splat(3u32 as u32));
									v168 = v167;
									v169 = and_r(v154, v168);
									v170 = any(&v169);
									if v170 {
										v173 = lda_u64(v28, v169);
										v174 = i020178b9713046f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v169, a0, v173, v36, v105, v119, splat(v133 as u32));
										v175 = lda_u64(v28, v169);
										v176 = lda_u64(v30, v169);
										v180 = lda_u32(add64(v176, cat_w(add_r(v162, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v169);
										v183 = i020178b9713046f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v169, a0, v175, v36, v105, v119, and_r(R(core::array::from_fn(|r| vshlq_u32(v180.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v185 = bsl_r(v169, ne64(v174, v183), v167);
										v188 = v185;
										break 'b20;
									} else {
										v188 = v167;
										break 'b20;
									}
								}
								'b25: {
									v189 = v188;
									v190 = and_r(v154, v189);
									v191 = bsl_r(v190, splat(if false { u32::MAX } else { 0 }), v136);
									v192 = orr_r(v137, v190);
									v193 = bic_r(v154, v192);
									v194 = any(&v193);
									if v194 {
										'b26: {
											v196 = ceq_r(v166, splat(4u32 as u32));
											v198 = orr_r(v196, ceq_r(v166, splat(5u32 as u32)));
											v199 = v198;
											v200 = and_r(v193, v199);
											v201 = any(&v200);
											if v201 {
												v210 = lda_u64(v28, v200);
												v211 = i020178b9713046f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v200, a0, v210, v36, v105, v119, splat(v133 as u32));
												v212 = lda_u64(v30, v200);
												v216 = lda_u32(add64(v212, cat_w(add_r(v162, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v200);
												v217 = cat_w(v216, R([vdupq_n_u32(0); 1]));
												v221 = lda_u32(add64(v212, cat_w(add_r(v162, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v200);
												v226 = bsl_w(v200, orr_r(v217, shl64(cat_w(v221, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v138);
												v228 = bsl_r(v200, ne64(v211, v226), v198);
												(v231, v232) = (v228, v226);
												break 'b26;
											} else {
												(v231, v232) = (v198, v138);
												break 'b26;
											}
										}
										v233 = v231;
										v234 = and_r(v193, v233);
										v235 = bsl_r(v234, splat(if false { u32::MAX } else { 0 }), v191);
										v236 = orr_r(v192, v234);
										(v204, v205, v206) = (v236, v235, v232);
										break 'b25;
									} else {
										(v204, v205, v206) = (v192, v191, v138);
										break 'b25;
									}
								}
								v207 = bic_r(v154, v204);
								v208 = any(&v207);
								if v208 {
									v238 = v133.wrapping_add(1u32);
									(v132, v133, v134, v135, v136, v137, v138) = (v207, v238, v151, v162, v205, v204, v206);
									continue 'l12;
								} else {
									(v141, v142) = (v204, v205);
									break 'b17;
								}
							} else {
								(v141, v142) = (v137, v136);
								break 'b17;
							}
						} else {
							(v141, v142) = (v137, v136);
							break 'b17;
						}
					}
					v143 = bic_r(v124, v141);
					v144 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), v142);
					v128 = v144;
					break 'b11;
				}
			} else {
				v128 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v128 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v128;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00aaa0637410a674(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00d88ccd4bced0c5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	v2 = k;
	v8 = add_r(a1, splat(24u32 as u32));
	v11 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v8), 1);
	v13 = v11;
	v15 = and_r(v8, splat(((18446744073709551608u64 as u32)) as u32));
	v17 = add_r(v15, mul_r(v13, splat(8u32 as u32)));
	v18 = a2.wrapping_mul(776u32);
	v19 = add_r(v17, splat(v18 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	return v22;
}

/// `merge_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00e7c9d012642ed8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v119: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: bool;
	let mut v188: bool;
	let mut v185: u32;
	let mut v186: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v198: u32;
	let mut v199: bool;
	let mut v206: bool;
	let mut v203: u32;
	let mut v204: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(93184);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, v59);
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
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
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
				v122 = fla((cx.fp as u64).wrapping_add(20992), 208);
				v123 = fla((cx.fp as u64).wrapping_add(27648), 208);
				ibd58b3390a360c94(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v67, v70, false);
				v125 = fla((cx.fp as u64).wrapping_add(95744), 208);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(95744), &v7, 208);
				cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
				v129 = ld_u32(((cx.fp as u64).wrapping_add(27648).wrapping_add(204u64)) as *const u8, iota(0), 208);
				v130 = fla((cx.fp as u64).wrapping_add(34304), 64);
				v131 = v67.wrapping_add(4u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v132);
				v134 = fla((cx.fp as u64).wrapping_add(36352), 64);
				i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v133, v129);
				v136 = fla((cx.fp as u64).wrapping_add(79360), 64);
				cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(79360), &v7, 64);
				cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
				v139 = (((v131 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v139);
				if06cd6be76f4b0f2(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v130, a30, a31, a27);
				v142 = cne_r(a30, splat(0u32 as u32));
				v143 = v142;
				v144 = bic_r(v7, v143);
				v145 = any(&v144);
				if v145 {
					v147 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v144, 64);
					v149 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v150 = (((cx.fp as u64).wrapping_add(76288).wrapping_add(first(&v144) as u64 * 64)) as *const u64).read_unaligned();
					v152 = (((v150.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v154 = bsl_r(v144, splat(if ((v152 != 0u32)) { u32::MAX } else { 0 }), v142);
					v157 = v154;
					break 'b16;
				} else {
					v157 = v142;
					break 'b16;
				}
			}
			v158 = v157;
			v159 = and_r(v7, v158);
			v160 = bic_r(v7, v159);
			v161 = any(&v160);
			if v161 {
				'b21: {
					v163 = fla((cx.fp as u64).wrapping_add(38656), 104);
					v165 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v53, v165);
					v167 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v160, 64);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v171 = lda_u32(add64(v169, splat64(4u64 as u64)), v160);
					v172 = fla((cx.fp as u64).wrapping_add(41984), 104);
					ia698202e575b341e(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v166, v122, v171);
					v174 = fla((cx.fp as u64).wrapping_add(101888), 104);
					cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(101888), &v160, 104);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v160, 104);
					if93f5bba4db8f052(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v130, v140, v163, 2u32, v78);
					v178 = v78.wrapping_add(360u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = (v179 != 0u32);
					if v180 {
						v188 = v180;
						break 'b21;
					} else {
						v185 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v186 = (v185 != 0u32);
						v188 = v186;
						break 'b21;
					}
				}
				'b24: {
					if ((!v188)) {
						v191 = fla((cx.fp as u64).wrapping_add(45312), 472);
						i343966864d80651d(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140);
						v193 = fla((cx.fp as u64).wrapping_add(113152), 472);
						cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(113152), &v160, 472);
						i7a34a7feed9567f9(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v140, v191, v78);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v198 = (((v178 as u64)) as *const u32).read_unaligned();
					v199 = (v198 != 0u32);
					if v199 {
						v206 = v199;
						break 'b27;
					} else {
						v203 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v204 = (v203 != 0u32);
						v206 = v204;
						break 'b27;
					}
				}
				if ((!v206)) {
					v209 = fla((cx.fp as u64).wrapping_add(60416), 472);
					i343966864d80651d(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140);
					v211 = fla((cx.fp as u64).wrapping_add(113152), 472);
					cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(113152), &v160, 472);
					i855605bb3eed83d3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140, v209, v78);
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

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00fcec338b3c36ef(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i83700040d1c55492(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0149b0a12545c53a(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	id9a91de4d379973b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i017eeafdff8bdad7(cx: Cx) {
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
	ib45f4d728a7921b1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_add_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01bf8c6ceb0bec90(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v11: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v41: R<1>;
	let mut v43: u64;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v118: R<2>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<2>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<2>;
	let mut v98: i64;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	v11 = k;
	v27 = a1;
	v28 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<1, 2>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i0572076b7858c01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<1, 2>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words1(v55); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<1, 2>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01d09cd0e76f57f3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v2 = k;
		v11 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v16);
			v27 = ia19bc89ec6e34b51(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01e8d751f1e3c1e5(cx: Cx) {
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
	i82f138e127fc8d27(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i020178b9713046f3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i6681cb856185277a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i7cd9a24cf6452819(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i4e0d217c59440f5d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, a4, v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v48 = add64(v45, splat64(v47 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i7cd9a24cf6452819(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v51 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i4e0d217c59440f5d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v50);
						v53 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v51, a4, splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let i = words1(iota(0)); stj_u64(v36, v56, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v65 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v36);
			v66 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v67 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v68 = i45419122977319e7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, a0, v65, v66, v67);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v88 = ic59ec7a5fd4ec438(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v74, a0, v87);
				v89 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v90 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v94 = lda_u32(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 1])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0242a17b97d23734(cx: Cx) {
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
	i33c279a8fd4acd23(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03127f45d1b2baf0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v192: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(105984);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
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
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v116 = fla((cx.fp as u64).wrapping_add(26624), 208);
				ibd58b3390a360c94(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v70, v73, true);
				v118 = fla((cx.fp as u64).wrapping_add(108544), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(108544), &v103, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v103, 208);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26624).wrapping_add(184u64)) as *const u8, iota(0), 208);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
				v125 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(92160), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(92160), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v103, 64);
				v134 = (((v126 as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v134);
				v136 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v138 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v138);
				v140 = fla((cx.fp as u64).wrapping_add(89088), 64);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v142 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v103);
				v145 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ia698202e575b341e(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v139, v115, v144);
				v147 = fla((cx.fp as u64).wrapping_add(114688), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(114688), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v151 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v153 = lda_u32(add64(v151, splat64(0u64 as u64)), v103);
				v155 = clt_r(v84, v153);
				v156 = and_r(v103, v155);
				v157 = any(&v156);
				if v157 {
					id0a5d7e5410a567c(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v156, v115, v125, v84);
					i0c64e153e05fde99(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v156, v115, v125, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v164 = fla((cx.fp as u64).wrapping_add(44288), 216);
				i427e7b16e60bf5dd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v115);
				v166 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(104448), &v103, 216);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(44288)) as *const u8, iota(0), 216);
				v169 = fla((cx.fp as u64).wrapping_add(51200), 216);
				i427e7b16e60bf5dd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(104448), &v103, 216);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v176 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v178 = lda_u32(add64(v176, splat64(4u64 as u64)), v103);
				v181 = clt_r(v84, mul_r(v174, v178));
				v182 = and_r(v103, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((cx.fp as u64).wrapping_add(58112), 472);
					i343966864d80651d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v182, v115, v135);
					v187 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(58112), (cx.fp as u64).wrapping_add(125952), &v182, 472);
					i79f82e6d158e5e48(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v182, v135, v136, v185, v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v192 = i437f4d29188366a9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v122);
			cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
			v194 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
			v196 = lda_u32(add64(v194, splat64(4u64 as u64)), v103);
			v199 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v196, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v201, v202) = (v103, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v203 = any(&v201);
					if v203 {
						v212 = clt_r(v202, v199);
						v213 = and_r(v201, v212);
						v214 = any(&v213);
						if v214 {
							v218 = bsl_r(v213, mul_r(v202, splat(2u32 as u32)), v202);
							(v201, v202) = (v213, v218);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v207 = clt_r(v84, mul_r(v192, v202));
				v208 = and_r(v103, v207);
				v209 = any(&v208);
				if v209 {
					v221 = fla((cx.fp as u64).wrapping_add(73216), 472);
					i343966864d80651d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v208, v115, v135);
					v223 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(73216), (cx.fp as u64).wrapping_add(125952), &v208, 472);
					i0c7c0f52e73a9a10(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v208, v115, v135, v221, v84);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i031490643b7875bc(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = i1f7d4a17772e022e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, v6);
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i4795b617dad4b1ae(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v6, a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 1])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}

/// `sk_page_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03434eea15c775fb(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<1, 2>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
			{ let i = words1(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i037dc62a41418866(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ib53930d45ae5310c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03c428b34d3f2aff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i1b5665a39ffce30c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03fa8477345429f1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v26: R<1>;
	let mut v49: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ic78608ee3b861ff0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20, v21) = (v0, v15, splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v30 = cne_r(v18, splat(4294967295u32 as u32));
				v31 = and_r(v17, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i658e973a1ae567c4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v18);
					v39 = bsl_r(v31, R(core::array::from_fn(|r| vshlq_u32(and_r(v35, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v19);
					v41 = ceq_r(v39, splat(a2 as u32));
					v42 = and_r(v31, v41);
					v43 = bsl_r(v42, v18, v20);
					v44 = orr_r(v21, v42);
					v45 = bic_r(v31, v44);
					v46 = any(&v45);
					if v46 {
						v49 = i49b60a67bd308525(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, a0, a1, v18);
						(v17, v18, v19, v20, v21) = (v45, v49, v39, v43, v44);
						continue 'l1;
					} else {
						(v24, v25) = (v44, v43);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0409a5a0feefe2a0(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words1(v10)[first(&v3) & 15] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i042a5be0099fd25a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64, a5: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v31: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v19 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v19 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v24 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i3ddd6806beee67ac(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v19, 0u32, a1, 1u32, a2);
			v26 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v29 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v23);
			(v33, v34, v35, v36, v37, v38, v39, v40) = (v0, v29, splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v41 = any(&v33);
					if v41 {
						v49 = cne_r(v34, splat(4294967295u32 as u32));
						v50 = and_r(v33, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v54 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v19, v34);
								v55 = fla((cx.fp as u64).wrapping_add(37632), 80);
								id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								v57 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v59 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v55, v34, splat(2u32 as u32));
								v60 = bsl_w(v50, v59, v35);
								v61 = eq64(v60, splat64(a3 as u64));
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = any(&v63);
								if v64 {
									v67 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v19, v34);
									id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v67);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v63, 80);
									v70 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, v55, v34, splat(3u32 as u32));
									v71 = bsl_w(v63, v70, v36);
									v73 = bsl_r(v63, eq64(v71, splat64(a4 as u64)), v61);
									(v76, v77) = (v73, v71);
									break 'b12;
								} else {
									(v76, v77) = (v61, v36);
									break 'b12;
								}
							}
							'b15: {
								v78 = v76;
								v79 = and_r(v50, v78);
								v80 = any(&v79);
								if v80 {
									v82 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v19, v34);
									id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v82);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v79, 80);
									v85 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, v55, v34, splat(4u32 as u32));
									v86 = bsl_w(v79, v85, v37);
									v89 = bsl_r(v79, eq64(v86, splat64(((a5 as i64)) as u64)), v76);
									(v92, v93) = (v89, v86);
									break 'b15;
								} else {
									(v92, v93) = (v76, v37);
									break 'b15;
								}
							}
							'b18: {
								v94 = v92;
								v95 = and_r(v50, v94);
								v96 = any(&v95);
								if v96 {
									v98 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v19, v34);
									id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v98);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v95, 80);
									v101 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, v55, v34, splat(5u32 as u32));
									v102 = bsl_w(v95, v101, v38);
									v104 = bsl_r(v95, (lo::<1, 2>(v102)), v39);
									v105 = orr_r(v40, v95);
									(v108, v109, v110) = (v105, v102, v104);
									break 'b18;
								} else {
									(v108, v109, v110) = (v40, v38, v39);
									break 'b18;
								}
							}
							v111 = bic_r(v50, v108);
							v112 = any(&v111);
							if v112 {
								v114 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v23);
								(v33, v34, v35, v36, v37, v38, v39, v40) = (v111, v114, v60, v77, v93, v109, v110, v108);
								continue 'l4;
							} else {
								(v43, v44) = (v108, v110);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v43);
				v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
				v31 = v46;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i042e131b2a185514(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	if5c757c2a766af63(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04541ec5110a7d73(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = i4650a6df42a8097d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `wv_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i046f8fe0e51cd640(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i461ec06ba2ca7b1d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32(add64(add64(a0, splat64(32u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i047a22568c38d497(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v192: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(105984);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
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
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v116 = fla((cx.fp as u64).wrapping_add(26624), 208);
				ibd58b3390a360c94(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v70, v73, false);
				v118 = fla((cx.fp as u64).wrapping_add(108544), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(108544), &v103, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v103, 208);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26624).wrapping_add(184u64)) as *const u8, iota(0), 208);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
				v125 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(92160), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(92160), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v103, 64);
				v134 = (((v126 as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v134);
				v136 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v138 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v56, v138);
				v140 = fla((cx.fp as u64).wrapping_add(89088), 64);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v142 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v103);
				v145 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ia698202e575b341e(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v139, v115, v144);
				v147 = fla((cx.fp as u64).wrapping_add(114688), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(114688), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v151 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v153 = lda_u32(add64(v151, splat64(0u64 as u64)), v103);
				v155 = clt_r(v84, v153);
				v156 = and_r(v103, v155);
				v157 = any(&v156);
				if v157 {
					id0a5d7e5410a567c(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v156, v115, v125, v84);
					i0c64e153e05fde99(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v156, v115, v125, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v164 = fla((cx.fp as u64).wrapping_add(44288), 216);
				i427e7b16e60bf5dd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v115);
				v166 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(104448), &v103, 216);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(44288)) as *const u8, iota(0), 216);
				v169 = fla((cx.fp as u64).wrapping_add(51200), 216);
				i427e7b16e60bf5dd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(104448), &v103, 216);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v176 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v178 = lda_u32(add64(v176, splat64(4u64 as u64)), v103);
				v181 = clt_r(v84, mul_r(v174, v178));
				v182 = and_r(v103, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((cx.fp as u64).wrapping_add(58112), 472);
					i343966864d80651d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v182, v115, v135);
					v187 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(58112), (cx.fp as u64).wrapping_add(125952), &v182, 472);
					i79f82e6d158e5e48(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v182, v135, v136, v185, v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v192 = i437f4d29188366a9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v103, v122);
			cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v103, 64);
			v194 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
			v196 = lda_u32(add64(v194, splat64(4u64 as u64)), v103);
			v199 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v196, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v201, v202) = (v103, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v203 = any(&v201);
					if v203 {
						v212 = clt_r(v202, v199);
						v213 = and_r(v201, v212);
						v214 = any(&v213);
						if v214 {
							v218 = bsl_r(v213, mul_r(v202, splat(2u32 as u32)), v202);
							(v201, v202) = (v213, v218);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v207 = clt_r(v84, mul_r(v192, v202));
				v208 = and_r(v103, v207);
				v209 = any(&v208);
				if v209 {
					v221 = fla((cx.fp as u64).wrapping_add(73216), 472);
					i343966864d80651d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v208, v115, v135);
					v223 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(73216), (cx.fp as u64).wrapping_add(125952), &v208, 472);
					i0c7c0f52e73a9a10(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v208, v115, v135, v221, v84);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

