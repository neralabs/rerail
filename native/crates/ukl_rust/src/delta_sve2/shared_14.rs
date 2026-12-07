//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `po_cols`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31f535b76e76604c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v160: R<4>;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<4>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v164: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v124: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	v1 = k;
	v160 = fla((fp as u64).wrapping_add(0), 4);
	v161 = (fp as u64).wrapping_add(0);
	v162 = a4.wrapping_sub(v161);
	v163 = add64(v160, splat64(v162 as u64));
	v16 = ie99fc1e9f1f56c51(cx, fp.wrapping_add(14336), v1, a0, a1, a2);
	{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v18 = fla((fp as u64).wrapping_add(12800), 4);
	v164 = (fp as u64).wrapping_add(12800);
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v21, v22, v23, v24) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v25 = any(&v21);
			if v25 {
				v40 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v41 = clt_r(v40, v16);
				v42 = v41;
				v43 = and_r(v21, v42);
				v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v47 = and_r(v41, clt_r(v44, splat(16u32 as u32)));
				v48 = and_r(v21, v47);
				v49 = any(&v48);
				if v49 {
					'b13: {
						v52 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v53 = fla((fp as u64).wrapping_add(13056), 8);
						v54 = lda_u64(a1, v48);
						v55 = add64(a1, splat64(72u64 as u64));
						v56 = lda_u64(a1, v48);
						v57 = id950aed209097514(cx, fp.wrapping_add(26624), v48, a0, v56, v55, a2);
						v58 = i285796cfc1dd7dbc(cx, fp.wrapping_add(26624), v48, a0, v54, v55, v57, v52, v53);
						v59 = ceq_r(v58, splat(4u32 as u32));
						v62 = orr_r(v59, ceq_r(v58, splat(5u32 as u32)));
						v63 = and_r(v48, v62);
						v64 = bic_r(v48, v62);
						v65 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v68 = bsl_r(v63, orr_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v65.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v22);
						v69 = any(&v64);
						if v69 {
							'b17: {
								v72 = ceq_r(v58, splat(1u32 as u32));
								v73 = v72;
								v74 = and_r(v64, v73);
								v75 = any(&v74);
								if v75 {
									v82 = ld64n((fp as u64).wrapping_add(13056) as u64);
									v83 = i1d347e08ff95399e(cx, fp.wrapping_add(14336), v74, a0, a1, v82, a3);
									v84 = bsl_r(v74, v83, v72);
									v87 = v84;
									break 'b17;
								} else {
									v87 = v72;
									break 'b17;
								}
							}
							v88 = v87;
							v89 = and_r(v64, v88);
							v90 = bic_r(v64, v88);
							v91 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v94 = bsl_r(v89, orr_r(v68, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v91.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v68);
							v95 = any(&v90);
							if v95 {
								'b27: {
									v97 = and_r(v90, v73);
									v98 = bic_r(v90, v73);
									v99 = any(&v97);
									if v99 {
										{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v97, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b27;
									} else {
										break 'b27;
									}
								}
								v106 = ceq_r(v58, splat(6u32 as u32));
								v107 = and_r(v98, v106);
								v108 = bic_r(v98, v106);
								v109 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v112 = bsl_r(v107, orr_r(v23, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v109.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v23);
								v113 = ceq_r(v58, splat(0u32 as u32));
								v114 = v113;
								v115 = and_r(v108, v114);
								v116 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v120 = and_r(v113, clt_r(add_r(v116, splat(1u32 as u32)), v16));
								v121 = and_r(v108, v120);
								v122 = bsl_r(v121, splat(1u32 as u32), v24);
								(v78, v79, v80) = (v94, v112, v122);
								break 'b13;
							} else {
								(v78, v79, v80) = (v94, v23, v24);
								break 'b13;
							}
						} else {
							(v78, v79, v80) = (v68, v23, v24);
							break 'b13;
						}
					}
					if v49 {
						v124 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = add_r(v124, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v48, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v21, v22, v23, v24) = (v48, v78, v79, v80);
						continue 'l1;
					} else {
						(v27, v28, v29) = (v80, v78, v79);
						break 'b6;
					}
				} else {
					(v27, v28, v29) = (v24, v22, v23);
					break 'b6;
				}
			} else {
				(v27, v28, v29) = (v24, v22, v23);
				break 'b6;
			}
		}
		'b16: {
			v30 = if5f2f2e873c1ecc6(cx, fp.wrapping_add(14336), v1, a0, a1, a2);
			v31 = lda_u64(a1, v1);
			v33 = lda_u32_o(add64(v31, splat64(428u64 as u64)), v1);
			v36 = eq64(v30, cat_w(v33, R([vdupq_n_u32(0); 2])));
			v37 = and_r(v1, v36);
			v38 = any(&v37);
			if v38 {
				'b20: {
					v129 = ceq_r(v27, splat(0u32 as u32));
					v130 = v129;
					v131 = and_r(v37, v130);
					v132 = any(&v131);
					if v132 {
						v143 = lda_u64(a1, v131);
						v144 = i847fc213289caaa0(cx, fp.wrapping_add(14336), v131, a0, a1, a2);
						v145 = i27a868151a1995ed(cx, fp.wrapping_add(14336), v131, v143, v144, v16, v28, v29, v164);
						v147 = bsl_r(v131, cne_r(v145, splat(4294967295u32 as u32)), v129);
						v150 = v147;
						break 'b20;
					} else {
						v150 = v129;
						break 'b20;
					}
				}
				v151 = v150;
				v152 = bic_r(v37, v151);
				{ let v = bsl_r(v152, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = i326b0f615a39864a(cx, fp.wrapping_add(14336), v1, a0, a1, a2, a3);
		{ let v = v135; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v137 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v139 = cne_r(v137, splat(2u32 as u32));
		v140 = and_r(v1, v139);
		v141 = any(&v140);
		if v141 {
			v156 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			{ let v = v156; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v162 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			return v28;
		} else {
			return v28;
		}
	}
}

/// `ch_analyse`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31f961078354d07b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v71: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v82: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: u64;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v280: R<4>;
	let mut v284: R<4>;
	let mut v164: bool;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v176: bool;
	let mut v166: R<2>;
	let mut v293: bool;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v295: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v220: R<2>;
	let mut v223: R<4>;
	let mut v228: R<4>;
	let mut v260: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v383: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v324: R<2>;
	let mut v331: R<2>;
	let mut v332: u32;
	let mut v333: R<2>;
	let mut v327: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v216: u32;
	let mut v334: bool;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v397: R<2>;
	let mut v401: R<2>;
	let mut v403: R<4>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v336: R<2>;
	let mut v374: R<2>;
	let mut v412: bool;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<4>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v426: R<2>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v430: R<4>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v455: R<2>;
	let mut v456: u32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v578: R<2>;
	let mut v579: u32;
	let mut v580: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v371: u32;
	let mut v460: bool;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v581: bool;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v564: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v567: R<4>;
	let mut v568: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v583: R<2>;
	let mut v1278: u32;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v603: u64;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v611: R<4>;
	let mut v615: R<4>;
	let mut v684: R<4>;
	let mut v685: R<4>;
	let mut v686: u64;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<4>;
	let mut v697: R<2>;
	let mut v489: bool;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v702: R<4>;
	let mut v706: R<4>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v491: R<2>;
	let mut v561: u32;
	let mut v624: bool;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<4>;
	let mut v1177: R<4>;
	let mut v1178: R<4>;
	let mut v1179: u64;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1183: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v636: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v626: R<2>;
	let mut v715: bool;
	let mut v1187: R<4>;
	let mut v1191: R<4>;
	let mut v507: R<2>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v532: R<2>;
	let mut v644: R<2>;
	let mut v645: R<4>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v717: R<4>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1198: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v652: R<2>;
	let mut v653: R<4>;
	let mut v655: R<2>;
	let mut v658: R<2>;
	let mut v681: u32;
	let mut v727: R<2>;
	let mut v728: R<4>;
	let mut v729: R<4>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v1200: R<2>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1232: R<2>;
	let mut v1203: R<2>;
	let mut v523: u32;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v746: R<2>;
	let mut v747: u32;
	let mut v748: R<4>;
	let mut v742: R<4>;
	let mut v794: R<2>;
	let mut v795: R<4>;
	let mut v796: R<4>;
	let mut v1233: bool;
	let mut v1226: R<4>;
	let mut v551: R<2>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v558: R<2>;
	let mut v663: R<2>;
	let mut v668: R<4>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v749: bool;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v797: bool;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1238: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v789: R<2>;
	let mut v800: R<4>;
	let mut v802: R<4>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v1241: R<2>;
	let mut v1242: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: R<2>;
	let mut v1246: bool;
	let mut v678: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<4>;
	let mut v814: R<4>;
	let mut v817: R<2>;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v823: R<4>;
	let mut v824: u64;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v1249: R<2>;
	let mut v1250: R<4>;
	let mut v1252: R<2>;
	let mut v1255: R<2>;
	let mut v765: R<2>;
	let mut v770: R<4>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v775: R<2>;
	let mut v832: R<4>;
	let mut v836: R<4>;
	let mut v990: R<2>;
	let mut v991: u32;
	let mut v992: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<4>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v840: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v993: bool;
	let mut v1260: R<2>;
	let mut v1261: R<4>;
	let mut v1262: R<2>;
	let mut v1264: R<2>;
	let mut v1267: R<2>;
	let mut v786: u32;
	let mut v845: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v995: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: bool;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v847: R<2>;
	let mut v1012: R<4>;
	let mut v1013: R<4>;
	let mut v1014: u64;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: bool;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1275: R<2>;
	let mut v864: R<2>;
	let mut v865: R<4>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v1022: R<4>;
	let mut v1026: R<4>;
	let mut v1098: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v873: R<2>;
	let mut v874: R<4>;
	let mut v877: R<2>;
	let mut v880: R<2>;
	let mut v890: R<4>;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v896: u32;
	let mut v897: R<4>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1105: R<4>;
	let mut v1106: R<4>;
	let mut v1107: u64;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: bool;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v898: bool;
	let mut v1035: bool;
	let mut v1115: R<4>;
	let mut v1119: R<4>;
	let mut v887: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v1046: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: bool;
	let mut v1037: R<2>;
	let mut v1123: R<2>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v906: R<4>;
	let mut v907: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v1054: R<2>;
	let mut v1055: R<4>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1128: bool;
	let mut v916: R<4>;
	let mut v917: R<4>;
	let mut v918: u64;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v925: R<4>;
	let mut v1062: R<4>;
	let mut v1063: R<2>;
	let mut v1064: R<4>;
	let mut v1069: R<2>;
	let mut v1072: R<2>;
	let mut v1095: u32;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v930: R<4>;
	let mut v934: R<4>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: bool;
	let mut v1136: R<2>;
	let mut v1137: R<4>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: bool;
	let mut v938: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<4>;
	let mut v985: u32;
	let mut v1077: R<2>;
	let mut v1082: R<4>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1087: R<2>;
	let mut v1144: R<4>;
	let mut v1145: R<2>;
	let mut v1146: R<4>;
	let mut v1151: R<2>;
	let mut v1154: R<2>;
	let mut v943: bool;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: bool;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: bool;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: bool;
	let mut v1092: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<4>;
	let mut v1161: R<2>;
	let mut v1163: R<2>;
	let mut v1166: R<2>;
	let mut v951: R<2>;
	let mut v952: R<4>;
	let mut v953: R<4>;
	let mut v956: R<2>;
	let mut v957: R<4>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: bool;
	let mut v967: R<4>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v1174: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v978: R<4>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v982: R<2>;
	'b5: {
		v5 = k;
		v38 = add64(a0, splat64(180u64 as u64));
		v39 = lda_u32(v38, v5);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v5, v41);
		v43 = bic_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			v47 = cgt_r(a3, splat(32u32 as u32));
			v48 = and_r(v43, v47);
			v49 = bsl_r(v48, splat(1u32 as u32), splat(0u32 as u32));
			v50 = orr_r(v42, v48);
			v51 = bic_r(v43, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = fla((fp as u64).wrapping_add(8960), 384);
					v58 = fla((fp as u64).wrapping_add(21248), 384);
					v59 = (l64(a0)[first(&v51) & 7] as u64);
					v61 = eq64(a0, splat64(v59 as u64));
					v62 = bic_r(v51, v61);
					v63 = any(&v62);
					if v63 {
						i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v51, a0, a4, a5);
						v67 = fla((fp as u64).wrapping_add(157184), 384);
						cpyb((fp as u64).wrapping_add(21248), (fp as u64).wrapping_add(157184), &v51, 384);
						break 'b8;
					} else {
						i7da126747d4a94be(cx, fp.wrapping_add(137216), v51, v59, a4, a5);
						v71 = fla((fp as u64).wrapping_add(157184), 384);
						cpyb((fp as u64).wrapping_add(21248), (fp as u64).wrapping_add(157184), &v51, 384);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(21248), &v51, 384);
				v75 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v51, v57);
				(v77, v78, v79) = (v51, v75, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v80 = any(&v77);
						if v80 {
							v92 = cne_r(v78, splat(4294967295u32 as u32));
							v93 = and_r(v77, v92);
							v94 = any(&v93);
							if v94 {
								v98 = bsl_r(v93, add_r(v79, splat(1u32 as u32)), v79);
								v99 = bic_r(v93, v50);
								v100 = any(&v99);
								if v100 {
									v103 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v99, v57);
									(v77, v78, v79) = (v99, v103, v98);
									continue 'l9;
								} else {
									v82 = v98;
									break 'b14;
								}
							} else {
								v82 = v79;
								break 'b14;
							}
						} else {
							v82 = v79;
							break 'b14;
						}
					}
					v84 = cgt_r(v82, splat(64u32 as u32));
					v85 = and_r(v51, v84);
					v86 = bsl_r(v85, splat(1u32 as u32), v49);
					v87 = orr_r(v50, v85);
					v88 = bic_r(v51, v87);
					v89 = any(&v88);
					if v89 {
						v106 = ib35624ddfa2c496c(cx, fp.wrapping_add(137216), v88, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v109, v110, v111, v112, v113) = (v88, v106, v86, v87, splat(0u32 as u32));
						'l19: loop {
							'b24: {
								v114 = any(&v109);
								if v114 {
									v122 = cne_r(v110, splat(4294967295u32 as u32));
									v123 = and_r(v109, v122);
									v124 = any(&v123);
									if v124 {
										'b31: {
											v127 = lda_u32(v38, v123);
											v128 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v123, a0, v127, v110, splat(2u32 as u32));
											v129 = lda_u32(v38, v123);
											v130 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v123, a0, v129, v110, splat(3u32 as u32));
											v131 = lt64s(v128, splat64((0i64 as i64) as u64));
											v133 = orr_r(v131, ge64s(v128, splat64((64i64 as i64) as u64)));
											v136 = orr_r(v133, ge64s(v130, splat64((64i64 as i64) as u64)));
											v137 = and_r(v123, v136);
											v138 = bsl_r(v137, splat(1u32 as u32), v111);
											v139 = orr_r(v112, v137);
											v140 = bic_r(v123, v139);
											v141 = any(&v140);
											if v141 {
												v144 = i31a9b16957005d28(cx, fp.wrapping_add(137216), v140, a0, a1, v110);
												v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
												v147 = and_r(v140, v146);
												v148 = bic_r(v140, v147);
												v149 = bic_r(v148, v139);
												v150 = any(&v149);
												if v150 {
													(v161, v162, v163) = (v149, 0u32, splat(4294967295u32 as u32));
													'l34: loop {
														'b43: {
															v164 = any(&v161);
															if v164 {
																'b46: {
																	v176 = (v162 < 4u32);
																	if v176 {
																		v180 = bsl_r(v161, ceq_r(v163, splat(4294967295u32 as u32)), splat(if v176 { u32::MAX } else { 0 }));
																		v183 = v180;
																		break 'b46;
																	} else {
																		v183 = splat(if v176 { u32::MAX } else { 0 });
																		break 'b46;
																	}
																}
																v184 = v183;
																v185 = and_r(v161, v184);
																v186 = any(&v185);
																if v186 {
																	'b62: {
																		v192 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(29u32.wrapping_add(v162))) as u64)) as u64));
																		v193 = lda_u32(v192, v185);
																		v195 = ne64(cat_w(v193, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																		v196 = v195;
																		v197 = and_r(v185, v196);
																		v198 = any(&v197);
																		if v198 {
																			v201 = lda_u32(v192, v197);
																			v202 = cat_w(v201, R([vdupq_n_u32(0); 2]));
																			v203 = lda_u32(v38, v197);
																			v204 = i799d2afe8bc60e80(cx, fp.wrapping_add(137216), v197, a0, v203, v110, splat(5u32 as u32));
																			v206 = bsl_r(v197, eq64(v202, v204), v195);
																			v209 = v206;
																			break 'b62;
																		} else {
																			v209 = v195;
																			break 'b62;
																		}
																	}
																	v210 = v209;
																	v211 = and_r(v185, v210);
																	v212 = bsl_r(v211, splat(v162 as u32), v163);
																	v213 = bic_r(v185, v139);
																	v214 = any(&v213);
																	if v214 {
																		v216 = v162.wrapping_add(1u32);
																		(v161, v162, v163) = (v213, v216, v212);
																		continue 'l34;
																	} else {
																		v166 = v212;
																		break 'b43;
																	}
																} else {
																	v166 = v163;
																	break 'b43;
																}
															} else {
																v166 = v163;
																break 'b43;
															}
														}
														v168 = ceq_r(v166, splat(4294967295u32 as u32));
														v169 = and_r(v149, v168);
														v170 = bsl_r(v169, splat(13u32 as u32), v138);
														v171 = orr_r(v139, v169);
														v172 = bic_r(v149, v147);
														v173 = bic_r(v172, v171);
														v174 = any(&v173);
														if v174 {
															v220 = add_r(a2, mul_r(splat(168u32 as u32), v113));
															v223 = add64(a1, cat_w(add_r(v220, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u32(v223, v173, (lo::<2, 4>(v128)));
															v228 = add64(a1, cat_w(add_r(v220, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u32(v228, v173, add_r(v166, splat(1u32 as u32)));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, v113);
															sta_u32(add64(a1, cat_w(add_r(v220, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u64(add64(a1, cat_w(add_r(v220, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat64(0u64 as u64));
															v260 = bsl_r(v173, add_r(v113, splat(1u32 as u32)), v113);
															(v153, v154, v155) = (v171, v170, v260);
															break 'b31;
														} else {
															(v153, v154, v155) = (v171, v170, v113);
															break 'b31;
														}
													}
												} else {
													(v153, v154, v155) = (v139, v138, v113);
													break 'b31;
												}
											} else {
												(v153, v154, v155) = (v139, v138, v113);
												break 'b31;
											}
										}
										v156 = bic_r(v123, v153);
										v157 = any(&v156);
										if v157 {
											v263 = lda_u32(v38, v156);
											v264 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v156, a0, v263, v110, splat(2u32 as u32));
											v265 = lda_u32(v38, v156);
											v266 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v156, a0, v265, v110, splat(3u32 as u32));
											v267 = ib35624ddfa2c496c(cx, fp.wrapping_add(137216), v156, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v264, v266);
											(v109, v110, v111, v112, v113) = (v156, v267, v154, v153, v155);
											continue 'l19;
										} else {
											(v116, v117) = (v153, v154);
											break 'b24;
										}
									} else {
										(v116, v117) = (v112, v111);
										break 'b24;
									}
								} else {
									(v116, v117) = (v112, v111);
									break 'b24;
								}
							}
							v118 = bic_r(v88, v116);
							v119 = any(&v118);
							if v119 {
								'b37: {
									v270 = fla((fp as u64).wrapping_add(33792), 384);
									v271 = fla((fp as u64).wrapping_add(46080), 384);
									v272 = (l64(a0)[first(&v118) & 7] as u64);
									v274 = eq64(a0, splat64(v272 as u64));
									v275 = bic_r(v118, v274);
									v276 = any(&v275);
									if v276 {
										i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v118, a0, a4, a5);
										v280 = fla((fp as u64).wrapping_add(157184), 384);
										cpyb((fp as u64).wrapping_add(46080), (fp as u64).wrapping_add(157184), &v118, 384);
										break 'b37;
									} else {
										i7da126747d4a94be(cx, fp.wrapping_add(137216), v118, v272, a4, a5);
										v284 = fla((fp as u64).wrapping_add(157184), 384);
										cpyb((fp as u64).wrapping_add(46080), (fp as u64).wrapping_add(157184), &v118, 384);
										break 'b37;
									}
								}
								cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(46080), &v118, 384);
								v288 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v118, v270);
								(v290, v291, v292) = (v118, v288, splat64(0u64 as u64));
								'l40: loop {
									'b51: {
										v293 = any(&v290);
										if v293 {
											v298 = cne_r(v291, splat(4294967295u32 as u32));
											v299 = and_r(v290, v298);
											v300 = any(&v299);
											if v300 {
												'b60: {
													v303 = lda_u32(v38, v299);
													v304 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v299, a0, v303, v291, splat(2u32 as u32));
													v305 = lda_u32(v38, v299);
													v306 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v299, a0, v305, v291, splat(3u32 as u32));
													v307 = ge64s(v306, splat64((0i64 as i64) as u64));
													v308 = v307;
													v309 = bic_r(v299, v308);
													v310 = any(&v309);
													if v310 {
														v313 = i31a9b16957005d28(cx, fp.wrapping_add(137216), v309, a0, a1, v291);
														v314 = bsl_r(v309, v313, v307);
														v317 = v314;
														break 'b60;
													} else {
														v317 = v307;
														break 'b60;
													}
												}
												'b70: {
													v318 = v317;
													v319 = and_r(v299, v318);
													v320 = bic_r(v299, v319);
													v321 = bic_r(v320, v116);
													v322 = any(&v321);
													if v322 {
														v324 = iec1f267e65bb0a1a(cx, fp.wrapping_add(137216), v321, a0, a4, a5, v304, v306);
														(v331, v332, v333) = (v321, 0u32, splat(if true { u32::MAX } else { 0 }));
														'l69: loop {
															'b81: {
																v334 = any(&v331);
																if v334 {
																	v346 = and_r(clt_r(splat(v332 as u32), v324), v333);
																	v347 = and_r(v331, v346);
																	v348 = any(&v347);
																	if v348 {
																		'b89: {
																			v351 = fla((fp as u64).wrapping_add(59904), 8);
																			v352 = id6ca30be2e1dff27(cx, fp.wrapping_add(137216), v347, a0, a1, a4, a5, v291, splat(v332 as u32), v351);
																			v353 = ceq_r(v352, splat(1u32 as u32));
																			v354 = v353;
																			v355 = and_r(v347, v354);
																			v356 = any(&v355);
																			if v356 {
																				v359 = ld64n((fp as u64).wrapping_add(59904) as u64);
																				v360 = i0e3e012f60dbf2c9(cx, fp.wrapping_add(137216), v355, a0, a1, a4, a5, v359);
																				v361 = bsl_r(v355, v360, v353);
																				v364 = v361;
																				break 'b89;
																			} else {
																				v364 = v353;
																				break 'b89;
																			}
																		}
																		v365 = v364;
																		v366 = and_r(v347, v365);
																		v367 = bsl_r(v366, splat(if false { u32::MAX } else { 0 }), v333);
																		v368 = bic_r(v347, v116);
																		v369 = any(&v368);
																		if v369 {
																			v371 = v332.wrapping_add(1u32);
																			(v331, v332, v333) = (v368, v371, v367);
																			continue 'l69;
																		} else {
																			v336 = v367;
																			break 'b81;
																		}
																	} else {
																		v336 = v333;
																		break 'b81;
																	}
																} else {
																	v336 = v333;
																	break 'b81;
																}
															}
															v337 = v336;
															v338 = and_r(v321, v337);
															v342 = bsl_w(v338, orr_r(v292, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v304), splat(63)))), v292);
															v327 = v342;
															break 'b70;
														}
													} else {
														v327 = v292;
														break 'b70;
													}
												}
												v328 = bic_r(v299, v116);
												v329 = any(&v328);
												if v329 {
													v374 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v328, v270);
													(v290, v291, v292) = (v328, v374, v327);
													continue 'l40;
												} else {
													v295 = v327;
													break 'b51;
												}
											} else {
												v295 = v292;
												break 'b51;
											}
										} else {
											v295 = v292;
											break 'b51;
										}
									}
									if v119 {
										(v379, v380, v381, v382) = (v118, 0u32, v116, v117);
										'l61: loop {
											'b73: {
												v383 = any(&v379);
												if v383 {
													v391 = clt_r(splat(v380 as u32), a3);
													v392 = and_r(v379, v391);
													v393 = any(&v392);
													if v393 {
														v397 = add_r(a2, splat(168u32.wrapping_mul(v380) as u32));
														v401 = lda_u32(add64(a1, cat_w(add_r(v397, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v392);
														v403 = sx64(v401);
														v404 = ib35624ddfa2c496c(cx, fp.wrapping_add(137216), v392, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
														(v407, v408, v409, v410, v411) = (v392, v404, v381, splat(0u32 as u32), v382);
														'l78: loop {
															'b88: {
																v412 = any(&v407);
																if v412 {
																	v421 = cne_r(v408, splat(4294967295u32 as u32));
																	v422 = and_r(v407, v421);
																	v423 = any(&v422);
																	if v423 {
																		'b97: {
																			v426 = lda_u32(v38, v422);
																			v427 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v422, a0, v426, v408, splat(2u32 as u32));
																			v428 = fla((fp as u64).wrapping_add(59904), 8);
																			v429 = lda_u32(v38, v422);
																			v430 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v422, a0, v429, v408, splat(3u32 as u32));
																			{ let o = ld64n((fp as u64).wrapping_add(59904) as u64); st64n((fp as u64).wrapping_add(59904) as u64, bsl_w(v422, v430, o)); }
																			v432 = ne64(v427, v403);
																			v433 = v432;
																			v434 = bic_r(v422, v433);
																			v435 = ld64n((fp as u64).wrapping_add(59904) as u64);
																			v438 = orr_r(v432, lt64s(v435, splat64((0i64 as i64) as u64)));
																			v439 = and_r(v422, v438);
																			v440 = bic_r(v422, v439);
																			v441 = bic_r(v440, v409);
																			v442 = any(&v441);
																			if v442 {
																				v445 = ld64n((fp as u64).wrapping_add(59904) as u64);
																				v446 = iec1f267e65bb0a1a(cx, fp.wrapping_add(137216), v441, a0, a4, a5, v427, v445);
																				(v455, v456, v457, v458, v459) = (v441, 0u32, v409, v410, v411);
																				'l96: loop {
																					v460 = any(&v455);
																					if v460 {
																						v463 = clt_r(splat(v456 as u32), v446);
																						v464 = and_r(v455, v463);
																						v465 = any(&v464);
																						if v465 {
																							'b120: {
																								v468 = fla((fp as u64).wrapping_add(60672), 8);
																								v469 = id6ca30be2e1dff27(cx, fp.wrapping_add(137216), v464, a0, a1, a4, a5, v408, splat(v456 as u32), v468);
																								v471 = cne_r(v469, splat(1u32 as u32));
																								v472 = and_r(v464, v471);
																								v473 = bic_r(v464, v472);
																								v474 = bic_r(v473, v457);
																								v475 = any(&v474);
																								if v475 {
																									(v486, v487, v488) = (v474, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l119: loop {
																										'b135: {
																											v489 = any(&v486);
																											if v489 {
																												v497 = clt_r(splat(v487 as u32), v458);
																												v498 = and_r(v486, v497);
																												v499 = any(&v498);
																												if v499 {
																													'b151: {
																														v502 = v488;
																														v503 = bic_r(v498, v502);
																														v504 = any(&v503);
																														if v504 {
																															v507 = add_r(v397, splat(40u32 as u32));
																															v512 = lda_u64(add64(a1, cat_w(add_r(v507, splat(8u32.wrapping_mul(v487) as u32)), R([vdupq_n_u32(0); 2]))), v503);
																															v513 = ld64n((fp as u64).wrapping_add(60672) as u64);
																															v515 = bsl_r(v503, eq64(v512, v513), v488);
																															v518 = v515;
																															break 'b151;
																														} else {
																															v518 = v488;
																															break 'b151;
																														}
																													}
																													v519 = bsl_r(v498, v518, v488);
																													v520 = bic_r(v498, v457);
																													v521 = any(&v520);
																													if v521 {
																														v523 = v487.wrapping_add(1u32);
																														(v486, v487, v488) = (v520, v523, v519);
																														continue 'l119;
																													} else {
																														v491 = v519;
																														break 'b135;
																													}
																												} else {
																													v491 = v488;
																													break 'b135;
																												}
																											} else {
																												v491 = v488;
																												break 'b135;
																											}
																										}
																										'b152: {
																											v492 = v491;
																											v493 = bic_r(v474, v492);
																											v494 = any(&v493);
																											if v494 {
																												v526 = ld64n((fp as u64).wrapping_add(60672) as u64);
																												v527 = i8c08a04316e1560b(cx, fp.wrapping_add(137216), v493, a0, a4, a5, v403, v526);
																												v529 = bsl_r(v493, ceq_r(v527, R([vdupq_n_u32(0); 2])), v491);
																												v532 = v529;
																												break 'b152;
																											} else {
																												v532 = v491;
																												break 'b152;
																											}
																										}
																										v533 = v532;
																										v534 = and_r(v474, v533);
																										v535 = orr_r(v472, v534);
																										v536 = bic_r(v474, v535);
																										v537 = bic_r(v536, v457);
																										v538 = any(&v537);
																										if v538 {
																											v540 = add_r(v458, splat(1u32 as u32));
																											v542 = cge_r(v540, splat(16u32 as u32));
																											v543 = and_r(v537, v542);
																											v544 = bsl_r(v543, splat(2u32 as u32), v459);
																											v545 = orr_r(v457, v543);
																											v546 = bic_r(v537, v535);
																											v547 = bic_r(v546, v545);
																											v548 = any(&v547);
																											if v548 {
																												v551 = add_r(v397, splat(40u32 as u32));
																												v555 = add64(a1, cat_w(add_r(v551, mul_r(splat(8u32 as u32), v458)), R([vdupq_n_u32(0); 2])));
																												v556 = ld64n((fp as u64).wrapping_add(60672) as u64);
																												sta_u64(v555, v547, v556);
																												v558 = bsl_r(v547, v540, v458);
																												(v480, v481, v482) = (v545, v558, v544);
																												break 'b120;
																											} else {
																												(v480, v481, v482) = (v545, v458, v544);
																												break 'b120;
																											}
																										} else {
																											(v480, v481, v482) = (v457, v458, v459);
																											break 'b120;
																										}
																									}
																								} else {
																									(v480, v481, v482) = (v457, v458, v459);
																									break 'b120;
																								}
																							}
																							v483 = bic_r(v464, v480);
																							v484 = any(&v483);
																							if v484 {
																								v561 = v456.wrapping_add(1u32);
																								(v455, v456, v457, v458, v459) = (v483, v561, v480, v481, v482);
																								continue 'l96;
																							} else {
																								(v449, v450, v451) = (v480, v481, v482);
																								break 'b97;
																							}
																						} else {
																							(v449, v450, v451) = (v457, v458, v459);
																							break 'b97;
																						}
																					} else {
																						(v449, v450, v451) = (v457, v458, v459);
																						break 'b97;
																					}
																				}
																			} else {
																				(v449, v450, v451) = (v409, v410, v411);
																				break 'b97;
																			}
																		}
																		v452 = bic_r(v422, v449);
																		v453 = any(&v452);
																		if v453 {
																			v564 = lda_u32(v38, v452);
																			v565 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v452, a0, v564, v408, splat(2u32 as u32));
																			v566 = lda_u32(v38, v452);
																			v567 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v452, a0, v566, v408, splat(3u32 as u32));
																			v568 = ib35624ddfa2c496c(cx, fp.wrapping_add(137216), v452, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v565, v567);
																			(v407, v408, v409, v410, v411) = (v452, v568, v449, v450, v451);
																			continue 'l78;
																		} else {
																			(v414, v415, v416) = (v449, v450, v451);
																			break 'b88;
																		}
																	} else {
																		(v414, v415, v416) = (v409, v410, v411);
																		break 'b88;
																	}
																} else {
																	(v414, v415, v416) = (v409, v410, v411);
																	break 'b88;
																}
															}
															'b99: {
																v417 = bic_r(v392, v414);
																v418 = any(&v417);
																if v418 {
																	(v578, v579, v580) = (v417, 0u32, splat(0u32 as u32));
																	'l98: loop {
																		'b112: {
																			v581 = any(&v578);
																			if v581 {
																				v596 = clt_r(splat(v579 as u32), v415);
																				v597 = and_r(v578, v596);
																				v598 = any(&v597);
																				if v598 {
																					'b121: {
																						v601 = fla((fp as u64).wrapping_add(60160), 384);
																						v602 = fla((fp as u64).wrapping_add(72448), 384);
																						v603 = (l64(a0)[first(&v597) & 7] as u64);
																						v605 = eq64(a0, splat64(v603 as u64));
																						v606 = bic_r(v597, v605);
																						v607 = any(&v606);
																						if v607 {
																							i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v597, a0, a4, a5);
																							v611 = fla((fp as u64).wrapping_add(157184), 384);
																							cpyb((fp as u64).wrapping_add(72448), (fp as u64).wrapping_add(157184), &v597, 384);
																							break 'b121;
																						} else {
																							i7da126747d4a94be(cx, fp.wrapping_add(137216), v597, v603, a4, a5);
																							v615 = fla((fp as u64).wrapping_add(157184), 384);
																							cpyb((fp as u64).wrapping_add(72448), (fp as u64).wrapping_add(157184), &v597, 384);
																							break 'b121;
																						}
																					}
																					cpyb((fp as u64).wrapping_add(60160), (fp as u64).wrapping_add(72448), &v597, 384);
																					v619 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v597, v601);
																					(v621, v622, v623) = (v597, v619, splat(if false { u32::MAX } else { 0 }));
																					'l129: loop {
																						'b147: {
																							v624 = any(&v621);
																							if v624 {
																								v636 = cne_r(v622, splat(4294967295u32 as u32));
																								v639 = and_r(v636, ceq_r(v623, R([vdupq_n_u32(0); 2])));
																								v640 = and_r(v621, v639);
																								v641 = any(&v640);
																								if v641 {
																									'b166: {
																										v644 = lda_u32(v38, v640);
																										v645 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v640, a0, v644, v622, splat(2u32 as u32));
																										v646 = eq64(v645, v403);
																										v647 = v646;
																										v648 = and_r(v640, v647);
																										v649 = any(&v648);
																										if v649 {
																											v652 = lda_u32(v38, v648);
																											v653 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v648, a0, v652, v622, splat(3u32 as u32));
																											v655 = bsl_r(v648, ge64s(v653, splat64((0i64 as i64) as u64)), v646);
																											v658 = v655;
																											break 'b166;
																										} else {
																											v658 = v646;
																											break 'b166;
																										}
																									}
																									'b182: {
																										v659 = v658;
																										v660 = and_r(v640, v659);
																										v661 = any(&v660);
																										if v661 {
																											v663 = add_r(v397, splat(40u32 as u32));
																											v668 = lda_u64(add64(a1, cat_w(add_r(v663, splat(8u32.wrapping_mul(v579) as u32)), R([vdupq_n_u32(0); 2]))), v660);
																											v669 = i9c9d0b47f7e62ca0(cx, fp.wrapping_add(137216), v660, a0, a1, a4, a5, v622, v668);
																											v670 = bsl_r(v660, v669, v658);
																											v673 = v670;
																											break 'b182;
																										} else {
																											v673 = v658;
																											break 'b182;
																										}
																									}
																									v674 = bsl_r(v640, v673, v623);
																									v675 = bic_r(v640, v414);
																									v676 = any(&v675);
																									if v676 {
																										v678 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v675, v601);
																										(v621, v622, v623) = (v675, v678, v674);
																										continue 'l129;
																									} else {
																										v626 = v674;
																										break 'b147;
																									}
																								} else {
																									v626 = v623;
																									break 'b147;
																								}
																							} else {
																								v626 = v623;
																								break 'b147;
																							}
																						}
																						v627 = bic_r(v597, v414);
																						v629 = ceq_r(v626, R([vdupq_n_u32(0); 2]));
																						v630 = and_r(v627, v629);
																						v633 = bsl_r(v630, orr_r(v580, splat(1u32.wrapping_shl(v579 as u32) as u32)), v580);
																						v634 = any(&v627);
																						if v634 {
																							v681 = v579.wrapping_add(1u32);
																							(v578, v579, v580) = (v627, v681, v633);
																							continue 'l98;
																						} else {
																							v583 = v633;
																							break 'b112;
																						}
																					}
																				} else {
																					v583 = v580;
																					break 'b112;
																				}
																			} else {
																				v583 = v580;
																				break 'b112;
																			}
																		}
																		'b124: {
																			v584 = a6;
																			v585 = bic_r(v417, v584);
																			v587 = cne_r(v583, splat(0u32 as u32));
																			v588 = bic_r(v585, v587);
																			v591 = bsl_r(v585, add_r(splat(1u32 as u32), bsl_r(v588, splat(0u32 as u32), splat(1u32 as u32))), splat(1u32 as u32));
																			v592 = and_r(v417, v587);
																			v593 = any(&v592);
																			if v593 {
																				'b130: {
																					v684 = fla((fp as u64).wrapping_add(60672), 384);
																					v685 = fla((fp as u64).wrapping_add(72960), 384);
																					v686 = (l64(a0)[first(&v592) & 7] as u64);
																					v688 = eq64(a0, splat64(v686 as u64));
																					v689 = bic_r(v592, v688);
																					v690 = any(&v689);
																					if v690 {
																						i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v592, a0, a4, a5);
																						v702 = fla((fp as u64).wrapping_add(157184), 384);
																						cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v592, 384);
																						break 'b130;
																					} else {
																						i7da126747d4a94be(cx, fp.wrapping_add(137216), v592, v686, a4, a5);
																						v706 = fla((fp as u64).wrapping_add(157184), 384);
																						cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v592, 384);
																						break 'b130;
																					}
																				}
																				cpyb((fp as u64).wrapping_add(60672), (fp as u64).wrapping_add(72960), &v592, 384);
																				v710 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v592, v684);
																				(v712, v713, v714) = (v592, v710, splat64((0i64 as i64) as u64));
																				'l138: loop {
																					'b159: {
																						v715 = any(&v712);
																						if v715 {
																							v722 = cne_r(v713, splat(4294967295u32 as u32));
																							v723 = and_r(v712, v722);
																							v724 = any(&v723);
																							if v724 {
																								'b178: {
																									v727 = lda_u32(v38, v723);
																									v728 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v723, a0, v727, v713, splat(2u32 as u32));
																									v729 = v728;
																									v733 = eq64(and_r(shrv64(v295, and_r(lo::<2, 4>(v729), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																									v734 = and_r(v723, v733);
																									v735 = bic_r(v723, v734);
																									v736 = bic_r(v735, v414);
																									v737 = any(&v736);
																									if v737 {
																										(v746, v747, v748) = (v736, 0u32, v714);
																										'l177: loop {
																											v749 = any(&v746);
																											if v749 {
																												v752 = clt_r(splat(v747 as u32), v415);
																												v753 = and_r(v746, v752);
																												v754 = any(&v753);
																												if v754 {
																													'b207: {
																														v759 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v583.0[r], vdupq_n_s32(-(((v747 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																														v760 = v759;
																														v761 = and_r(v753, v760);
																														v762 = any(&v761);
																														if v762 {
																															v765 = add_r(v397, splat(40u32 as u32));
																															v770 = lda_u64(add64(a1, cat_w(add_r(v765, splat(8u32.wrapping_mul(v747) as u32)), R([vdupq_n_u32(0); 2]))), v761);
																															v771 = iea1b694f04002178(cx, fp.wrapping_add(137216), v761, a0, a1, a4, a5, v713, v770);
																															v772 = bsl_r(v761, v771, v759);
																															v775 = v772;
																															break 'b207;
																														} else {
																															v775 = v759;
																															break 'b207;
																														}
																													}
																													v776 = v775;
																													v777 = and_r(v753, v776);
																													v778 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v729), splat(63)));
																													v782 = bsl_w(v777, orr_r(v748, v778), v748);
																													v783 = bic_r(v753, v414);
																													v784 = any(&v783);
																													if v784 {
																														v786 = v747.wrapping_add(1u32);
																														(v746, v747, v748) = (v783, v786, v782);
																														continue 'l177;
																													} else {
																														v742 = v782;
																														break 'b178;
																													}
																												} else {
																													v742 = v748;
																													break 'b178;
																												}
																											} else {
																												v742 = v748;
																												break 'b178;
																											}
																										}
																									} else {
																										v742 = v714;
																										break 'b178;
																									}
																								}
																								v743 = bic_r(v723, v414);
																								v744 = any(&v743);
																								if v744 {
																									v789 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v743, v684);
																									(v712, v713, v714) = (v743, v789, v742);
																									continue 'l138;
																								} else {
																									v717 = v742;
																									break 'b159;
																								}
																							} else {
																								v717 = v714;
																								break 'b159;
																							}
																						} else {
																							v717 = v714;
																							break 'b159;
																						}
																					}
																					v718 = bic_r(v592, v414);
																					v719 = any(&v718);
																					if v719 {
																						(v794, v795, v796) = (v718, v717, splat64(0u64 as u64));
																						'l179: loop {
																							'b197: {
																								v797 = any(&v794);
																								if v797 {
																									v800 = v795;
																									v802 = and_r(v800, mvn_r(v796));
																									v804 = ne64(v802, splat64(0u64 as u64));
																									v805 = and_r(v794, v804);
																									v806 = any(&v805);
																									if v806 {
																										'b208: {
																											v810 = eq64(v802, splat64(0u64 as u64));
																											v811 = bic_r(v805, v810);
																											v813 = and_r(v802, sub64(splat64(0u64 as u64), v802));
																											v814 = { let w0 = l64(v813); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
																											v817 = bsl_r(v811, sub_r(splat(63u32 as u32), (lo::<2, 4>(v814))), splat(64u32 as u32));
																											v821 = bsl_w(v805, orr_r(v796, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v817, R([vdupq_n_u32(0); 2]))), splat(63)))), v796);
																											v822 = fla((fp as u64).wrapping_add(86016), 384);
																											v823 = fla((fp as u64).wrapping_add(98304), 384);
																											v824 = (l64(a0)[first(&v805) & 7] as u64);
																											v826 = eq64(a0, splat64(v824 as u64));
																											v827 = bic_r(v805, v826);
																											v828 = any(&v827);
																											if v828 {
																												i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v805, a0, a4, a5);
																												v832 = fla((fp as u64).wrapping_add(157184), 384);
																												cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v805, 384);
																												break 'b208;
																											} else {
																												i7da126747d4a94be(cx, fp.wrapping_add(137216), v805, v824, a4, a5);
																												v836 = fla((fp as u64).wrapping_add(157184), 384);
																												cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v805, 384);
																												break 'b208;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(86016), (fp as u64).wrapping_add(98304), &v805, 384);
																										v840 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v805, v822);
																										(v842, v843, v844) = (v805, v840, splat(4294967295u32 as u32));
																										'l214: loop {
																											'b227: {
																												v845 = any(&v842);
																												if v845 {
																													v856 = cne_r(v843, splat(4294967295u32 as u32));
																													v859 = and_r(v856, ceq_r(v844, splat(4294967295u32 as u32)));
																													v860 = and_r(v842, v859);
																													v861 = any(&v860);
																													if v861 {
																														'b239: {
																															v864 = lda_u32(v38, v860);
																															v865 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v860, a0, v864, v843, splat(2u32 as u32));
																															v867 = eq64(v865, cat_w(v817, R([vdupq_n_u32(0); 2])));
																															v868 = v867;
																															v869 = and_r(v860, v868);
																															v870 = any(&v869);
																															if v870 {
																																v873 = lda_u32(v38, v869);
																																v874 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v869, a0, v873, v843, splat(3u32 as u32));
																																v877 = bsl_r(v869, eq64(v874, splat64((((-1i64 as i32) as i64)) as u64)), v867);
																																v880 = v877;
																																break 'b239;
																															} else {
																																v880 = v867;
																																break 'b239;
																															}
																														}
																														v881 = v880;
																														v882 = and_r(v860, v881);
																														v883 = bsl_r(v882, v843, v844);
																														v884 = bic_r(v860, v414);
																														v885 = any(&v884);
																														if v885 {
																															v887 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v884, v822);
																															(v842, v843, v844) = (v884, v887, v883);
																															continue 'l214;
																														} else {
																															v847 = v883;
																															break 'b227;
																														}
																													} else {
																														v847 = v844;
																														break 'b227;
																													}
																												} else {
																													v847 = v844;
																													break 'b227;
																												}
																											}
																											v848 = bic_r(v805, v414);
																											v850 = ceq_r(v847, splat(4294967295u32 as u32));
																											v851 = and_r(v848, v850);
																											v852 = bic_r(v848, v851);
																											v853 = bic_r(v852, v414);
																											v854 = any(&v853);
																											if v854 {
																												v890 = cat_w(v817, R([vdupq_n_u32(0); 2]));
																												v892 = iec1f267e65bb0a1a(cx, fp.wrapping_add(137216), v853, a0, a4, a5, v890, splat64((((-1i64 as i32) as i64)) as u64));
																												(v895, v896, v897) = (v853, 0u32, v795);
																												'l240: loop {
																													v898 = any(&v895);
																													if v898 {
																														v901 = clt_r(splat(v896 as u32), v892);
																														v902 = and_r(v895, v901);
																														v903 = any(&v902);
																														if v903 {
																															'b267: {
																																v906 = fla((fp as u64).wrapping_add(111104), 8);
																																v907 = id6ca30be2e1dff27(cx, fp.wrapping_add(137216), v902, a0, a1, a4, a5, v847, splat(v896 as u32), v906);
																																v909 = cne_r(v907, splat(1u32 as u32));
																																v910 = and_r(v902, v909);
																																v911 = bic_r(v902, v910);
																																v912 = bic_r(v911, v414);
																																v913 = any(&v912);
																																if v913 {
																																	'b271: {
																																		v916 = fla((fp as u64).wrapping_add(111360), 384);
																																		v917 = fla((fp as u64).wrapping_add(123648), 384);
																																		v918 = (l64(a0)[first(&v912) & 7] as u64);
																																		v920 = eq64(a0, splat64(v918 as u64));
																																		v921 = bic_r(v912, v920);
																																		v922 = any(&v921);
																																		if v922 {
																																			i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v912, a0, a4, a5);
																																			v930 = fla((fp as u64).wrapping_add(157184), 384);
																																			cpyb((fp as u64).wrapping_add(123648), (fp as u64).wrapping_add(157184), &v912, 384);
																																			break 'b271;
																																		} else {
																																			i7da126747d4a94be(cx, fp.wrapping_add(137216), v912, v918, a4, a5);
																																			v934 = fla((fp as u64).wrapping_add(157184), 384);
																																			cpyb((fp as u64).wrapping_add(123648), (fp as u64).wrapping_add(157184), &v912, 384);
																																			break 'b271;
																																		}
																																	}
																																	cpyb((fp as u64).wrapping_add(111360), (fp as u64).wrapping_add(123648), &v912, 384);
																																	v938 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v912, v916);
																																	(v940, v941, v942) = (v912, v938, v897);
																																	'l278: loop {
																																		v943 = any(&v940);
																																		if v943 {
																																			v946 = cne_r(v941, splat(4294967295u32 as u32));
																																			v947 = and_r(v940, v946);
																																			v948 = any(&v947);
																																			if v948 {
																																				'b294: {
																																					v951 = lda_u32(v38, v947);
																																					v952 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v947, a0, v951, v941, splat(2u32 as u32));
																																					v953 = v952;
																																					v956 = ne64(and_r(shrv64(v295, and_r(lo::<2, 4>(v953), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v957 = v942;
																																					v961 = and_r(v956, eq64(and_r(shrv64(v957, and_r(lo::<2, 4>(v953), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v962 = v961;
																																					v963 = and_r(v947, v962);
																																					v964 = any(&v963);
																																					if v964 {
																																						v967 = ld64n((fp as u64).wrapping_add(111104) as u64);
																																						v968 = iea1b694f04002178(cx, fp.wrapping_add(137216), v963, a0, a1, a4, a5, v941, v967);
																																						v969 = bsl_r(v963, v968, v961);
																																						v972 = v969;
																																						break 'b294;
																																					} else {
																																						v972 = v961;
																																						break 'b294;
																																					}
																																				}
																																				v973 = v972;
																																				v974 = and_r(v947, v973);
																																				v978 = bsl_w(v974, orr_r(v957, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v953), splat(63)))), v942);
																																				v979 = bic_r(v947, v414);
																																				v980 = any(&v979);
																																				if v980 {
																																					v982 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v979, v916);
																																					(v940, v941, v942) = (v979, v982, v978);
																																					continue 'l278;
																																				} else {
																																					v925 = v978;
																																					break 'b267;
																																				}
																																			} else {
																																				v925 = v942;
																																				break 'b267;
																																			}
																																		} else {
																																			v925 = v942;
																																			break 'b267;
																																		}
																																	}
																																} else {
																																	v925 = v897;
																																	break 'b267;
																																}
																															}
																															v926 = bic_r(v902, v414);
																															v927 = any(&v926);
																															if v927 {
																																v985 = v896.wrapping_add(1u32);
																																(v895, v896, v897) = (v926, v985, v925);
																																continue 'l240;
																															} else {
																																(v794, v795, v796) = (v848, v925, v821);
																																continue 'l179;
																															}
																														} else {
																															(v794, v795, v796) = (v848, v897, v821);
																															continue 'l179;
																														}
																													} else {
																														(v794, v795, v796) = (v848, v897, v821);
																														continue 'l179;
																													}
																												}
																											} else {
																												(v794, v795, v796) = (v848, v795, v821);
																												continue 'l179;
																											}
																										}
																									} else {
																										break 'b197;
																									}
																								} else {
																									break 'b197;
																								}
																							}
																							if v719 {
																								(v990, v991, v992) = (v718, 0u32, splat(0u32 as u32));
																								'l209: loop {
																									'b222: {
																										v993 = any(&v990);
																										if v993 {
																											v1007 = clt_r(splat(v991 as u32), v415);
																											v1008 = and_r(v990, v1007);
																											v1009 = any(&v1008);
																											if v1009 {
																												'b236: {
																													v1012 = fla((fp as u64).wrapping_add(86016), 384);
																													v1013 = fla((fp as u64).wrapping_add(98304), 384);
																													v1014 = (l64(a0)[first(&v1008) & 7] as u64);
																													v1016 = eq64(a0, splat64(v1014 as u64));
																													v1017 = bic_r(v1008, v1016);
																													v1018 = any(&v1017);
																													if v1018 {
																														i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v1008, a0, a4, a5);
																														v1022 = fla((fp as u64).wrapping_add(157184), 384);
																														cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v1008, 384);
																														break 'b236;
																													} else {
																														i7da126747d4a94be(cx, fp.wrapping_add(137216), v1008, v1014, a4, a5);
																														v1026 = fla((fp as u64).wrapping_add(157184), 384);
																														cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v1008, 384);
																														break 'b236;
																													}
																												}
																												cpyb((fp as u64).wrapping_add(86016), (fp as u64).wrapping_add(98304), &v1008, 384);
																												v1030 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v1008, v1012);
																												(v1032, v1033, v1034) = (v1008, v1030, splat(if false { u32::MAX } else { 0 }));
																												'l241: loop {
																													'b255: {
																														v1035 = any(&v1032);
																														if v1035 {
																															v1046 = cne_r(v1033, splat(4294967295u32 as u32));
																															v1049 = and_r(v1046, ceq_r(v1034, R([vdupq_n_u32(0); 2])));
																															v1050 = and_r(v1032, v1049);
																															v1051 = any(&v1050);
																															if v1051 {
																																'b268: {
																																	v1054 = lda_u32(v38, v1050);
																																	v1055 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v1050, a0, v1054, v1033, splat(3u32 as u32));
																																	v1056 = lt64s(v1055, splat64((0i64 as i64) as u64));
																																	v1057 = v1056;
																																	v1058 = and_r(v1050, v1057);
																																	v1059 = any(&v1058);
																																	if v1059 {
																																		v1062 = v795;
																																		v1063 = lda_u32(v38, v1058);
																																		v1064 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v1058, a0, v1063, v1033, splat(2u32 as u32));
																																		v1069 = bsl_r(v1058, ne64(and_r(shrv64(v1062, and_r(lo::<2, 4>(v1064), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1056);
																																		v1072 = v1069;
																																		break 'b268;
																																	} else {
																																		v1072 = v1056;
																																		break 'b268;
																																	}
																																}
																																'b279: {
																																	v1073 = v1072;
																																	v1074 = and_r(v1050, v1073);
																																	v1075 = any(&v1074);
																																	if v1075 {
																																		v1077 = add_r(v397, splat(40u32 as u32));
																																		v1082 = lda_u64(add64(a1, cat_w(add_r(v1077, splat(8u32.wrapping_mul(v991) as u32)), R([vdupq_n_u32(0); 2]))), v1074);
																																		v1083 = i9c9d0b47f7e62ca0(cx, fp.wrapping_add(137216), v1074, a0, a1, a4, a5, v1033, v1082);
																																		v1084 = bsl_r(v1074, v1083, v1072);
																																		v1087 = v1084;
																																		break 'b279;
																																	} else {
																																		v1087 = v1072;
																																		break 'b279;
																																	}
																																}
																																v1088 = bsl_r(v1050, v1087, v1034);
																																v1089 = bic_r(v1050, v414);
																																v1090 = any(&v1089);
																																if v1090 {
																																	v1092 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v1089, v1012);
																																	(v1032, v1033, v1034) = (v1089, v1092, v1088);
																																	continue 'l241;
																																} else {
																																	v1037 = v1088;
																																	break 'b255;
																																}
																															} else {
																																v1037 = v1034;
																																break 'b255;
																															}
																														} else {
																															v1037 = v1034;
																															break 'b255;
																														}
																													}
																													v1038 = bic_r(v1008, v414);
																													v1039 = v1037;
																													v1040 = and_r(v1038, v1039);
																													v1043 = bsl_r(v1040, orr_r(v992, splat(1u32.wrapping_shl(v991 as u32) as u32)), v992);
																													v1044 = any(&v1038);
																													if v1044 {
																														v1095 = v991.wrapping_add(1u32);
																														(v990, v991, v992) = (v1038, v1095, v1043);
																														continue 'l209;
																													} else {
																														v995 = v1043;
																														break 'b222;
																													}
																												}
																											} else {
																												v995 = v992;
																												break 'b222;
																											}
																										} else {
																											v995 = v992;
																											break 'b222;
																										}
																									}
																									v999 = cne_r(and_r(v583, mvn_r(v995)), splat(0u32 as u32));
																									v1000 = and_r(v718, v999);
																									v1001 = bsl_r(v1000, splat(14u32 as u32), v416);
																									v1002 = orr_r(v414, v1000);
																									v1003 = bic_r(v718, v1002);
																									v1004 = any(&v1003);
																									if v1004 {
																										v1098 = bsl_r(v1003, splat(1u32 as u32), splat(0u32 as u32));
																										v1100 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																										v1101 = and_r(v1003, v1100);
																										v1102 = any(&v1101);
																										if v1102 {
																											'b250: {
																												v1105 = fla((fp as u64).wrapping_add(85504), 384);
																												v1106 = fla((fp as u64).wrapping_add(97792), 384);
																												v1107 = (l64(a0)[first(&v1101) & 7] as u64);
																												v1109 = eq64(a0, splat64(v1107 as u64));
																												v1110 = bic_r(v1101, v1109);
																												v1111 = any(&v1110);
																												if v1111 {
																													i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v1101, a0, a4, a5);
																													v1115 = fla((fp as u64).wrapping_add(157184), 384);
																													cpyb((fp as u64).wrapping_add(97792), (fp as u64).wrapping_add(157184), &v1101, 384);
																													break 'b250;
																												} else {
																													i7da126747d4a94be(cx, fp.wrapping_add(137216), v1101, v1107, a4, a5);
																													v1119 = fla((fp as u64).wrapping_add(157184), 384);
																													cpyb((fp as u64).wrapping_add(97792), (fp as u64).wrapping_add(157184), &v1101, 384);
																													break 'b250;
																												}
																											}
																											cpyb((fp as u64).wrapping_add(85504), (fp as u64).wrapping_add(97792), &v1101, 384);
																											v1123 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v1101, v1105);
																											(v1125, v1126, v1127) = (v1101, v1123, v1098);
																											'l256: loop {
																												v1128 = any(&v1125);
																												if v1128 {
																													v1131 = cne_r(v1126, splat(4294967295u32 as u32));
																													v1132 = and_r(v1125, v1131);
																													v1133 = any(&v1132);
																													if v1133 {
																														'b280: {
																															v1136 = lda_u32(v38, v1132);
																															v1137 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v1132, a0, v1136, v1126, splat(3u32 as u32));
																															v1138 = lt64s(v1137, splat64((0i64 as i64) as u64));
																															v1139 = v1138;
																															v1140 = and_r(v1132, v1139);
																															v1141 = any(&v1140);
																															if v1141 {
																																v1144 = v795;
																																v1145 = lda_u32(v38, v1140);
																																v1146 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v1140, a0, v1145, v1126, splat(2u32 as u32));
																																v1151 = bsl_r(v1140, ne64(and_r(shrv64(v1144, and_r(lo::<2, 4>(v1146), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1138);
																																v1154 = v1151;
																																break 'b280;
																															} else {
																																v1154 = v1138;
																																break 'b280;
																															}
																														}
																														'b289: {
																															v1155 = v1154;
																															v1156 = and_r(v1132, v1155);
																															v1157 = any(&v1156);
																															if v1157 {
																																v1159 = lda_u32(v38, v1156);
																																v1160 = i799d2afe8bc60e80(cx, fp.wrapping_add(137216), v1156, a0, v1159, v1126, splat(4u32 as u32));
																																v1161 = i2aec31032e4a43b1(cx, fp.wrapping_add(137216), v1156, a1, v1160);
																																v1163 = bsl_r(v1156, ceq_r(v1161, R([vdupq_n_u32(0); 2])), v1154);
																																v1166 = v1163;
																																break 'b289;
																															} else {
																																v1166 = v1154;
																																break 'b289;
																															}
																														}
																														v1167 = v1166;
																														v1168 = and_r(v1132, v1167);
																														v1170 = bsl_r(v1168, add_r(v1127, splat(1u32 as u32)), v1127);
																														v1171 = bic_r(v1132, v1002);
																														v1172 = any(&v1171);
																														if v1172 {
																															v1174 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v1171, v1105);
																															(v1125, v1126, v1127) = (v1171, v1174, v1170);
																															continue 'l256;
																														} else {
																															(v693, v694, v695, v696, v697) = (v1002, v995, v1170, v795, v1001);
																															break 'b124;
																														}
																													} else {
																														(v693, v694, v695, v696, v697) = (v1002, v995, v1127, v795, v1001);
																														break 'b124;
																													}
																												} else {
																													(v693, v694, v695, v696, v697) = (v1002, v995, v1127, v795, v1001);
																													break 'b124;
																												}
																											}
																										} else {
																											(v693, v694, v695, v696, v697) = (v1002, v995, v1098, v795, v1001);
																											break 'b124;
																										}
																									} else {
																										(v693, v694, v695, v696, v697) = (v1002, v995, splat(0u32 as u32), v795, v1001);
																										break 'b124;
																									}
																								}
																							} else {
																								(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v795, v416);
																								break 'b124;
																							}
																						}
																					} else {
																						(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v717, v416);
																						break 'b124;
																					}
																				}
																			} else {
																				(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), v416);
																				break 'b124;
																			}
																		}
																		v698 = bic_r(v417, v693);
																		v699 = any(&v698);
																		if v699 {
																			'b150: {
																				v1177 = fla((fp as u64).wrapping_add(60672), 384);
																				v1178 = fla((fp as u64).wrapping_add(72960), 384);
																				v1179 = (l64(a0)[first(&v698) & 7] as u64);
																				v1181 = eq64(a0, splat64(v1179 as u64));
																				v1182 = bic_r(v698, v1181);
																				v1183 = any(&v1182);
																				if v1183 {
																					i7ae2cc255aaccbb9(cx, fp.wrapping_add(137216), v698, a0, a4, a5);
																					v1187 = fla((fp as u64).wrapping_add(157184), 384);
																					cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v698, 384);
																					break 'b150;
																				} else {
																					i7da126747d4a94be(cx, fp.wrapping_add(137216), v698, v1179, a4, a5);
																					v1191 = fla((fp as u64).wrapping_add(157184), 384);
																					cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v698, 384);
																					break 'b150;
																				}
																			}
																			'b172: {
																				cpyb((fp as u64).wrapping_add(60672), (fp as u64).wrapping_add(72960), &v698, 384);
																				v1196 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																				v1197 = and_r(v698, v1196);
																				v1198 = any(&v1197);
																				if v1198 {
																					v1200 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v1197, v1177);
																					(v1230, v1231, v1232) = (v1197, v1200, v591);
																					'l171: loop {
																						v1233 = any(&v1230);
																						if v1233 {
																							v1236 = cne_r(v1231, splat(4294967295u32 as u32));
																							v1237 = and_r(v1230, v1236);
																							v1238 = any(&v1237);
																							if v1238 {
																								'b206: {
																									v1241 = lda_u32(v38, v1237);
																									v1242 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v1237, a0, v1241, v1231, splat(2u32 as u32));
																									v1243 = eq64(v1242, v403);
																									v1244 = v1243;
																									v1245 = and_r(v1237, v1244);
																									v1246 = any(&v1245);
																									if v1246 {
																										v1249 = lda_u32(v38, v1245);
																										v1250 = i799d2afe8bc60e80(cx, fp.wrapping_add(144896), v1245, a0, v1249, v1231, splat(3u32 as u32));
																										v1252 = bsl_r(v1245, ge64s(v1250, splat64((0i64 as i64) as u64)), v1243);
																										v1255 = v1252;
																										break 'b206;
																									} else {
																										v1255 = v1243;
																										break 'b206;
																									}
																								}
																								'b217: {
																									v1256 = v1255;
																									v1257 = and_r(v1237, v1256);
																									v1258 = any(&v1257);
																									if v1258 {
																										v1260 = lda_u32(v38, v1257);
																										v1261 = i799d2afe8bc60e80(cx, fp.wrapping_add(137216), v1257, a0, v1260, v1231, splat(4u32 as u32));
																										v1262 = i2aec31032e4a43b1(cx, fp.wrapping_add(137216), v1257, a1, v1261);
																										v1264 = bsl_r(v1257, ceq_r(v1262, R([vdupq_n_u32(0); 2])), v1255);
																										v1267 = v1264;
																										break 'b217;
																									} else {
																										v1267 = v1255;
																										break 'b217;
																									}
																								}
																								v1268 = v1267;
																								v1269 = and_r(v1237, v1268);
																								v1271 = bsl_r(v1269, add_r(v1232, splat(1u32 as u32)), v1232);
																								v1272 = bic_r(v1237, v693);
																								v1273 = any(&v1272);
																								if v1273 {
																									v1275 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(137216), v1272, v1177);
																									(v1230, v1231, v1232) = (v1272, v1275, v1271);
																									continue 'l171;
																								} else {
																									v1203 = v1271;
																									break 'b172;
																								}
																							} else {
																								v1203 = v1232;
																								break 'b172;
																							}
																						} else {
																							v1203 = v1232;
																							break 'b172;
																						}
																					}
																				} else {
																					v1203 = v591;
																					break 'b172;
																				}
																			}
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v415);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v694);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v583);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v695);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v1203);
																			v1226 = add64(a1, cat_w(add_r(v397, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
																			sta_u64(v1226, v698, v696);
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		} else {
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		}
																	}
																} else {
																	(v573, v574) = (v414, v416);
																	break 'b99;
																}
															}
															v575 = bic_r(v392, v573);
															v576 = any(&v575);
															if v576 {
																v1278 = v380.wrapping_add(1u32);
																(v379, v380, v381, v382) = (v575, v1278, v573, v574);
																continue 'l61;
															} else {
																(v385, v386) = (v573, v574);
																break 'b73;
															}
														}
													} else {
														(v385, v386) = (v381, v382);
														break 'b73;
													}
												} else {
													(v385, v386) = (v381, v382);
													break 'b73;
												}
											}
											v387 = bic_r(v118, v385);
											v388 = bsl_r(v387, splat(0u32 as u32), v386);
											v55 = v388;
											break 'b5;
										}
									} else {
										v55 = v117;
										break 'b5;
									}
								}
							} else {
								v55 = v117;
								break 'b5;
							}
						}
					} else {
						v55 = v86;
						break 'b5;
					}
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `runs_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32289030552f3ed7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v43: bool;
	let mut v49: R<4>;
	v0 = k;
	v11 = (l64(a0)[first(&v0) & 7] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = any(&v14);
	if v15 {
		'b5: {
			v21 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v25 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v28 = cne_r(v25, splat(0u32 as u32));
			v29 = and_r(v0, v28);
			v30 = bic_r(v0, v28);
			v31 = any(&v29);
			if v31 {
				sta_u64_o(add64(a0, add64(v21, mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v29, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v43 = any(&v30);
		if v43 {
			v49 = add64(a0, add64(v21, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])))));
			sta_u32_o(v49, v30, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i35894cdc66be6697(cx, fp.wrapping_add(0), v0, v11, a1, a2, a3);
		return ;
	}
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3229489232c6d8db(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v23: i32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v128: bool;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v23 = 0i32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v33 = lda_u32_o(add64(v29, v31), v3);
		v36 = ceq_r(and_r(v33, splat(536870912u32 as u32)), splat(0u32 as u32));
		v37 = and_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v40 = i78702b2b2dad92b2(cx, fp.wrapping_add(11776), v37, a0, a1, a2, a3, a4, false);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v13, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v3, v43);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u64(v28, v45);
			v50 = lda_u32_o(add64(v48, v31), v45);
			v52 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
			v54 = lda_u64(add64(a0, splat64(184u64 as u64)), v45);
			v55 = lda_u64(v28, v45);
			v59 = lda_u32_o(add64(v55, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v60 = i7baeab61bf5819cd(cx, fp.wrapping_add(11776), v45, v54, v59);
			v62 = ceq_r(v60, splat(4294967295u32 as u32));
			v63 = and_r(v45, v62);
			v64 = bsl_r(v63, splat(0u32 as u32), v44);
			v65 = orr_r(v43, v63);
			v66 = bic_r(v45, v65);
			v67 = any(&v66);
			if v67 {
				'b11: {
					v73 = ceq_r(v52, splat(2u32 as u32));
					v74 = and_r(v66, v73);
					v75 = any(&v74);
					if v75 {
						v78 = i78702b2b2dad92b2(cx, fp.wrapping_add(11776), v74, a0, a1, a2, a3, a4, true);
						v79 = bsl_r(v74, v78, v64);
						v80 = orr_r(v65, v74);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v65, v64);
						break 'b11;
					}
				}
				v85 = bic_r(v66, v83);
				v86 = any(&v85);
				if v86 {
					'b16: {
						v88 = i78702b2b2dad92b2(cx, fp.wrapping_add(11776), v85, a0, a1, a2, a3, a4, false);
						if a2 {
							v91 = cgt_r(v88, splat(0u32 as u32));
							v94 = v91;
							break 'b16;
						} else {
							v94 = splat(if a2 { u32::MAX } else { 0 });
							break 'b16;
						}
					}
					'b19: {
						v95 = v94;
						v96 = bic_r(v85, v95);
						v97 = any(&v96);
						if v97 {
							v99 = i50fb56c73235a5ce(cx, fp.wrapping_add(11776), v96, a0, a1);
							v101 = bsl_r(v96, ceq_r(v99, R([vdupq_n_u32(0); 2])), v94);
							v104 = v101;
							break 'b19;
						} else {
							v104 = v94;
							break 'b19;
						}
					}
					v105 = v104;
					v106 = and_r(v85, v105);
					v107 = bsl_r(v106, v88, v84);
					v108 = orr_r(v83, v106);
					v109 = bic_r(v85, v108);
					v110 = any(&v109);
					if v110 {
						'b26: {
							v113 = ceq_r(v52, splat(4u32 as u32));
							v114 = and_r(v109, v113);
							v115 = bic_r(v109, v113);
							v116 = any(&v114);
							if v116 {
								'b27: {
									v119 = i278157603036c9f3(cx, fp.wrapping_add(11776), v114, a0, v60, splat(1u32 as u32), splat((1i64 as i32) as u32));
									v120 = i6f649f64d48eb8f1(cx, fp.wrapping_add(11776), v114, a0, a1, v60, v119, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
									v121 = ceq_r(v120, R([vdupq_n_u32(0); 2]));
									v122 = v121;
									v123 = and_r(v114, v122);
									v124 = any(&v123);
									if v124 {
										v130 = i278157603036c9f3(cx, fp.wrapping_add(11776), v123, a0, v60, splat(0u32 as u32), splat((1i64 as i32) as u32));
										v131 = i6f649f64d48eb8f1(cx, fp.wrapping_add(11776), v123, a0, a1, v60, v130, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
										v133 = bsl_r(v123, ceq_r(v131, R([vdupq_n_u32(0); 2])), v121);
										v136 = v133;
										break 'b27;
									} else {
										v136 = v121;
										break 'b27;
									}
								}
								v137 = and_r(v136, splat(1));
								v127 = v137;
								break 'b26;
							} else {
								v127 = splat(v23 as u32);
								break 'b26;
							}
						}
						'b30: {
							v128 = any(&v115);
							if v128 {
								v139 = add64(a0, splat64(192u64 as u64));
								v140 = lda_u64(v139, v115);
								v141 = lda_u64(v139, v115);
								v143 = lda_u32(add64(a0, splat64(200u64 as u64)), v115);
								v145 = lda_u32_o(add64(v141, splat64(324u64 as u64)), v115);
								v152 = lda_u32_o(add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v145, v143), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v115);
								v154 = i278157603036c9f3(cx, fp.wrapping_add(11776), v115, a0, v60, v52, v152);
								v155 = i6f649f64d48eb8f1(cx, fp.wrapping_add(11776), v115, a0, a1, v60, v154, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
								v158 = bsl_r(v115, and_r(ceq_r(v155, R([vdupq_n_u32(0); 2])), splat(1)), v127);
								v161 = v158;
								break 'b30;
							} else {
								v161 = v127;
								break 'b30;
							}
						}
						'b33: {
							v163 = cne_r(v161, R([vdupq_n_u32(0); 2]));
							v164 = and_r(v109, v163);
							v165 = bic_r(v109, v163);
							v166 = any(&v164);
							if v166 {
								v168 = ie259242a20ae1836(cx, fp.wrapping_add(11776), v164, a0, a1, splat(2147483647u32 as u32), splat((1i64 as i32) as u32), a3, a4, v88);
								v171 = v168;
								break 'b33;
							} else {
								v171 = splat(v14 as u32);
								break 'b33;
							}
						}
						v173 = bsl_r(v109, bsl_r(v165, v88, v171), v107);
						v70 = v173;
						break 'b8;
					} else {
						v70 = v107;
						break 'b8;
					}
				} else {
					v70 = v84;
					break 'b8;
				}
			} else {
				v70 = v64;
				break 'b8;
			}
		} else {
			v70 = v44;
			break 'b8;
		}
	}
	return v70;
}

/// `po_keyed`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i326b0f615a39864a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v31: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v67: u32;
	'b4: {
		v0 = k;
		v13 = lda_u64(a1, v0);
		v14 = add64(a1, splat64(72u64 as u64));
		v15 = lda_u64(a1, v0);
		v16 = id950aed209097514(cx, fp.wrapping_add(12800), v0, a0, v15, v14, a2);
		v17 = i04bf4d48d384fb5a(cx, fp.wrapping_add(12800), v0, a0, v13, v14, v16);
		v19 = ceq_r(v17, splat(4294967295u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lda_u64(a1, v21);
			v28 = lda_u32_o(add64(v24, cat_w(add_r(v17, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v21);
			(v33, v34, v35, v36) = (v21, 0u32, splat(2u32 as u32), v20);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(splat(v34 as u32), v28);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u64(a1, v46);
							v51 = add_r(v17, splat(40u32 as u32));
							v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(v34) as u32)), R([vdupq_n_u32(0); 2]))), v46);
							v57 = i1d347e08ff95399e(cx, fp.wrapping_add(12800), v46, a0, a1, v56, a3);
							v59 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
							v60 = and_r(v46, v59);
							v61 = bsl_r(v60, splat(0u32 as u32), v35);
							v62 = orr_r(v36, v60);
							v63 = bic_r(v46, v62);
							v64 = any(&v63);
							if v64 {
								v67 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36) = (v63, v67, v61, v62);
								continue 'l3;
							} else {
								(v39, v40) = (v62, v61);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v21, v39);
				v42 = bsl_r(v41, splat(1u32 as u32), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v31 = splat(2u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `packed_perm`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32875d207fc0c85e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `po_key_order`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32dc5d4a9bda4482(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words2(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words2(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
					continue 'l1;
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

/// `ch_pattern_insert`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32e1f920ddc1d8dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `wv_xv`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32f66973868dc96f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i544cfae13e0f7bd6(cx, fp.wrapping_add(10752), v33, a0, a2);
			v37 = i1bea71dc099aba01(cx, fp.wrapping_add(10752), v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = i53eafec62a86af7b(cx, fp.wrapping_add(10752), v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

