//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c393c389038d08(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v143: i64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = i084fe97c0116720b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, splat(v26 as u32), a2, splat(0u32 as u32));
		v54 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, splat(v26 as u32), a2, splat(1u32 as u32));
		v55 = i19f96b0af2483977(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v53, v54);
		v56 = i921358e3540ef149(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
		(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v50, v56, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v70 = any(&v59);
				if v70 {
					v79 = cne_r(v60, splat(4294967295u32 as u32));
					v80 = and_r(v59, v79);
					v81 = any(&v80);
					if v81 {
						'b13: {
							v84 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, splat(v28 as u32), v60, splat(2u32 as u32));
							v85 = bsl_w(v80, v84, v61);
							v86 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, splat(v28 as u32), v60, splat(3u32 as u32));
							v87 = bsl_w(v80, v86, v62);
							v88 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v63);
							v89 = i364614792984b256(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, v53, v54, v85, v87);
							v91 = bsl_r(v80, add_r(v64, splat(1u32 as u32)), v64);
							v93 = bsl_r(v80, add_r(v65, v89), v65);
							v94 = cgt_r(v89, splat(16u32 as u32));
							v97 = and_r(v94, ceq_r(v66, splat(0u32 as u32)));
							v98 = and_r(v80, v97);
							v99 = bsl_r(v98, splat(2u32 as u32), v66);
							v100 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, splat(v28 as u32), v60, splat(4u32 as u32));
							v102 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v104 = bsl_w(v80, splat64(((v102 as i64)) as u64), v67);
							v106 = eq64(v100, v104);
							v107 = and_r(v80, v106);
							v108 = bic_r(v80, v107);
							v109 = bic_r(v108, v49);
							v110 = any(&v109);
							if v110 {
								v114 = bsl_r(v109, add_r(v68, splat(1u32 as u32)), v68);
								v115 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, a0, splat(v28 as u32), v60, splat(5u32 as u32));
								v116 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, splat64(a1 as u64), v115, v89);
								v118 = ceq_r(v116, splat(4294967295u32 as u32));
								v119 = and_r(v109, v118);
								v120 = bic_r(v109, v118);
								v122 = bsl_r(v119, add_r(v69, splat(1u32 as u32)), v69);
								v123 = ceq_r(v55, R([vdupq_n_u32(0); 1]));
								v125 = and_r(v123, cne_r(v116, splat(6u32 as u32)));
								v128 = and_r(v125, ceq_r(v99, splat(0u32 as u32)));
								v129 = and_r(v120, v128);
								v130 = bsl_r(v129, splat(3u32 as u32), v99);
								(v133, v134, v135) = (v130, v114, v122);
								break 'b13;
							} else {
								(v133, v134, v135) = (v99, v68, v69);
								break 'b13;
							}
						}
						v136 = bic_r(v80, v49);
						v137 = any(&v136);
						if v137 {
							v139 = i921358e3540ef149(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v136, a0, v53, v54, v88, v85, v87);
							v140 = bsl_r(v136, v139, v60);
							(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v136, v140, v85, v87, v88, v91, v93, v133, v104, v134, v135);
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76) = (v91, v133, v93, v134, v135);
							break 'b8;
						}
					} else {
						(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
						break 'b8;
					}
				} else {
					(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v143 = ((-1i64 as i32) as i64);
					v144 = i364614792984b256(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, splat64(v143 as u64), splat64(v143 as u64));
					v146 = cgt_r(v72, splat(64u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bic_r(v50, v146);
					v149 = bsl_r(v147, splat(1u32 as u32), v73);
					v150 = cgt_r(v144, splat(16u32 as u32));
					v153 = and_r(v150, ceq_r(v149, splat(0u32 as u32)));
					v154 = and_r(v148, v153);
					v155 = bsl_r(v154, splat(2u32 as u32), v149);
					v157 = cne_r(v155, splat(0u32 as u32));
					v158 = and_r(v50, v157);
					v159 = any(&v158);
					if v159 {
						{ let i = words1(v42); stj_u32(v158, v155, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v163 = orr_r(v49, v158);
						v166 = v163;
						break 'b18;
					} else {
						v166 = v49;
						break 'b18;
					}
				}
				v167 = bic_r(v50, v166);
				v168 = any(&v167);
				if v168 {
					v170 = v55;
					v171 = bic_r(v167, v170);
					v173 = add_r(v72, bsl_r(v171, splat(1u32 as u32), splat(0u32 as u32)));
					v176 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v173, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v167, add_r(v176, mul_r(splat(4u32 as u32), add_r(v74, v144))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v167, bsl_r(v171, add_r(splat(2u32 as u32), v75), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v167, orr_r(v173, R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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

/// `ukl_atomic_add_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c6c8d74d4a2f3d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v12 = { let a = l64(add64(a0, a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 16]; let b = bits(&v0); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v16 = v12;
			break 'b3;
		} else {
			v14 = i90a43fb4cceba996(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v4, a1, a2);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59d811a35ef02492(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: i64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: u64;
	let mut v133: u32;
	let mut v134: bool;
	let mut v148: R<1>;
	let mut v145: u32;
	let mut v146: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v149: bool;
	let mut v157: R<1>;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v165: u32;
	let mut v159: i32;
	let mut v161: R<1>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: i64;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: u32;
	let mut v383: R<2>;
	let mut v384: u32;
	let mut v385: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<2>;
	let mut v403: u32;
	let mut v353: bool;
	let mut v407: bool;
	let mut v356: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v414: R<2>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v477: R<2>;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v418: R<1>;
	let mut v421: R<2>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v380: R<1>;
	let mut v480: R<1>;
	let mut v481: u32;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v496: R<2>;
	let mut v497: u32;
	let mut v435: u32;
	let mut v437: u64;
	let mut v439: u32;
	let mut v441: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v464: u64;
	let mut v507: R<2>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v446: u32;
	let mut v451: u32;
	let mut v453: u64;
	let mut v457: u32;
	let mut v459: u64;
	let mut v460: i64;
	let mut v508: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v514: R<1>;
	let mut v517: R<2>;
	let mut v520: R<1>;
	let mut v523: R<2>;
	let mut v469: u64;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v576: u32;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v531: u32;
	let mut v533: u64;
	let mut v535: u32;
	let mut v537: u64;
	let mut v470: u32;
	let mut v540: u64;
	let mut v541: u32;
	let mut v560: u64;
	let mut v542: u32;
	let mut v547: u32;
	let mut v549: u64;
	let mut v553: u32;
	let mut v555: u64;
	let mut v556: i64;
	let mut v565: u64;
	let mut v566: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v54 = 0i64;
		v57 = 0u64;
		v60 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v95 = iota(cx.lid0);
	v96 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v97 = (cx.fp as u64 + 16896);
	v98 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v100 = (cx.fp as u64 + 79872);
	{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v98 as u64) as *mut u8, 176); }
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v97 as u64) as *mut u8, 176); }
	v103 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v14, v12, v94);
	if ((v103 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v107 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v14, v12, v103);
			v111 = v10.wrapping_add((((v103.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v114 = v11.wrapping_add(((v103.wrapping_mul(v62) as u64)));
			v120 = ((v103.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v121 = v13.wrapping_add(v120);
			v122 = v14.wrapping_add(v120);
			v123 = v94.wrapping_sub(v107);
			v125 = ceq_r(v95, splat(0u32 as u32));
			v126 = any(&v125);
			if v126 {
				'b17: {
					v128 = v41.wrapping_add(0u64);
					v133 = (((v121.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v134 = (v123 >= v133);
					if v134 {
						v148 = splat(if v134 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v145 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v146 = (v145 != 0u32);
							if v146 {
								v157 = splat(if v146 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v153 = (((v122.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v125, splat(if ((v153 != 0u32)) { u32::MAX } else { 0 }), splat(if v146 { u32::MAX } else { 0 }));
								v157 = v155;
								break 'b24;
							}
						}
						v159 = (words1(and_r(v157, splat(1)))[first(&v125)] as i32);
						v161 = bsl_r(v125, splat(if ((v159 != 0)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v148 = v161;
						break 'b17;
					}
				}
				'b27: {
					v149 = (words1(v148)[first(&v125)] != 0);
					if v149 {
						v165 = 1u32;
						break 'b27;
					} else {
						v165 = 0u32;
						break 'b27;
					}
				}
				(((v128 as u64)) as *mut u32).write_unaligned(v165);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v139 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v140 = (v139 != 0u32);
		if v140 {
			return;
		} else {
			'b28: {
				v169 = fla(cx.fp as u64 + 29184, 208);
				v170 = fla(cx.fp as u64 + 35840, 208);
				i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v111, v114, true);
				v172 = fla(cx.fp as u64 + 82432, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 82432), iota(0), 208), &v8, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v8, 208);
				v175 = fla(cx.fp as u64 + 42496, 64);
				v176 = v111.wrapping_add(4u64);
				v177 = (((v176 as u64)) as *const u32).read_unaligned();
				v178 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, splat(v177 as u32));
				v179 = fla(cx.fp as u64 + 29388, 208);
				v180 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v181 = fla(cx.fp as u64 + 44544, 64);
				v182 = (l64(v178)[first(&v8)] as u64);
				v184 = eq64(v178, splat64(v182 as u64));
				v185 = bic_r(v8, v184);
				v186 = any(&v185);
				if v186 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v178, v180);
					v189 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v182, v180);
					v193 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v8, 64);
				v197 = (((v176 as u64)) as *const u32).read_unaligned();
				v198 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, splat(v197 as u32));
				v199 = fla(cx.fp as u64 + 46848, 104);
				v201 = (((v111.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v202 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, splat(v201 as u32));
				v203 = fla(cx.fp as u64 + 62976, 64);
				cpy(at((cx.fp as u64 + 62976), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v8, 64);
				v205 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v208 = fla(cx.fp as u64 + 50176, 104);
				v209 = (l64(v202)[first(&v8)] as u64);
				v211 = eq64(v202, splat64(v209 as u64));
				v212 = bic_r(v8, v211);
				v213 = (l64(v169)[first(&v8)] as u64);
				v215 = eq64(v169, splat64(v213 as u64));
				v216 = bic_r(v8, v215);
				v217 = orr_r(v212, v216);
				v218 = any(&v217);
				if v218 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v202, v169, v207);
					v221 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v8, 104);
					break 'b31;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v209, v213, v207);
					v225 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v8, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v8, 104);
				v229 = fla(cx.fp as u64 + 53504, 280);
				v230 = (l64(v198)[first(&v8)] as u64);
				v232 = eq64(v198, splat64(v230 as u64));
				v233 = bic_r(v8, v232);
				v234 = orr_r(v216, v233);
				v235 = any(&v234);
				if v235 {
					ica496d2d0a534d4b(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v169, v198);
					v238 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v8, 280);
					break 'b34;
				} else {
					i59f3395b3e642d83(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v213, v230);
					v242 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v8, 280);
					break 'b34;
				}
			}
			v245 = fla(cx.fp as u64 + 63232, 104);
			cpy(at((cx.fp as u64 + 63232), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v8, 104);
			v247 = fla(cx.fp as u64 + 66560, 280);
			cpy(at((cx.fp as u64 + 66560), iota(0), 280), at((cx.fp as u64 + 53504), iota(0), 280), &v8, 280);
			(v250, v251, v252) = (v8, splat(v123 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v253 = any(&v250);
					if v253 {
						v268 = add64(v247, splat64(12u64 as u64));
						v270 = mul64(cat_w(v252, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v271 = add64(v268, v270);
						v272 = lda_u32(v271, v250);
						v274 = add64(add64(v247, splat64(24u64 as u64)), v270);
						v275 = lda_u32(v274, v250);
						v278 = cge_r(v251, mul_r(v272, v275));
						v279 = and_r(v250, v278);
						v280 = any(&v279);
						if v280 {
							v283 = lda_u32(v271, v279);
							v284 = lda_u32(v274, v279);
							v287 = bsl_r(v279, sub_r(v251, mul_r(v283, v284)), v251);
							v289 = bsl_r(v279, add_r(v252, splat(1u32 as u32)), v252);
							(v250, v251, v252) = (v279, v287, v289);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v255 = add64(v247, splat64(24u64 as u64));
					v257 = mul64(cat_w(v252, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v258 = add64(v255, v257);
					v259 = lda_u32(v258, R([vdupq_n_u32(u32::MAX); 1]));
					v260 = { let w0 = words1(v251); let w1 = words1(v259); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v261 = lda_u32(v258, R([vdupq_n_u32(u32::MAX); 1]));
					v262 = { let w0 = words1(v251); let w1 = words1(v261); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v264 = ceq_r(v252, splat(0u32 as u32));
					v265 = bic_r(v8, v264);
					v266 = any(&v264);
					if v266 {
						v293 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v264, add64(v247, splat64(40u64 as u64)));
						v296 = v293;
						break 'b43;
					} else {
						v296 = splat(v43 as u32);
						break 'b43;
					}
				}
				'b46: {
					v297 = any(&v265);
					if v297 {
						v300 = lda_u32(add64(v247, v257), v265);
						v305 = lda_u32(add64(v198, cat_w(add_r(add_r(v300, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v265);
						v306 = bsl_r(v265, v305, v296);
						v309 = v306;
						break 'b46;
					} else {
						v309 = v296;
						break 'b46;
					}
				}
				v311 = mul_r(add_r(v262, splat(1u32 as u32)), splat(1024u32 as u32));
				v313 = clt_r(v311, v309);
				v314 = bic_r(v8, v313);
				v315 = bsl_r(v314, v309, v311);
				v316 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v318 = add_r(mul_r(v262, splat(1024u32 as u32)), v95);
				(v320, v321, v322, v323, v324, v325, v326) = (v8, v318, splat64(v54 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v54 as u64), splat64(v316 as u64), splat64(v54 as u64));
				'l47: loop {
					'b52: {
						v327 = any(&v320);
						if v327 {
							v337 = clt_r(v321, v315);
							v338 = and_r(v320, v337);
							v339 = any(&v338);
							if v339 {
								'b56: {
									v342 = and_r(v338, v264);
									v343 = bic_r(v338, v264);
									v344 = any(&v342);
									if v344 {
										v348 = ic6a531a2cb1ea7cf(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v342, add64(v247, splat64(40u64 as u64)), v321, v260);
										v349 = bsl_w(v342, v348, v322);
										v352 = v349;
										break 'b56;
									} else {
										v352 = v322;
										break 'b56;
									}
								}
								'b63: {
									v353 = any(&v343);
									if v353 {
										v356 = lda_u32(add64(v247, v257), v343);
										v358 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v343, v198, add_r(v356, splat(40u32 as u32)), v321, v260);
										v360 = bsl_w(v343, v358, v352);
										v363 = v360;
										break 'b63;
									} else {
										v363 = v352;
										break 'b63;
									}
								}
								v365 = lt64s(v363, v323);
								v366 = and_r(v338, v365);
								v367 = bic_r(v338, v365);
								v369 = bsl_w(v367, v323, bsl_w(v366, v363, v324));
								v370 = bsl_w(v338, v369, v323);
								v372 = lt64s(v325, v363);
								v373 = and_r(v338, v372);
								v374 = bic_r(v338, v372);
								v376 = bsl_w(v374, v325, bsl_w(v373, v363, v326));
								v377 = bsl_w(v338, v376, v325);
								if v339 {
									v380 = bsl_r(v338, add_r(v321, splat(v96 as u32)), v321);
									(v320, v321, v322, v323, v324, v325, v326) = (v338, v380, v363, v370, v369, v377, v376);
									continue 'l47;
								} else {
									(v329, v330) = (v370, v377);
									break 'b52;
								}
							} else {
								(v329, v330) = (v323, v325);
								break 'b52;
							}
						} else {
							(v329, v330) = (v323, v325);
							break 'b52;
						}
					}
					v331 = v329;
					v332 = and_r(v95, splat(15));
					v333 = R(core::array::from_fn(|r| vshlq_u32(v95.0[r], vdupq_n_s32(-4))));
					v334 = v96.checked_div(16u32).unwrap_or(0);
					(v383, v384, v385) = (v331, 1u32, splat64(v57 as u64));
					'l55: loop {
						v386 = lo::<1, 2>(v383);
						v387 = (v384 & 15u32);
						v388 = { let v = words1(v386); let l = words1(splat(v387 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v391 = { let v = words1((lo::<1, 2>(shr64(v383, (32u64 as u32) % 64)))); let l = words1(splat(v387 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v393 = shl64(cat_w(v391, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v395 = orr_r(v393, cat_w(v388, R([vdupq_n_u32(0); 1])));
						v396 = v383;
						v399 = lt64s(v396, v395);
						v400 = bic_r(v8, v399);
						v402 = bsl_w(v400, v395, bsl_w(v399, v383, v385));
						v403 = v384.wrapping_shl(1u32 as u32);
						if ((v403 < 16u32)) {
							(v383, v384, v385) = (v402, v403, v402);
							continue 'l55;
						} else {
							'b64: {
								v407 = (v334 <= 1u32);
								if v407 {
									v414 = v402;
									break 'b64;
								} else {
									'b70: {
										v411 = ceq_r(v332, splat(0u32 as u32));
										v412 = any(&v411);
										if v412 {
											v418 = mul_r(splat(2u32 as u32), v333);
											v421 = add64(splat64(v42 as u64), mul64(cat_w(v418, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v418); stj_u32(v411, (lo::<1, 2>(v402)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v424 = add_r(v418, splat(1u32 as u32));
											v427 = add64(splat64(v42 as u64), mul64(cat_w(v424, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v424); stj_u32(v411, (lo::<1, 2>(shr64(v402, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v435 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v437 = ((v435 as u64)).wrapping_shl(32u64 as u32);
										v439 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v441 = (v437 | ((v439 as u64)));
										if ((1u32 < v334)) {
											(v444, v445) = (v441, 1u32);
											'l77: loop {
												'b87: {
													v446 = 2u32.wrapping_mul(v445);
													v451 = (((v42.wrapping_add((((v446.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v453 = ((v451 as u64)).wrapping_shl(32u64 as u32);
													v457 = (((v42.wrapping_add((((v446 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v459 = (v453 | ((v457 as u64)));
													v460 = (v444 as i64);
													if ((v460 < ((v459 as i64)))) {
														v469 = v444;
														break 'b87;
													} else {
														v469 = v459;
														break 'b87;
													}
												}
												v470 = v445.wrapping_add(1u32);
												if ((v470 < v334)) {
													(v444, v445) = (v469, v470);
													continue 'l77;
												} else {
													v464 = v469;
													break 'b78;
												}
											}
										} else {
											v464 = v441;
											break 'b78;
										}
									}
									v414 = splat64(v464 as u64);
									break 'b64;
								}
							}
							v415 = v414;
							v416 = v330;
							(v477, v478, v479) = (v416, 1u32, splat64(v57 as u64));
							'l69: loop {
								v480 = lo::<1, 2>(v477);
								v481 = (v478 & 15u32);
								v482 = { let v = words1(v480); let l = words1(splat(v481 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v485 = { let v = words1((lo::<1, 2>(shr64(v477, (32u64 as u32) % 64)))); let l = words1(splat(v481 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v487 = shl64(cat_w(v485, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v489 = orr_r(v487, cat_w(v482, R([vdupq_n_u32(0); 1])));
								v490 = v477;
								v493 = lt64s(v490, v489);
								v494 = bic_r(v8, v493);
								v496 = bsl_w(v494, v477, bsl_w(v493, v489, v479));
								v497 = v478.wrapping_shl(1u32 as u32);
								if ((v497 < 16u32)) {
									(v477, v478, v479) = (v496, v497, v496);
									continue 'l69;
								} else {
									'b79: {
										if v407 {
											v507 = v496;
											break 'b79;
										} else {
											'b86: {
												v504 = ceq_r(v332, splat(0u32 as u32));
												v505 = any(&v504);
												if v505 {
													v514 = mul_r(splat(2u32 as u32), v333);
													v517 = add64(splat64(v42 as u64), mul64(cat_w(v514, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v514); stj_u32(v504, (lo::<1, 2>(v496)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v520 = add_r(v514, splat(1u32 as u32));
													v523 = add64(splat64(v42 as u64), mul64(cat_w(v520, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v520); stj_u32(v504, (lo::<1, 2>(shr64(v496, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v531 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v533 = ((v531 as u64)).wrapping_shl(32u64 as u32);
												v535 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v537 = (v533 | ((v535 as u64)));
												if ((1u32 < v334)) {
													(v540, v541) = (v537, 1u32);
													'l92: loop {
														'b96: {
															v542 = 2u32.wrapping_mul(v541);
															v547 = (((v42.wrapping_add((((v542.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v549 = ((v547 as u64)).wrapping_shl(32u64 as u32);
															v553 = (((v42.wrapping_add((((v542 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v555 = (v549 | ((v553 as u64)));
															v556 = (v540 as i64);
															if ((v556 < ((v555 as i64)))) {
																v565 = v555;
																break 'b96;
															} else {
																v565 = v540;
																break 'b96;
															}
														}
														v566 = v541.wrapping_add(1u32);
														if ((v566 < v334)) {
															(v540, v541) = (v565, v566);
															continue 'l92;
														} else {
															v560 = v565;
															break 'b93;
														}
													}
												} else {
													v560 = v537;
													break 'b93;
												}
											}
											v507 = splat64(v560 as u64);
											break 'b79;
										}
									}
									v508 = v507;
									v510 = cne_r(v95, splat(0u32 as u32));
									v511 = bic_r(v8, v510);
									v512 = any(&v511);
									if v512 {
										v573 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v574 = fla(cx.fp as u64 + 63248, 104);
										v575 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v576 = 16u32.wrapping_mul(v123);
										sta_u64(add64(v573, cat_w(add_r(v575, splat(v576 as u32)), R([vdupq_n_u32(0); 1]))), v511, v415);
										v581 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v582 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v581, cat_w(add_r(add_r(v582, splat(v576 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v511, v508);
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `stats_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59f3395b3e642d83(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v60: R<1>;
	let mut v70: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: R<2>;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = fla(cx.fp as u64 + 6912, 280);
	v23 = add64(v22, splat64(40u64 as u64));
	v24 = fla(cx.fp as u64 + 16128, 240);
	i6b6eb541b950bbcd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
	v26 = fla(cx.fp as u64 + 50176, 240);
	cpy(at((cx.fp as u64 + 16128), iota(0), 240), at((cx.fp as u64 + 50176), iota(0), 240), &v4, 240);
	cpy(at((cx.fp as u64 + 6912).wrapping_add(40u64), iota(0), 280), at((cx.fp as u64 + 16128), iota(0), 240), &v4, 240);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v30 as u32)) as u32), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6916, 280);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v35 as u32)) as u32), |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 6920, 280);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v40 as u32)) as u32), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6924, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(v21 as u32), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 6928, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64 + 6928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 6932, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64 + 6932)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = add64(v22, splat64(24u64 as u64));
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			if ((v50 == 0u32)) {
				v60 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = ld_u32(((cx.fp as u64 + 6912).wrapping_add((v53 as u64))) as *const u8, iota(0), 280);
				v65 = add_r(add_r(v63, splat(40u32 as u32)), splat(0u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v65), 1);
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words1(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v70, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64 + 6912).wrapping_add(24u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v57 = fla(cx.fp as u64 + 24064, 280);
		cpy(at((cx.fp as u64 + 24064), iota(0), 280), at((cx.fp as u64 + 6912), iota(0), 280), &v4, 280);
		return ;
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a040fc981a5d854(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	v9 = lo::<1, 2>(a2);
	v11 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v28);
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a2b0b2d5d7f80f9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: R<2>;
	let mut v260: u64;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u64;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 99840);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				'b12: {
					v126 = fla(cx.fp as u64 + 19968, 208);
					v127 = fla(cx.fp as u64 + 26624, 208);
					v128 = (l64(v75)[first(&v123)] as u64);
					v129 = (l64(v81)[first(&v123)] as u64);
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v128, v129, false);
					v131 = fla(cx.fp as u64 + 102400, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102400), iota(0), 208), &v123, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v123, 208);
					v134 = fla(cx.fp as u64 + 33280, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20172, 208);
					v139 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v140 = fla(cx.fp as u64 + 35328, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 86016, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v123, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 86016, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 37632, 104);
					v161 = lda_u32(add64(v75, splat64(8u64 as u64)), v123);
					v162 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 82944, 64);
					cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
					v167 = lda_u32(add64(v165, splat64(4u64 as u64)), v123);
					v168 = fla(cx.fp as u64 + 40960, 104);
					v169 = (l64(v162)[first(&v123)] as u64);
					v171 = eq64(v162, splat64(v169 as u64));
					v172 = bic_r(v123, v171);
					v173 = (l64(v126)[first(&v123)] as u64);
					v175 = eq64(v126, splat64(v173 as u64));
					v176 = bic_r(v123, v175);
					v177 = orr_r(v172, v176);
					v178 = any(&v177);
					if v178 {
						iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 108544, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v123, 104);
						break 'b15;
					} else {
						ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 108544, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v123, 104);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v123, 104);
					v189 = fla(cx.fp as u64 + 82944, 208);
					cpy(at((cx.fp as u64 + 82944), iota(0), 208), at((cx.fp as u64 + 19968), iota(0), 208), &v123, 208);
					v191 = fla(cx.fp as u64 + 83128, 208);
					v192 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v123);
					v197 = clt_r(v94, add_r(v194, splat(8u32 as u32)));
					v198 = and_r(v123, v197);
					v199 = any(&v198);
					if v199 {
						'b21: {
							v201 = fla(cx.fp as u64 + 44288, 280);
							v202 = (l64(v126)[first(&v198)] as u64);
							v204 = eq64(v126, splat64(v202 as u64));
							v205 = bic_r(v198, v204);
							v206 = (l64(v158)[first(&v198)] as u64);
							v208 = eq64(v158, splat64(v206 as u64));
							v209 = bic_r(v198, v208);
							v210 = orr_r(v205, v209);
							v211 = any(&v210);
							if v211 {
								ica496d2d0a534d4b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v126, v158);
								v218 = fla(cx.fp as u64 + 107008, 280);
								cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v198, 280);
								break 'b21;
							} else {
								i59f3395b3e642d83(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v202, v206);
								v222 = fla(cx.fp as u64 + 107008, 280);
								cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v198, 280);
								break 'b21;
							}
						}
						i04911acd4c5ea76e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v158, v159, v201, v94);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					v214 = fla(cx.fp as u64 + 53248, 216);
					v215 = any(&v176);
					if v215 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v126);
						v228 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b24;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v173);
						v232 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v235 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
					v236 = fla(cx.fp as u64 + 60160, 216);
					if v215 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v126);
						v239 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b27;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v173);
						v243 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b27;
					}
				}
				v247 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v248 = add_r(v235, v247);
				cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
				v250 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v252 = lda_u32(add64(v250, splat64(4u64 as u64)), v123);
				v255 = clt_r(v94, mul_r(v248, v252));
				v256 = and_r(v123, v255);
				v257 = any(&v256);
				if v257 {
					'b32: {
						v259 = fla(cx.fp as u64 + 67072, 472);
						v260 = (l64(v126)[first(&v256)] as u64);
						v262 = eq64(v126, splat64(v260 as u64));
						v263 = bic_r(v256, v262);
						v264 = (l64(v158)[first(&v256)] as u64);
						v266 = eq64(v158, splat64(v264 as u64));
						v267 = bic_r(v256, v266);
						v268 = orr_r(v263, v267);
						v269 = any(&v268);
						if v269 {
							icd90bafd3a7bf594(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v126, v158);
							v273 = fla(cx.fp as u64 + 119808, 472);
							cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v256, 472);
							break 'b32;
						} else {
							i2a5175db0ec3e0bc(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v260, v264);
							v277 = fla(cx.fp as u64 + 119808, 472);
							cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v256, 472);
							break 'b32;
						}
					}
					v280 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v281 = fla(cx.fp as u64 + 37656, 104);
					v282 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v283 = fla(cx.fp as u64 + 37660, 104);
					v284 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v286 = lda_u32(add64(v280, splat64(36u64 as u64)), v256);
					v288 = cne_r(v286, splat(0u32 as u32));
					v289 = bic_r(v256, v288);
					i36afd837af21aeb5(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v158, v159, v259, bsl_r(v289, v282, v284), v94);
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
		ic8578bf875ea1d72(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5abcf8498a418091(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v165: u64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v187: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 41472);
	{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, splat(v118 as u32));
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, splat(v121 as u32));
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, splat(v124 as u32));
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i269bba0499a50528(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v119, v125, v122, v86, v126, 1u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				'b15: {
					v136 = fla(cx.fp as u64 + 20736, 48);
					v137 = v72.wrapping_add(24u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v138 as u32));
					v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v141 as u32));
					v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v147 = fla(cx.fp as u64 + 22272, 48);
					v148 = (l64(v139)[first(&v132)] as u64);
					v150 = eq64(v139, splat64(v148 as u64));
					v151 = bic_r(v132, v150);
					v152 = (l64(v142)[first(&v132)] as u64);
					v154 = eq64(v142, splat64(v152 as u64));
					v155 = bic_r(v132, v154);
					v156 = orr_r(v151, v155);
					v157 = any(&v156);
					if v157 {
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
						v161 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v132, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v148, v152, 8u32, v144, v146);
						v165 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v165 as u64); 16], &v132, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v132, 48);
				v170 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v171 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v170 as u32));
				v173 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v173 as u32));
				v175 = (((v123 as u64)) as *const u32).read_unaligned();
				v176 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v175 as u32));
				v177 = (((v137 as u64)) as *const u32).read_unaligned();
				v178 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v177 as u32));
				v179 = i0bcf7109291b52fd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, splat64(v58 as u64), v119, v171, v174, v176, v178, v136, v122, v86, v127, 1u32, splat64(0u64 as u64), splat(0u32 as u32));
				v181 = lda_u32(add64(v122, splat64(324u64 as u64)), v132);
				v187 = add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v86), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
				sta_u32(v187, v132, orr_r(splat(268435456u32 as u32), v179));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac8227e1156f468(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5adcc7b289572998(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v30 as u32));
			v33 = lda_u32(add64(v31, splat64(320u64 as u64)), v10);
			v34 = add_r(splat(320u32 as u32), v33);
			v36 = lda_u32(add64(v31, splat64(616u64 as u64)), v10);
			v38 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v34, v36).0[r], vdupq_n_s32(-2))));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v43 = cgt_r(v41, splat(0u32 as u32));
		v44 = and_r(v10, v43);
		v45 = bsl_r(v44, v41, splat(0u32 as u32));
		v46 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v46.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v52 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v53 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v52 as u32));
			v55 = lda_u32(add64(v53, splat64(320u64 as u64)), v10);
			v56 = add_r(splat(320u32 as u32), v55);
			v58 = lda_u32(add64(v53, splat64(616u64 as u64)), v10);
			v60 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v56, v58).0[r], vdupq_n_s32(-2))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v65 = cgt_r(v63, v45);
		v66 = and_r(v10, v65);
		v67 = bsl_r(v66, v63, v45);
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v68.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v74 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v75 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v74 as u32));
			v77 = lda_u32(add64(v75, splat64(320u64 as u64)), v10);
			v78 = add_r(splat(320u32 as u32), v77);
			v80 = lda_u32(add64(v75, splat64(616u64 as u64)), v10);
			v82 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v78, v80).0[r], vdupq_n_s32(-2))));
			v85 = v82;
			break 'b9;
		} else {
			v85 = splat(0u32 as u32);
			break 'b9;
		}
	}
	'b12: {
		v87 = cgt_r(v85, v67);
		v88 = and_r(v10, v87);
		v89 = bsl_r(v88, v85, v67);
		v90 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v90.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v96 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v97 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v96 as u32));
			v99 = lda_u32(add64(v97, splat64(320u64 as u64)), v10);
			v100 = add_r(splat(320u32 as u32), v99);
			v102 = lda_u32(add64(v97, splat64(616u64 as u64)), v10);
			v104 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v100, v102).0[r], vdupq_n_s32(-2))));
			v107 = v104;
			break 'b12;
		} else {
			v107 = splat(0u32 as u32);
			break 'b12;
		}
	}
	'b15: {
		v109 = cgt_r(v107, v89);
		v110 = and_r(v10, v109);
		v111 = bsl_r(v110, v107, v89);
		v112 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v112.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v118 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v119 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v118 as u32));
			v121 = lda_u32(add64(v119, splat64(320u64 as u64)), v10);
			v122 = add_r(splat(320u32 as u32), v121);
			v124 = lda_u32(add64(v119, splat64(616u64 as u64)), v10);
			v126 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v122, v124).0[r], vdupq_n_s32(-2))));
			v129 = v126;
			break 'b15;
		} else {
			v129 = splat(0u32 as u32);
			break 'b15;
		}
	}
	'b18: {
		v131 = cgt_r(v129, v111);
		v132 = and_r(v10, v131);
		v133 = bsl_r(v132, v129, v111);
		v134 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v134.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v140 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v140 as u32));
			v143 = lda_u32(add64(v141, splat64(320u64 as u64)), v10);
			v144 = add_r(splat(320u32 as u32), v143);
			v146 = lda_u32(add64(v141, splat64(616u64 as u64)), v10);
			v148 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v144, v146).0[r], vdupq_n_s32(-2))));
			v151 = v148;
			break 'b18;
		} else {
			v151 = splat(0u32 as u32);
			break 'b18;
		}
	}
	'b21: {
		v153 = cgt_r(v151, v133);
		v154 = and_r(v10, v153);
		v155 = bsl_r(v154, v151, v133);
		v156 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v156.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v162 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v162 as u32));
			v165 = lda_u32(add64(v163, splat64(320u64 as u64)), v10);
			v166 = add_r(splat(320u32 as u32), v165);
			v168 = lda_u32(add64(v163, splat64(616u64 as u64)), v10);
			v170 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v166, v168).0[r], vdupq_n_s32(-2))));
			v173 = v170;
			break 'b21;
		} else {
			v173 = splat(0u32 as u32);
			break 'b21;
		}
	}
	'b24: {
		v175 = cgt_r(v173, v155);
		v176 = and_r(v10, v175);
		v177 = bsl_r(v176, v173, v155);
		v178 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v178.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v184 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v185 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v184 as u32));
			v187 = lda_u32(add64(v185, splat64(320u64 as u64)), v10);
			v188 = add_r(splat(320u32 as u32), v187);
			v190 = lda_u32(add64(v185, splat64(616u64 as u64)), v10);
			v192 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v188, v190).0[r], vdupq_n_s32(-2))));
			v195 = v192;
			break 'b24;
		} else {
			v195 = splat(0u32 as u32);
			break 'b24;
		}
	}
	v197 = cgt_r(v195, v177);
	v198 = and_r(v10, v197);
	return bsl_r(v198, v195, v177);
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b2a23c2896c7f8e(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	'b5: {
		v2 = k;
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a3)[first(&v2)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 7424, 208);
				v29 = fla(cx.fp as u64 + 14080, 208);
				v30 = any(&v20);
				if v30 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v17, a1, a2, true);
					v41 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v45 = fla(cx.fp as u64 + 20736, 64);
				v46 = a1.wrapping_add(4u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v47 as u32));
				v49 = fla(cx.fp as u64 + 7628, 208);
				v50 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v51 = fla(cx.fp as u64 + 22784, 64);
				v52 = (l64(v48)[first(&v2)] as u64);
				v54 = eq64(v48, splat64(v52 as u64));
				v55 = bic_r(v2, v54);
				v56 = any(&v55);
				if v56 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v50);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v52, v50);
					v63 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v67 = (((v46 as u64)) as *const u32).read_unaligned();
			v68 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v67 as u32));
			v69 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v71 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v2);
			v75 = cne_r(v73, splat(0u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = any(&v76);
			if v77 {
				'b14: {
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
					v80 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v82 = lda_u32(add64(v80, splat64(0u64 as u64)), v76);
					v83 = fla(cx.fp as u64 + 25088, 216);
					v84 = (l64(v28)[first(&v76)] as u64);
					v86 = eq64(v28, splat64(v84 as u64));
					v87 = bic_r(v76, v86);
					v88 = any(&v87);
					if v88 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v92 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v96 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					}
				}
				'b17: {
					v99 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v100 = fla(cx.fp as u64 + 32000, 216);
					if v88 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v103 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v107 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					}
				}
				v111 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v114 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v76);
				v117 = mul_r(v112, v116);
				v119 = cgt_r(v82, v117);
				v120 = bic_r(v76, v119);
				v121 = bsl_r(v120, v117, v82);
				v122 = fla(cx.fp as u64 + 7608, 208);
				v123 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v124 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v123);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v126 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v128 = lda_u32(add64(v126, splat64(4u64 as u64)), v76);
				v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v128, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v133, v134) = (v76, splat(1u32 as u32));
				'l18: loop {
					'b23: {
						v135 = any(&v133);
						if v135 {
							v145 = clt_r(v134, v131);
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								v151 = bsl_r(v146, mul_r(v134, splat(2u32 as u32)), v134);
								(v133, v134) = (v146, v151);
								continue 'l18;
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					v137 = mul_r(v124, v134);
					v139 = cgt_r(v121, v137);
					v140 = bic_r(v76, v139);
					v142 = bsl_r(v76, bsl_r(v140, v137, v121), splat(0u32 as u32));
					v34 = v142;
					break 'b5;
				}
			} else {
				v34 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i9f006e365d0ea78c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, a2, v21, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b43cad45b912764(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b8a92bde3da083c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = ia0e7274a2eb4e2e9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b9fca4119f7f6b4(cx: Cx) {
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
	ib3ee712e6a57c5c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb02ddd318be0fc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib2860d13266d6f98(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

