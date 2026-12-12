//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `clif_f16_side`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i66deaa3220de8d99(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v21: u64;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v54: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v195: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v204: R<2>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v238: R<4>;
	let mut v284: R<2>;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v21 = 0u64;
		v23 = 0u32;
		v32 = (l64(a0)[first(&v6) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v6, v34);
		v36 = (l64(a1)[first(&v6) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v6, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a2)[first(&v6) & 7] as u64);
		v43 = eq64(a2, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = 4u32.wrapping_mul(a3);
				v54 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v60 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v61 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v62 = mul_r(v61, splat(4u32 as u32));
				v63 = icb81523e1dbb6364(cx, fp.wrapping_add(10240), v6, a0, v60, v62, 4u32);
				v64 = lo::<2, 4>(v63);
				v66 = icb81523e1dbb6364(cx, fp.wrapping_add(10240), v6, a0, v60, add_r(v62, splat(4u32 as u32)), 4u32);
				v67 = lo::<2, 4>(v66);
				v72 = lda_u32(add64(a1, splat64((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v74 = cne_r(v72, splat(0u32 as u32));
				v75 = and_r(v6, v74);
				v76 = any(&v75);
				if v76 {
					v83 = add64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
					v86 = lt64(cat_w(v72, R([vdupq_n_u32(0); 2])), v83);
					v87 = and_r(v75, v86);
					v88 = bic_r(v75, v87);
					v89 = any(&v88);
					if v89 {
						v100 = sub_r(sub_r(v72, v54), splat(8u32 as u32));
						v102 = clt_r(v67, v100);
						v103 = bic_r(v88, v102);
						v105 = bsl_r(v88, bsl_r(v103, v100, v67), v67);
						v107 = clt_r(v64, v105);
						v108 = bic_r(v88, v107);
						v110 = bsl_r(v88, bsl_r(v108, v105, v64), v64);
						(v92, v93, v94, v95) = (v87, 0u64, v110, v105);
						break 'b8;
					} else {
						(v92, v93, v94, v95) = (v87, 0u64, v64, v67);
						break 'b8;
					}
				} else {
					(v92, v93, v94, v95) = (v12, v21, v64, v67);
					break 'b8;
				}
			}
			v96 = bic_r(v6, v92);
			v97 = any(&v96);
			if v97 {
				'b13: {
					v117 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v96);
					v120 = shr64(add64(cat_w(v117, R([vdupq_n_u32(0); 2])), splat64(255u64 as u64)), (8u64 as u32) % 64);
					v122 = mul64(cat_w(v61, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v124 = lt64(v122, v120);
					v125 = and_r(v96, v124);
					v126 = bic_r(v96, v124);
					v127 = any(&v125);
					if v127 {
						v130 = sub64(v120, v122);
						v132 = lt64(splat64(4u64 as u64), v130);
						v133 = bic_r(v125, v132);
						v135 = lo::<2, 4>(bsl_w(v133, v130, splat64(4u64 as u64)));
						v138 = v135;
						break 'b13;
					} else {
						v138 = splat(v23 as u32);
						break 'b13;
					}
				}
				v139 = bsl_r(v126, splat(0u32 as u32), v138);
				v141 = ceq_r(v139, splat(0u32 as u32));
				v142 = and_r(v96, v141);
				v143 = bsl_w(v142, splat64(0u64 as u64), splat64(v93 as u64));
				v144 = orr_r(v92, v142);
				v145 = bic_r(v96, v144);
				v146 = any(&v145);
				if v146 {
					'b18: {
						v148 = cat_w(v94, R([vdupq_n_u32(0); 2]));
						v149 = cat_w(v95, R([vdupq_n_u32(0); 2]));
						v151 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
						v153 = ceq_r(v151, splat(0u32 as u32));
						v154 = bic_r(v145, v153);
						v155 = any(&v154);
						if v155 {
							v161 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v151, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
							v163 = lt64(v161, v149);
							v164 = bic_r(v154, v163);
							v167 = icb81523e1dbb6364(cx, fp.wrapping_add(10240), v154, a0, v54, (lo::<2, 4>(bsl_w(v164, v149, v161))), 2u32);
							v169 = bsl_r(v154, (lo::<2, 4>(v167)), splat(0u32 as u32));
							v172 = v169;
							break 'b18;
						} else {
							v172 = splat(0u32 as u32);
							break 'b18;
						}
					}
					v175 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v151, R([vdupq_n_u32(0); 2]))));
					v177 = lt64(v175, v149);
					v178 = bic_r(v145, v177);
					v181 = icb81523e1dbb6364(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<2, 4>(bsl_w(v178, v149, v175))), 2u32);
					v182 = lo::<2, 4>(v181);
					v185 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v139, R([vdupq_n_u32(0); 2]))));
					v188 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
					(v190, v191, v192) = (v145, v172, v172);
					'l19: loop {
						'b24: {
							v193 = any(&v190);
							if v193 {
								v241 = clt_r(v191, v182);
								v242 = and_r(v190, v241);
								v243 = any(&v242);
								if v243 {
									v247 = add64(v185, cat_w(v191, R([vdupq_n_u32(0); 2])));
									v249 = lt64(v247, v149);
									v250 = bic_r(v242, v249);
									v253 = icb81523e1dbb6364(cx, fp.wrapping_add(10240), v242, a0, v54, (lo::<2, 4>(bsl_w(v250, v149, v247))), 8u32);
									v254 = orr_r(v253, splat64(9259542123273814144u64 as u64));
									v257 = sub64(v254, and_r(v188, splat64(((!9259542123273814144u64)) as u64)));
									v259 = and_r(mvn_r(v253), v188);
									v261 = mvn_r(eor_r(v253, v188));
									v265 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v259, and_r(v261, mvn_r(v257))));
									v266 = sub_r(v182, v191);
									v268 = cge_r(v266, splat(8u32 as u32));
									v269 = bic_r(v242, v268);
									v275 = bsl_w(v269, and_r(v265, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v266), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v265);
									v276 = { let w0 = l64(v275); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v279 = bsl_r(v242, add_r(v192, (lo::<2, 4>(v276))), v192);
									v280 = bic_r(v242, v144);
									v281 = any(&v280);
									if v281 {
										v284 = add_r(v191, splat(8u32 as u32));
										(v190, v191, v192) = (v280, v284, v279);
										continue 'l19;
									} else {
										v195 = v279;
										break 'b24;
									}
								} else {
									v195 = v192;
									break 'b24;
								}
							} else {
								v195 = v192;
								break 'b24;
							}
						}
						v200 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v145);
						v202 = (v48.wrapping_add(16u32) & 31u32);
						v204 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v200.0[r], vdupq_n_s32(-(((v202 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
						v208 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v139, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v210 = lt64(v208, v149);
						v211 = bic_r(v145, v210);
						v214 = icb81523e1dbb6364(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<2, 4>(bsl_w(v211, v149, v208))), 2u32);
						v217 = add64(v185, cat_w((lo::<2, 4>(v214)), R([vdupq_n_u32(0); 2])));
						v218 = cat_w(v195, R([vdupq_n_u32(0); 2]));
						v221 = add64(v217, mul64(v218, cat_w(v204, R([vdupq_n_u32(0); 2]))));
						v223 = lt64(v221, v149);
						v224 = bic_r(v145, v223);
						v227 = icb81523e1dbb6364(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<2, 4>(bsl_w(v224, v149, v221))), 8u32);
						v229 = cge_r(v204, splat(8u32 as u32));
						v230 = bic_r(v145, v229);
						v231 = (!0u64);
						v238 = bsl_w(v145, and_r(v227, bsl_w(v230, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v204, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v231 as u64))), v143);
						v80 = v238;
						break 'b5;
					}
				} else {
					v80 = v143;
					break 'b5;
				}
			} else {
				v80 = splat64(v93 as u64);
				break 'b5;
			}
		} else {
			v78 = i78e51d07fa00a125(cx, fp.wrapping_add(0), v6, v32, v36, v41, a3, a4);
			v80 = v78;
			break 'b5;
		}
	}
	return v80;
}

/// `wn_probe`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i66f0f579c62f48ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: u64, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v18: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v50: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v102: bool;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v137: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v104: R<2>;
	let mut v118: R<2>;
	let mut v123: R<4>;
	let mut v125: u64;
	let mut v145: u64;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v134: u32;
	'b3: {
		v0 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a3.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v18 = (a1 == 0u32);
		if v18 {
			v22 = 4u32;
			break 'b3;
		} else {
			v22 = 16u32;
			break 'b3;
		}
	}
	'b6: {
		v26 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v22) as u64)) as u64)), v0);
		v27 = sub_r(v26, splat(1u32 as u32));
		if v18 {
			v31 = 28u32;
			break 'b6;
		} else {
			v31 = 32u32;
			break 'b6;
		}
	}
	v35 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v31) as u64)) as u64)), v0);
	v36 = add_r(splat(384u32 as u32), v35);
	v37 = ib551af4794f6bb14(cx, fp.wrapping_add(4096), v0, a0, a1);
	v38 = i349e95c4f7aa6be7(cx, fp.wrapping_add(4096), v0, a2, a3, a4);
	v39 = and_r(v38, v27);
	(v41, v42, v43, v44, v45) = (v0, 0u32, v39, splat(v14 as u32), v6);
	'l7: loop {
		'b12: {
			v46 = any(&v41);
			if v46 {
				v54 = cle_r(splat(v42 as u32), v27);
				v55 = and_r(v41, v54);
				v56 = any(&v55);
				if v56 {
					'b17: {
						v60 = add_r(v36, mul_r(v43, v37));
						v63 = { let mut b = bits(&v55); let mut o = [0; 8]; if b != 0 { let a = l64(add64(a0, cat_w(v60, R([vdupq_n_u32(0); 2]))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v55, v65);
						v67 = bsl_r(v66, splat(4294967295u32 as u32), v44);
						v68 = orr_r(v45, v66);
						v69 = bic_r(v55, v68);
						v70 = any(&v69);
						if v70 {
							'b19: {
								v74 = ceq_r(v63, splat(1u32 as u32));
								v75 = and_r(v69, v74);
								v76 = any(&v75);
								if v76 {
									v88 = lda_u32(add64(a0, cat_w(add_r(v60, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
									v89 = ceq_r(v88, a2);
									(v99, v100, v101) = (v75, 0u32, v89);
									'l18: loop {
										'b26: {
											v102 = any(&v99);
											if v102 {
												v113 = and_r(clt_r(splat(v100 as u32), a4), v101);
												v114 = and_r(v99, v113);
												v115 = any(&v114);
												if v115 {
													v118 = add_r(v60, splat(8u32 as u32));
													v123 = lda_u64(add64(a0, cat_w(add_r(v118, splat(8u32.wrapping_mul(v100) as u32)), R([vdupq_n_u32(0); 2]))), v114);
													v125 = ((v100 as u64)).wrapping_mul(8u64);
													v145 = v125.wrapping_shl(5u64 as u32);
													v127 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v129 = bsl_r(v114, eq64(v123, v127), v101);
													v130 = bic_r(v114, v68);
													v131 = any(&v130);
													if v131 {
														v134 = v100.wrapping_add(1u32);
														(v99, v100, v101) = (v130, v134, v129);
														continue 'l18;
													} else {
														v104 = v129;
														break 'b26;
													}
												} else {
													v104 = v101;
													break 'b26;
												}
											} else {
												v104 = v101;
												break 'b26;
											}
										}
										v105 = bic_r(v75, v68);
										v106 = v104;
										v107 = and_r(v105, v106);
										v108 = bsl_r(v107, v60, v67);
										v109 = orr_r(v68, v107);
										(v92, v93) = (v109, v108);
										break 'b19;
									}
								} else {
									(v92, v93) = (v68, v67);
									break 'b19;
								}
							}
							v94 = bic_r(v69, v92);
							v97 = bsl_r(v94, and_r(add_r(v43, splat(1u32 as u32)), v27), v43);
							(v79, v80, v81) = (v92, v97, v93);
							break 'b17;
						} else {
							(v79, v80, v81) = (v68, v43, v67);
							break 'b17;
						}
					}
					v82 = bic_r(v55, v79);
					v83 = any(&v82);
					if v83 {
						v137 = v42.wrapping_add(1u32);
						(v41, v42, v43, v44, v45) = (v82, v137, v80, v81, v79);
						continue 'l7;
					} else {
						(v48, v49) = (v79, v81);
						break 'b12;
					}
				} else {
					(v48, v49) = (v45, v44);
					break 'b12;
				}
			} else {
				(v48, v49) = (v45, v44);
				break 'b12;
			}
		}
		v50 = bic_r(v0, v48);
		return bsl_r(v50, splat(4294967295u32 as u32), v49);
	}
}

/// `delta_key_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67520c59e280edd0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wv_xtrace`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67580b7d7670d442(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: u32;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = 0i64;
		v33 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v40 = and_r(a2, splat(255u32 as u32));
		v42 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v44 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v46 = ceq_r(v44, splat(253u32 as u32));
		v47 = and_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = add_r(splat(4u32 as u32), v40);
			v52 = (((v35.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a1), v50)));
			v59 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v47, v56), 1);
			v61 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v59));
			v64 = ldg_u64_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v47, v61), 1);
			v65 = v64;
			(v68, v69) = (v47, v65);
			break 'b3;
		} else {
			(v68, v69) = (v11, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b8: {
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			'b9: {
				v74 = ceq_r(v44, splat(252u32 as u32));
				v75 = and_r(v70, v74);
				v76 = any(&v75);
				if v76 {
					v81 = add_r(splat(4u32 as u32), v40);
					v83 = (((v35.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v87 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v83 as u32), a1), v81)));
					v90 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v75, v87), 1);
					v92 = bsl_w(v75, cat_w(v90, R([vdupq_n_u32(0); 2])), v69);
					v93 = orr_r(v68, v75);
					(v96, v97) = (v93, v92);
					break 'b9;
				} else {
					(v96, v97) = (v68, v69);
					break 'b9;
				}
			}
			v98 = bic_r(v70, v96);
			v99 = any(&v98);
			if v99 {
				'b14: {
					v101 = v35.wrapping_add(324u64);
					v102 = (((v101 as u64)) as *const u32).read_unaligned();
					v106 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v102 as u32), a1), splat(0u32 as u32))));
					v109 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v98, v106), 1);
					v110 = i24ae4739b9d50461(cx, fp.wrapping_add(12800), v98, v37, v109, v40);
					v111 = add_r(v110, splat(4u32 as u32));
					v114 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v111), 1);
					v115 = i99181a855574700e(cx, fp.wrapping_add(12800), v98, v39, v114);
					v116 = add_r(v110, splat(12u32 as u32));
					v118 = add64(splat64(v37 as u64), cat_w(v116, R([vdupq_n_u32(0); 2])));
					v119 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v116), 1);
					v123 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v124 = and_r(v98, v123);
					v125 = bic_r(v98, v123);
					v126 = any(&v124);
					if v126 {
						v130 = i34d4f18d5acc9d2f(cx, fp.wrapping_add(12800), v124, v39, a0.wrapping_add(200u64), v115);
						v133 = v130;
						break 'b14;
					} else {
						v133 = splat(v16 as u32);
						break 'b14;
					}
				}
				'b17: {
					v134 = bsl_r(v125, splat(4294967295u32 as u32), v133);
					v136 = cne_r(v134, splat(4294967295u32 as u32));
					v137 = and_r(v98, v136);
					v138 = any(&v137);
					if v138 {
						v140 = a0.wrapping_add(200u64);
						v141 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v140 as u64) as *const u8, (v141 as u64) as *mut u8, 56);
						v143 = (((v141 as u64)) as *const u64).read_unaligned();
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						v146 = add_r(splat(v145 as u32), v134);
						v150 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v143 as u64))) as *const u32, v146.0[r], v137.0[r]); r += 1; } R(_o) };
						v151 = ie57194e366189d18(cx, fp.wrapping_add(20992), v137, a0, v150);
						v152 = add_r(splat(4u32 as u32), v40);
						v153 = (((v101 as u64)) as *const u32).read_unaligned();
						v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), a1), v152)));
						v160 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v137, v157), 1);
						v161 = i155d2e55ed3cadb3(cx, fp.wrapping_add(12800), v137, v151, v160, v42);
						v162 = bsl_w(v137, v161, v97);
						v163 = orr_r(v96, v137);
						(v166, v167) = (v163, v162);
						break 'b17;
					} else {
						(v166, v167) = (v96, v97);
						break 'b17;
					}
				}
				v168 = bic_r(v98, v166);
				v169 = any(&v168);
				if v169 {
					'b22: {
						v171 = (((v101 as u64)) as *const u32).read_unaligned();
						v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v171 as u32), a1), splat(2u32 as u32))));
						v178 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v168, v175), 1);
						v179 = v178;
						v180 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v168, v116), 1);
						v183 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v180.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
						v184 = v183;
						v185 = and_r(v168, v184);
						v186 = any(&v185);
						if v186 {
							v189 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v185, v116), 1);
							v193 = bsl_r(v185, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v189.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), v183);
							v196 = v193;
							break 'b22;
						} else {
							v196 = v183;
							break 'b22;
						}
					}
					'b25: {
						v197 = v196;
						v198 = and_r(v168, v197);
						v200 = bsl_r(v198, sub_r(R([vdupq_n_u32(0); 2]), v179), v179);
						v201 = add_r(splat(4u32 as u32), v40);
						v202 = (((v101 as u64)) as *const u32).read_unaligned();
						v206 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v202 as u32), a1), v201)));
						v209 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v168, v206), 1);
						v210 = a0.wrapping_add(200u64);
						v211 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(12800), v168, v39, v210, v115);
						v213 = cne_r(and_r(v209, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v216 = and_r(v213, cne_r(v211, splat(4294967295u32 as u32)));
						v217 = and_r(v168, v216);
						v218 = any(&v217);
						if v218 {
							v220 = i0579ea4ff068cab8(cx, fp.wrapping_add(12800), v217, a0, v210, v211, v209, v42);
							v221 = bsl_w(v217, v220, v167);
							v222 = orr_r(v166, v217);
							(v225, v226) = (v222, v221);
							break 'b25;
						} else {
							(v225, v226) = (v166, v167);
							break 'b25;
						}
					}
					v227 = bic_r(v168, v225);
					v228 = any(&v227);
					if v228 {
						'b30: {
							v230 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v227, v116), 1);
							v232 = cne_r(and_r(v230, splat(536870912u32 as u32)), splat(0u32 as u32));
							v236 = and_r(v232, cne_r(and_r(v209, splat(1073741824u32 as u32)), splat(0u32 as u32)));
							v237 = and_r(v227, v236);
							v238 = any(&v237);
							if v238 {
								v241 = add_r(v110, splat(8u32 as u32));
								v244 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v237, v241), 1);
								v246 = ceq_r(v42, sub_r(v244, splat(1u32 as u32)));
								v249 = orr_r(v246, ceq_r(v209, splat(2147483647u32 as u32)));
								v250 = and_r(v237, v249);
								v251 = bsl_w(v250, splat64((0i64 as i64) as u64), v226);
								v252 = orr_r(v225, v250);
								v253 = bic_r(v237, v252);
								v255 = bsl_r(v253, sub_r(R([vdupq_n_u32(0); 2]), v200), v200);
								v257 = bsl_r(v253, and_r(v209, splat(1073741823u32 as u32)), v209);
								(v260, v261, v262, v263) = (v252, v255, v257, v251);
								break 'b30;
							} else {
								(v260, v261, v262, v263) = (v225, v200, v209, v226);
								break 'b30;
							}
						}
						v264 = bic_r(v227, v260);
						v265 = any(&v264);
						if v265 {
							v267 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v264, v116), 1);
							v270 = id382f0521f170d20(cx, fp.wrapping_add(12800), v264, a0, a1, v115, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v267.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), v261);
							v271 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(12800), v264, a0, v39, v115, v270, v262, v42);
							v272 = bsl_w(v264, v271, v263);
							v79 = v272;
							break 'b8;
						} else {
							v79 = v263;
							break 'b8;
						}
					} else {
						v79 = v226;
						break 'b8;
					}
				} else {
					v79 = v167;
					break 'b8;
				}
			} else {
				v79 = v97;
				break 'b8;
			}
		} else {
			v79 = v69;
			break 'b8;
		}
	}
	return v79;
}

/// `cand_id`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i677090088470da1c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = (l64(a0)[first(&v60) & 7] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v60, v67);
									v69 = any(&v68);
									if v69 {
										v72 = (fp as u64).wrapping_add(6912);
										v73 = (fp as u64).wrapping_add(22016);
										if143cf791fb7c414(cx, fp.wrapping_add(13312), v60, a0, v45, v72.wrapping_sub(v73));
										break 'b14;
									} else {
										v77 = (fp as u64).wrapping_add(6912);
										v78 = (fp as u64).wrapping_add(22016);
										ib96f4408062a99c9(cx, fp.wrapping_add(13312), v60, v65, v45, v77.wrapping_sub(v78));
										break 'b14;
									}
								}
								'b17: {
									v83 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = ib43c08829b080cd1(cx, fp.wrapping_add(13312), v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = i3103c55e1a3b05a0(cx, fp.wrapping_add(13312), v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `rr_leaf`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6770cd93c4aa147d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = ica2b692c3d245730(cx, fp.wrapping_add(2048), v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(40u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i80016630e87012a0(cx, fp.wrapping_add(1024), v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67739ee5282c381c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(260u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 2]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(276u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), a2));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67cf34568e8ddb88(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i3e5a1de908f58da4(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(32768), v3, v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v3, a0, v26);
		v29 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v30 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v3, a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(46592);
		i4994edc55f0d4ba8(cx, fp.wrapping_add(32768), v3, v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v36.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v45 = (((v31 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v43 > 1u32)) {
					v57 = v43;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = v41.wrapping_mul(v57);
			v53 = v58;
			break 'b3;
		}
	}
	return v53;
}

/// `rl_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67fa7c3f5b071640(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `seq_line`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i68671b16b68f9373(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>, a4: u64) {
	let mut v2: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(0u32 as u32);
			break 'b9;
		}
	}
	'b12: {
		if v67 {
			v74 = sub_r(splat(v36 as u32), v72);
			v76 = clt_r(splat(4096u32 as u32), v74);
			v77 = bic_r(v2, v76);
			v78 = bsl_r(v77, v74, splat(4096u32 as u32));
			v81 = v78;
			break 'b12;
		} else {
			v81 = splat(v36 as u32);
			break 'b12;
		}
	}
	v82 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v72.0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v88 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), v82), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v89 = fla((fp as u64).wrapping_add(5120), 32);
	v90 = add64(splat64(a4 as u64), v89);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v72, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v81, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v88, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i68759cd4a725e0ce(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v11: R<2>;
	let mut v40: u64;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v150: R<4>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v171: R<2>;
	let mut v173: R<4>;
	let mut v182: R<4>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v287: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v293: bool;
	let mut v289: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v306: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v541: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v324: R<4>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v339: R<4>;
	let mut v340: u64;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v347: u64;
	let mut v348: u64;
	let mut v352: u64;
	let mut v353: u64;
	let mut v374: R<4>;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v390: R<2>;
	let mut v391: u32;
	let mut v392: R<2>;
	let mut v386: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v393: bool;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v525: u32;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v425: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: u32;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v433: R<2>;
	let mut v450: R<4>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<4>;
	let mut v459: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v469: u32;
	let mut v474: R<2>;
	let mut v480: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<4>;
	let mut v522: u32;
	let mut v488: bool;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v490: R<4>;
	let mut v511: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v491: R<4>;
	let mut v498: R<2>;
	let mut v502: R<2>;
	let mut v519: u32;
	v11 = k;
	v40 = 0u64;
	v52 = (l64(a0)[first(&v11) & 7] as u64);
	v54 = eq64(a0, splat64(v52 as u64));
	v55 = bic_r(v11, v54);
	v56 = any(&v55);
	if v56 {
		'b5: {
			v58 = fla((fp as u64).wrapping_add(512), 80);
			if v56 {
				v62 = (fp as u64).wrapping_add(512);
				v63 = (fp as u64).wrapping_add(17920);
				if143cf791fb7c414(cx, fp.wrapping_add(9216), v11, a0, a1, v62.wrapping_sub(v63));
				break 'b5;
			} else {
				v67 = (fp as u64).wrapping_add(512);
				v68 = (fp as u64).wrapping_add(17920);
				ib96f4408062a99c9(cx, fp.wrapping_add(9216), v11, v52, a1, v67.wrapping_sub(v68));
				break 'b5;
			}
		}
		v73 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v75 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v77 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v79 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v81 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v83 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v85 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v87 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v89 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(512), iota(0), 80), &v11, 80);
		sta_u32(add64(a0, splat64(312u64 as u64)), v11, a1);
		sta_u32(add64(a0, splat64(316u64 as u64)), v11, v85);
		v96 = add64(a0, splat64(328u64 as u64));
		sta_u32(v96, v11, v81);
		v98 = add64(a0, splat64(332u64 as u64));
		sta_u32(v98, v11, v83);
		v100 = add64(a0, splat64(320u64 as u64));
		sta_u32(v100, v11, splat(2u32 as u32));
		v102 = ceq_r(v83, v81);
		v103 = v102;
		v104 = bic_r(v11, v103);
		v105 = add64(a0, splat64(304u64 as u64));
		v106 = lda_u32(v105, v104);
		v107 = ceq_r(v106, splat(0u32 as u32));
		v108 = v107;
		v109 = and_r(v104, v108);
		v111 = lda_u32(add64(a0, splat64(360u64 as u64)), v109);
		v115 = orr_r(v102, and_r(v107, ceq_r(v111, splat(4294967295u32 as u32))));
		v116 = and_r(v11, v115);
		v117 = bic_r(v11, v116);
		v118 = any(&v117);
		if v118 {
			'b12: {
				v120 = v89;
				v121 = and_r(v117, v120);
				v122 = any(&v121);
				if v122 {
					v125 = lda_u32(v105, v121);
					v127 = ceq_r(v125, splat(0u32 as u32));
					v128 = and_r(v121, v127);
					v129 = orr_r(v116, v128);
					v130 = bic_r(v121, v129);
					v131 = any(&v130);
					if v131 {
						'b17: {
							v138 = add64(a0, splat64(280u64 as u64));
							v139 = lda_u64(v138, v130);
							v144 = clt_r(and_r((lo::<2, 4>(shr64(v139, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v145 = and_r(v130, v144);
							v146 = bic_r(v130, v144);
							v147 = any(&v145);
							if v147 {
								v150 = lda_u64(v138, v145);
								v158 = lda_u64_o(add64(v73, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v150, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v145);
								v161 = v158;
								break 'b17;
							} else {
								v161 = splat64(v40 as u64);
								break 'b17;
							}
						}
						v162 = bsl_w(v146, splat64(0u64 as u64), v161);
						v164 = eq64(v162, splat64(0u64 as u64));
						v165 = and_r(v130, v164);
						v166 = orr_r(v129, v165);
						v167 = bic_r(v130, v166);
						v168 = any(&v167);
						if v168 {
							v171 = lda_u32(add64(v73, splat64(632u64 as u64)), v167);
							sta_u32(v100, v167, splat(3u32 as u32));
							v173 = add64(a0, splat64(352u64 as u64));
							sta_u64(v173, v167, mul64(shr64(add64(add64(v162, mul64(splat64(4u64 as u64), add64(cat_w(v171, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v182 = ic3179c249ca4ee92(cx, fp.wrapping_add(9216), v167, a0, 0u32);
							v193 = lda_u32_o(add64(v73, add64(v162, mul64(splat64(4u64 as u64), cat_w(and_r((lo::<2, 4>(shr64(mul64(v182, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v171), R([vdupq_n_u32(0); 2]))))), v167);
							sta_u32(v96, v167, v193);
							v196 = lda_u32(add64(v73, splat64(332u64 as u64)), v167);
							sta_u32(v98, v167, v196);
							v198 = orr_r(v166, v167);
							v134 = v198;
							break 'b12;
						} else {
							v134 = v166;
							break 'b12;
						}
					} else {
						v134 = v129;
						break 'b12;
					}
				} else {
					v134 = v116;
					break 'b12;
				}
			}
			v135 = bic_r(v117, v134);
			v136 = any(&v135);
			if v136 {
				'b22: {
					v201 = lda_u32(v105, v135);
					v202 = cne_r(v201, splat(0u32 as u32));
					v203 = v202;
					v204 = and_r(v135, v203);
					v205 = any(&v204);
					if v205 {
						v208 = i32812b5153a36989(cx, fp.wrapping_add(9216), v204, a0, a1);
						v210 = bsl_r(v204, ceq_r(v208, R([vdupq_n_u32(0); 2])), v202);
						v213 = v210;
						break 'b22;
					} else {
						v213 = v202;
						break 'b22;
					}
				}
				'b25: {
					v214 = v213;
					v215 = and_r(v135, v214);
					v216 = any(&v215);
					if v216 {
						v218 = lda_u32(v96, v215);
						sta_u32(v98, v215, v218);
						v220 = orr_r(v134, v215);
						v223 = v220;
						break 'b25;
					} else {
						v223 = v134;
						break 'b25;
					}
				}
				v224 = bic_r(v135, v223);
				v225 = any(&v224);
				if v225 {
					v227 = i859278c18a2d1f7b(cx, fp.wrapping_add(9216), v224, a0, v58);
					v228 = v227;
					v229 = and_r(v224, v228);
					v230 = orr_r(v223, v229);
					v231 = bic_r(v224, v230);
					v232 = any(&v231);
					if v232 {
						v235 = lda_u32(v105, v231);
						v237 = ceq_r(v235, splat(0u32 as u32));
						v238 = and_r(v231, v237);
						v239 = orr_r(v230, v238);
						v240 = bic_r(v231, v239);
						v241 = any(&v240);
						if v241 {
							(v246, v247) = (v240, splat(0u32 as u32));
							'l32: loop {
								'b37: {
									v248 = any(&v246);
									if v248 {
										'b38: {
											v250 = lda_u32(v105, v246);
											v251 = clt_r(v247, v250);
											v253 = and_r(v251, clt_r(v247, v87));
											v254 = v253;
											v255 = and_r(v246, v254);
											v256 = any(&v255);
											if v256 {
												v261 = lda_u8(add64(v75, cat_w(v247, R([vdupq_n_u32(0); 2]))), v255);
												v262 = v261;
												v264 = lda_u64(add64(a0, splat64(280u64 as u64)), v255);
												v271 = bsl_r(v255, ceq_r(v262, and_r((lo::<2, 4>(shrv64(v264, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v247), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v253);
												v274 = v271;
												break 'b38;
											} else {
												v274 = v253;
												break 'b38;
											}
										}
										v275 = v274;
										v276 = and_r(v246, v275);
										v277 = any(&v276);
										if v277 {
											v280 = bsl_r(v276, add_r(v247, splat(1u32 as u32)), v247);
											v281 = bic_r(v276, v239);
											(v246, v247) = (v281, v280);
											continue 'l32;
										} else {
											(v284, v285, v286) = (v240, 0u32, v239);
											break 'b37;
										}
									} else {
										(v284, v285, v286) = (v240, 0u32, v239);
										break 'b37;
									}
								}
								'l37: loop {
									'b45: {
										v287 = any(&v284);
										if v287 {
											'b46: {
												v293 = (v285 < 2u32);
												if v293 {
													v296 = lda_u32(v105, v284);
													v298 = bsl_r(v284, clt_r(v247, v296), splat(if v293 { u32::MAX } else { 0 }));
													v301 = v298;
													break 'b46;
												} else {
													v301 = splat(if v293 { u32::MAX } else { 0 });
													break 'b46;
												}
											}
											v302 = v301;
											v303 = and_r(v284, v302);
											v304 = any(&v303);
											if v304 {
												'b56: {
													v306 = (v285 == 1u32);
													if v306 {
														v309 = lda_u32(v105, v303);
														v311 = bsl_r(v303, ceq_r(v309, splat(1u32 as u32)), splat(if v306 { u32::MAX } else { 0 }));
														v314 = v311;
														break 'b56;
													} else {
														v314 = splat(if v306 { u32::MAX } else { 0 });
														break 'b56;
													}
												}
												'b66: {
													v316 = and_r(v314, ne64(v77, splat64(0u64 as u64)));
													v319 = and_r(v316, cne_r(v79, splat(2u32 as u32)));
													v320 = and_r(v303, v319);
													v321 = any(&v320);
													if v321 {
														v324 = lda_u64(add64(a0, splat64(280u64 as u64)), v320);
														v328 = i2859f4fe16c9440d(cx, fp.wrapping_add(9216), v320, v77, and_r((lo::<2, 4>(shr64(v324, (0u64 as u32) % 64))), splat(15u32 as u32)));
														v330 = ne64(v328, splat64(0u64 as u64));
														v331 = and_r(v320, v330);
														v332 = any(&v331);
														if v332 {
															'b71: {
																v339 = ic3179c249ca4ee92(cx, fp.wrapping_add(9216), v331, a0, 0u32);
																v340 = (l64(v328)[first(&v331) & 7] as u64);
																v342 = eq64(v328, splat64(v340 as u64));
																v343 = bic_r(v331, v342);
																v344 = any(&v343);
																if v344 {
																	v347 = (fp as u64).wrapping_add(6400);
																	v348 = (fp as u64).wrapping_add(10752);
																	i8d2097e4edf05787(cx, fp.wrapping_add(9216), v331, v328, v339, v347.wrapping_sub(v348));
																	break 'b71;
																} else {
																	v352 = (fp as u64).wrapping_add(6400);
																	v353 = (fp as u64).wrapping_add(10752);
																	i59b21a549ecfa912(cx, fp.wrapping_add(9216), v331, v340, v339, v352.wrapping_sub(v353));
																	break 'b71;
																}
															}
															sta_u32(v100, v331, splat(5u32 as u32));
															v358 = add64(a0, splat64(340u64 as u64));
															v360 = add64(v328, splat64(136u64 as u64));
															v362 = sub64(v360, v77);
															sta_u32(v358, v331, (lo::<2, 4>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))));
															v366 = fla((fp as u64).wrapping_add(6400), 8);
															v367 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															sta_u32(v96, v331, v367);
															v369 = fla((fp as u64).wrapping_add(6404), 8);
															v370 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															sta_u32(v98, v331, v370);
															v372 = orr_r(v286, v331);
															v335 = v372;
															break 'b66;
														} else {
															v335 = v286;
															break 'b66;
														}
													} else {
														v335 = v286;
														break 'b66;
													}
												}
												'b73: {
													v336 = bic_r(v303, v335);
													v337 = any(&v336);
													if v337 {
														v374 = fla((fp as u64).wrapping_add(9216), 80);
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v336, 80);
														v376 = fla((fp as u64).wrapping_add(9280), 80);
														v377 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v378 = v377;
														v379 = bic_r(v336, v378);
														v380 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v382 = lda_u32(add64(v380, splat64(36u64 as u64)), v379);
														v383 = bsl_r(v379, v382, splat(0u32 as u32));
														(v390, v391, v392) = (v336, 0u32, v335);
														'l72: loop {
															v393 = any(&v390);
															if v393 {
																v396 = clt_r(splat(v391 as u32), v383);
																v397 = and_r(v390, v396);
																v398 = any(&v397);
																if v398 {
																	'b82: {
																		v401 = ic20a5ce629f1123d(cx, fp.wrapping_add(9216), v397, v58, v391);
																		v403 = lda_u32(add64(v401, splat64(0u64 as u64)), v397);
																		v405 = lda_u32(add64(v401, splat64(4u64 as u64)), v397);
																		v406 = (v285 == 0u32);
																		if v406 {
																			v409 = ceq_r(v405, splat(2u32 as u32));
																			v410 = v409;
																			v411 = and_r(v397, v410);
																			v412 = lda_u32(v105, v411);
																			v415 = and_r(and_r(v409, cge_r(v403, v412)), splat(1));
																			v425 = v415;
																			break 'b82;
																		} else {
																			v417 = ceq_r(v405, splat(0u32 as u32));
																			v418 = v417;
																			v419 = and_r(v397, v418);
																			v420 = lda_u32(v105, v419);
																			v423 = and_r(and_r(v417, ceq_r(v403, v420)), splat(1));
																			v425 = v423;
																			break 'b82;
																		}
																	}
																	v426 = cne_r(v425, R([vdupq_n_u32(0); 2]));
																	(v428, v429, v430) = (v397, 0u32, v426);
																	'l83: loop {
																		'b88: {
																			v431 = any(&v428);
																			if v431 {
																				v442 = lda_u32(v105, v428);
																				v445 = and_r(clt_r(splat(v429 as u32), v442), v430);
																				v446 = and_r(v428, v445);
																				v447 = any(&v446);
																				if v447 {
																					v450 = add64(v401, splat64(8u64 as u64));
																					v454 = lda_u16(add64(v450, splat64(((2u32.wrapping_mul(v429) as u64)) as u64)), v446);
																					v455 = v454;
																					v457 = lda_u64(add64(a0, splat64(280u64 as u64)), v446);
																					v459 = (4u32.wrapping_mul(v429) as u64);
																					v464 = bsl_r(v446, ceq_r(v455, and_r((lo::<2, 4>(shr64(v457, (v459 as u32) % 64))), splat(15u32 as u32))), v430);
																					v465 = bic_r(v446, v392);
																					v466 = any(&v465);
																					if v466 {
																						v469 = v429.wrapping_add(1u32);
																						(v428, v429, v430) = (v465, v469, v464);
																						continue 'l83;
																					} else {
																						v433 = v464;
																						break 'b88;
																					}
																				} else {
																					v433 = v430;
																					break 'b88;
																				}
																			} else {
																				v433 = v430;
																				break 'b88;
																			}
																		}
																		'b95: {
																			v434 = bic_r(v397, v392);
																			v436 = ceq_r(v433, R([vdupq_n_u32(0); 2]));
																			v437 = and_r(v434, v436);
																			v438 = bic_r(v434, v437);
																			v439 = bic_r(v438, v392);
																			v440 = any(&v439);
																			if v440 {
																				if v406 {
																					sta_u32(v100, v439, splat(4u32 as u32));
																					i91be61d1a2d98da3(cx, fp.wrapping_add(9216), v439, a0, v401);
																					v480 = orr_r(v392, v439);
																					v474 = v480;
																					break 'b95;
																				} else {
																					if v440 {
																						(v485, v486, v487) = (v439, 0u32, splat64(2611923443488327891u64 as u64));
																						'l100: loop {
																							'b105: {
																								v488 = any(&v485);
																								if v488 {
																									v504 = lda_u32(v105, v485);
																									v506 = clt_r(splat(v486 as u32), v504);
																									v507 = and_r(v485, v506);
																									v508 = any(&v507);
																									if v508 {
																										v511 = ic3179c249ca4ee92(cx, fp.wrapping_add(9216), v507, a0, v486);
																										v513 = i39677bf322b423d6(cx, fp.wrapping_add(9216), v507, v73, 0u32, v487, v511);
																										v514 = bsl_w(v507, v513, v487);
																										v515 = bic_r(v507, v392);
																										v516 = any(&v515);
																										if v516 {
																											v519 = v486.wrapping_add(1u32);
																											(v485, v486, v487) = (v515, v519, v514);
																											continue 'l100;
																										} else {
																											v490 = v514;
																											break 'b105;
																										}
																									} else {
																										v490 = v487;
																										break 'b105;
																									}
																								} else {
																									v490 = v487;
																									break 'b105;
																								}
																							}
																							v491 = i9e3177730ae5fc3d(cx, fp.wrapping_add(9216), v439, v73, 0u32, v391, v490);
																							sta_u32(v100, v439, splat(1u32 as u32));
																							sta_u32(add64(a0, splat64(324u64 as u64)), v439, splat(v391 as u32));
																							sta_u32(v96, v439, (lo::<2, 4>(shr64(v491, (32u64 as u32) % 64))));
																							v498 = lda_u32(v96, v439);
																							sta_u32(v98, v439, add_r(v498, (lo::<2, 4>(v491))));
																							v502 = orr_r(v392, v439);
																							v474 = v502;
																							break 'b95;
																						}
																					} else {
																						v474 = v392;
																						break 'b95;
																					}
																				}
																			} else {
																				v474 = v392;
																				break 'b95;
																			}
																		}
																		v475 = bic_r(v397, v474);
																		v476 = any(&v475);
																		if v476 {
																			v522 = v391.wrapping_add(1u32);
																			(v390, v391, v392) = (v475, v522, v474);
																			continue 'l72;
																		} else {
																			v386 = v474;
																			break 'b73;
																		}
																	}
																} else {
																	v386 = v392;
																	break 'b73;
																}
															} else {
																v386 = v392;
																break 'b73;
															}
														}
													} else {
														v386 = v335;
														break 'b73;
													}
												}
												v387 = bic_r(v303, v386);
												v388 = any(&v387);
												if v388 {
													v525 = v285.wrapping_add(1u32);
													(v284, v285, v286) = (v387, v525, v386);
													continue 'l37;
												} else {
													v289 = v386;
													break 'b45;
												}
											} else {
												v289 = v286;
												break 'b45;
											}
										} else {
											v289 = v286;
											break 'b45;
										}
									}
									v290 = bic_r(v240, v289);
									v291 = any(&v290);
									if v291 {
										v529 = ceq_r(v247, splat(0u32 as u32));
										v530 = and_r(v290, v529);
										v531 = orr_r(v289, v530);
										v532 = bic_r(v290, v531);
										v533 = any(&v532);
										if v533 {
											(v538, v539, v540) = (v532, v81, v83);
											'l55: loop {
												'b63: {
													v541 = any(&v538);
													if v541 {
														v549 = clt_r(v539, v540);
														v550 = and_r(v538, v549);
														v551 = any(&v550);
														if v551 {
															v556 = add_r(v539, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v540, v539).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															v557 = iee65db1a46ac68c0(cx, fp.wrapping_add(9216), v550, a0, v58, v556, v247);
															v559 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v557.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
															v560 = and_r(v550, v559);
															v561 = bic_r(v550, v559);
															v563 = bsl_r(v560, add_r(v556, splat(1u32 as u32)), v539);
															v564 = bsl_r(v561, v556, v540);
															v565 = bic_r(v550, v531);
															(v538, v539, v540) = (v565, v563, v564);
															continue 'l55;
														} else {
															break 'b63;
														}
													} else {
														break 'b63;
													}
												}
												sta_u32(v100, v532, splat(0u32 as u32));
												sta_u32(add64(a0, splat64(336u64 as u64)), v532, v247);
												sta_u32(v96, v532, v539);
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
	} else {
		i197579b3c2668f60(cx, fp.wrapping_add(0), v11, v52, a1);
		return ;
	}
}

/// `enc_slope`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i68a7ca5cbf5abb31(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	'b3: {
		v6 = k;
		v16 = clt_r(a2, splat(2u32 as u32));
		v17 = and_r(v6, v16);
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla((fp as u64).wrapping_add(7424), 16);
			stj_u64(v18, a1, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			v24 = fla((fp as u64).wrapping_add(7432), 16);
			stj_u64(v18, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(8192), 16);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v29 = fla((fp as u64).wrapping_add(1792), 16);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(7424), &v18, 16);
			stj_u64(v18, a0, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v36 = fla((fp as u64).wrapping_add(2304), 16);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(7424), &v18, 16);
			v38 = fla((fp as u64).wrapping_add(768), 16);
			v39 = (fp as u64).wrapping_add(768);
			v40 = (fp as u64).wrapping_add(8704);
			icf6879d2060c577e(cx, fp.wrapping_add(7168), v18, v29, v36, v39.wrapping_sub(v40));
			v44 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(8u64)) as *const u8, iota(0), 16);
			v45 = lt64s(v44, splat64((0i64 as i64) as u64));
			stj_u64(v18, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v49 = fla((fp as u64).wrapping_add(4096), 16);
			cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(7424), &v18, 16);
			v51 = fla((fp as u64).wrapping_add(3584), 16);
			v52 = (fp as u64).wrapping_add(3584);
			icf6879d2060c577e(cx, fp.wrapping_add(7168), v18, v49, v38, v52.wrapping_sub(v40));
			cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(3584), &v18, 16);
			v56 = fla((fp as u64).wrapping_add(7936), 16);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v18, 16);
			v58 = v45;
			v59 = and_r(v18, v58);
			v60 = bic_r(v18, v58);
			v61 = ld_u64(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
			v62 = ld_u64(((fp as u64).wrapping_add(7936)) as *const u8, iota(0), 16);
			v63 = bsl_w(v60, v62, v61);
			v64 = ld_u64(((fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
			v65 = fla((fp as u64).wrapping_add(7944), 16);
			v66 = ld_u64(((fp as u64).wrapping_add(7944)) as *const u8, iota(0), 16);
			v67 = bsl_w(v60, v66, v64);
			v68 = fla((fp as u64).wrapping_add(9216), 16);
			stj_u64(v18, v63, |j| (((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, v67, |j| (((fp as u64).wrapping_add(9216).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			v73 = fla((fp as u64).wrapping_add(3072), 16);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v18, 16);
			cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(9216), &v18, 16);
			v77 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v79 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v80 = shl64(v77, (16u64 as u32) % 64);
			v81 = shr64(v77, (48u64 as u32) % 64);
			v83 = shl64(({ let w0 = l64(v81); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v85 = orr_r(v83, shr64(v80, (32u64 as u32) % 64));
			v86 = { let w0 = l64(v85); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) };
			v88 = shl64(({ let w0 = l64(v85); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v91 = orr_r(v88, and_r(v80, splat64(((4294967295u32 as u64)) as u64)));
			v92 = shl64(v86, (32u64 as u32) % 64);
			v94 = orr_r(v92, ({ let w0 = l64(v91); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
			v96 = sub64(splat64(0u64 as u64), v94);
			v99 = bsl_w(v18, bsl_w(v60, v94, v96), splat64((0i64 as i64) as u64));
			v102 = v99;
			break 'b3;
		} else {
			v102 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v102;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6931f7c465917fd1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ia8bade4ff0fb73ad(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i13b77bae45dcdda5(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i1a5292f921776f07(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = iabd48ba66a6ed281(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `ch_pv_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i694eafaffccda51e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: u32;
	let mut v33: u32;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v18 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2 as u64)) as *const i64).read_unaligned();
		v21 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v23 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v25 = ceq_r(a3, splat(4294967294u32 as u32));
		v26 = and_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v32 = (((a1.wrapping_add(((v18.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32.count_ones() as u32);
			(v36, v37) = (v26, v33);
			break 'b3;
		} else {
			(v36, v37) = (v6, v9);
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = i2bcb2b7c90218572(cx, fp.wrapping_add(10240), v38, a0, a1, a2, a3);
				v43 = cne_r(v41, splat(4294967295u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add_r(v41, splat(12u32 as u32));
					v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
					v55 = bsl_r(v44, add_r(v53, splat(1u32 as u32)), splat(v37 as u32));
					v56 = orr_r(v36, v44);
					(v59, v60) = (v56, v55);
					break 'b9;
				} else {
					(v59, v60) = (v36, splat(v37 as u32));
					break 'b9;
				}
			}
			v61 = bic_r(v38, v59);
			v62 = any(&v61);
			if v62 {
				v64 = i99e1724416cc1857(cx, fp.wrapping_add(17920), v61, a0, v23, a3, 2u32);
				v65 = i99e1724416cc1857(cx, fp.wrapping_add(17920), v61, a0, v23, a3, 3u32);
				v66 = ie2e81008ed8beac1(cx, fp.wrapping_add(10240), v61, a0, v19, v21, v64, v65);
				v67 = bsl_r(v61, v66, v60);
				v48 = v67;
				break 'b8;
			} else {
				v48 = v60;
				break 'b8;
			}
		} else {
			v48 = splat(v37 as u32);
			break 'b8;
		}
	}
	return v48;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i696fe32af50a70f7(cx: Cx) {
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
	ib361dc8f215ff6e6(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6991dfcbcd4d1bc7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = ib6545e7525839dfd(cx, fp.wrapping_add(1536), v0, a0, v7, v15, a2);
	return v16;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i699ad5f3b49d2364(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v0 = k;
		v5 = i58c52c308f4eb2ec(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			ib96f4408062a99c9(cx, fp.wrapping_add(9728), v8, a0, v5, v12.wrapping_sub(v13));
			v16 = i40ad03bfd7bf2886(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), a1, v5, v11, a2);
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

/// `ranged_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i69a29d1341f43bca(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v69: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v66: u32;
	let mut v72: R<4>;
	let mut v73: u64;
	let mut v74: R<4>;
	let mut v77: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i9d668b5e514190a5(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v69 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i9d668b5e514190a5(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v64 = i9d668b5e514190a5(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v66 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v66 >= 64u32)) {
				v69 = v59;
				break 'b3;
			} else {
				v72 = v59;
				v73 = (v66 as u64);
				v74 = shl64(v72, (v73 as u32) % 64);
				v77 = orr_r(v74, v64);
				v69 = v77;
				break 'b3;
			}
		}
	}
	return v69;
}

/// `wv_xoutputs`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i69c853f735e4f8a0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64, a6: u32) -> R<2> {
	let mut v5: R<2>;
	let mut v14: R<2>;
	let mut v18: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v225: u64;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v160: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v200: bool;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	'b3: {
		v5 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v36 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v5, a3), 1);
		v37 = fla((fp as u64).wrapping_add(11520), 4);
		{ let p = ((fp as u64).wrapping_add(11520)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v5.0[r], v.0[r], o)); } }
		v39 = (a4 == 3u32);
		if v39 {
			v41 = ceq_r(v36, splat(10u32 as u32));
			v44 = v41;
			break 'b3;
		} else {
			v44 = splat(if v39 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = and_r(v5, v45);
		v47 = any(&v46);
		if v47 {
			v49 = i79312a6f84a1b1b1(cx, fp.wrapping_add(12800), v46, a0, a1, a3, a5, a6);
			(v52, v53) = (v46, v49);
			break 'b6;
		} else {
			(v52, v53) = (v14, splat(v18 as u32));
			break 'b6;
		}
	}
	'b11: {
		v54 = bic_r(v5, v52);
		v55 = any(&v54);
		if v55 {
			'b12: {
				v57 = ceq_r(v36, splat(2u32 as u32));
				v58 = v57;
				v59 = and_r(v54, v58);
				v60 = bic_r(v54, v58);
				v61 = any(&v59);
				if v61 {
					v66 = fla((fp as u64).wrapping_add(11264), 4);
					v225 = (fp as u64).wrapping_add(11264);
					v67 = ie592bfa331e83ed0(cx, fp.wrapping_add(12800), v59, splat64(a0 as u64), a1, a3, v225, v37);
					v70 = v67;
					break 'b12;
				} else {
					v70 = splat(v18 as u32);
					break 'b12;
				}
			}
			'b15: {
				v71 = bsl_r(v60, splat(4294967295u32 as u32), v70);
				v73 = cne_r(v71, splat(4294967295u32 as u32));
				v74 = and_r(v54, v73);
				v75 = any(&v74);
				if v75 {
					v77 = i502e3db9362b5b4e(cx, fp.wrapping_add(12800), v74, a0, a1, a3, v71, a5, a6);
					v78 = bsl_r(v74, v77, v53);
					v79 = orr_r(v52, v74);
					(v82, v83) = (v79, v78);
					break 'b15;
				} else {
					(v82, v83) = (v52, v53);
					break 'b15;
				}
			}
			v84 = bic_r(v54, v82);
			v85 = any(&v84);
			if v85 {
				'b20: {
					v89 = orr_r(ceq_r(v36, splat(1u32 as u32)), v57);
					v90 = and_r(v84, v89);
					v91 = any(&v90);
					if v91 {
						v94 = i3134530ece69e3bf(cx, fp.wrapping_add(12800), v90, a0, a1, a3, false, a5, a6);
						v95 = bsl_r(v90, v94, v83);
						v96 = orr_r(v82, v90);
						(v99, v100) = (v96, v95);
						break 'b20;
					} else {
						(v99, v100) = (v82, v83);
						break 'b20;
					}
				}
				v101 = bic_r(v84, v99);
				v102 = any(&v101);
				if v102 {
					'b25: {
						v105 = ceq_r(v36, splat(7u32 as u32));
						v106 = and_r(v101, v105);
						v107 = bic_r(v101, v105);
						v108 = any(&v106);
						if v108 {
							v111 = fla((fp as u64).wrapping_add(11264), 4);
							v112 = i10108af0347c364d(cx, fp.wrapping_add(12800), v106, a0, a1, a2, a3);
							v113 = v112;
							v114 = bic_r(v106, v113);
							{ let v = bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					'b30: {
						v119 = any(&v107);
						if v119 {
							'b31: {
								v121 = ceq_r(v36, splat(4u32 as u32));
								v122 = v121;
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v136 = add_r(a3, splat(12u32 as u32));
									v139 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v123, v136), 1);
									v143 = bsl_r(v123, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v139.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32)), v121);
									v146 = v143;
									break 'b31;
								} else {
									v146 = v121;
									break 'b31;
								}
							}
							'b39: {
								v147 = v146;
								v148 = and_r(v107, v147);
								v149 = bic_r(v107, v147);
								v150 = any(&v148);
								if v150 {
									'b40: {
										v152 = fla((fp as u64).wrapping_add(11264), 4);
										v153 = icc4f9ab6ad86b8f8(cx, fp.wrapping_add(12800), v148, a0, a1, a3, 0u32);
										v154 = ceq_r(v153, R([vdupq_n_u32(0); 2]));
										v155 = v154;
										v156 = and_r(v148, v155);
										v157 = any(&v156);
										if v157 {
											v162 = icc4f9ab6ad86b8f8(cx, fp.wrapping_add(12800), v156, a0, a1, a3, 1u32);
											v164 = bsl_r(v156, ceq_r(v162, R([vdupq_n_u32(0); 2])), v154);
											v167 = v164;
											break 'b40;
										} else {
											v167 = v154;
											break 'b40;
										}
									}
									v168 = v167;
									v169 = bic_r(v148, v168);
									{ let v = bsl_r(v169, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v148, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b39;
								} else {
									break 'b39;
								}
							}
							v160 = any(&v149);
							if v160 {
								'b45: {
									v175 = orr_r(ceq_r(v36, splat(3u32 as u32)), v121);
									v176 = and_r(v149, v175);
									v177 = bic_r(v149, v175);
									v178 = any(&v176);
									if v178 {
										v181 = fla((fp as u64).wrapping_add(11264), 4);
										v182 = i3134530ece69e3bf(cx, fp.wrapping_add(12800), v176, a0, a1, a3, true, 0u64, 0u32);
										v183 = cgt_r(v182, splat(0u32 as u32));
										v184 = add_r(a3, splat(12u32 as u32));
										v187 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v176, v184), 1);
										v191 = and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v187.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
										v194 = cne_r(and_r(v183, splat(1)), v191);
										v195 = bic_r(v176, v194);
										{ let v = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v176, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b45;
									} else {
										break 'b45;
									}
								}
								v200 = any(&v177);
								if v200 {
									v202 = fla((fp as u64).wrapping_add(11264), 4);
									v203 = add_r(a3, splat(12u32 as u32));
									v206 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v177, v203), 1);
									v207 = and_r(v206, splat(255u32 as u32));
									v209 = i50659ddda3f6bcc1(cx, fp.wrapping_add(12800), v177, a0, a1, add_r(a3, splat(32u32 as u32)));
									v211 = i50659ddda3f6bcc1(cx, fp.wrapping_add(12800), v177, a0, a1, add_r(a3, splat(48u32 as u32)));
									v212 = i8d7110a82444ec0f(cx, fp.wrapping_add(12800), v177, v207, v209, v211);
									v213 = v212;
									v214 = bic_r(v177, v213);
									{ let v = bsl_r(v214, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v177, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b30;
								} else {
									break 'b30;
								}
							} else {
								break 'b30;
							}
						} else {
							break 'b30;
						}
					}
					'b36: {
						v127 = fla((fp as u64).wrapping_add(11264), 4);
						v128 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v129 = ceq_r(v128, splat(1u32 as u32));
						v132 = and_r(v129, splat(if ((a5 != 0u64)) { u32::MAX } else { 0 }));
						v133 = and_r(v101, v132);
						v134 = any(&v133);
						if v134 {
							ibb138566dcd314a7(cx, fp.wrapping_add(12800), v133, v33, a1, a5, a6, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
							break 'b36;
						} else {
							break 'b36;
						}
					}
					v222 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v223 = bsl_r(v101, v222, v100);
					v64 = v223;
					break 'b11;
				} else {
					v64 = v100;
					break 'b11;
				}
			} else {
				v64 = v83;
				break 'b11;
			}
		} else {
			v64 = v53;
			break 'b11;
		}
	}
	return v64;
}

/// `perm_span`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i69cb85b2f9f096ba(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v20: i64;
	let mut v24: i64;
	let mut v28: i64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v36: R<4>;
	let mut v40: u32;
	'b5: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = a0.wrapping_add(72u64);
		v10 = i7c69c8e54ea1748c(cx, fp.wrapping_add(2048), v2, v8, a1);
		v11 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v11 as u64) as *mut u8, 0, 8);
		(((v11 as u64)) as *mut u32).write_unaligned(0u32);
		v14 = (fp as u64).wrapping_add(1284);
		(((v14 as u64)) as *mut u32).write_unaligned(0u32);
		v17 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v10 < v17)) {
			v20 = i8dd844cef09aba2d(cx, fp.wrapping_add(2048), v2, v8, v10);
			if ((v20 == a1)) {
				v24 = i8dd844cef09aba2d(cx, fp.wrapping_add(2048), v2, v9, v10);
				(((v11 as u64)) as *mut u32).write_unaligned(((v24 as u32)));
				v28 = i8dd844cef09aba2d(cx, fp.wrapping_add(2048), v2, v9, v10.wrapping_add(1u32));
				(((v14 as u64)) as *mut u32).write_unaligned(((v28 as u32)));
				v31 = (((v14 as u64)) as *const u32).read_unaligned();
				v32 = (((v11 as u64)) as *const u32).read_unaligned();
				if ((v31 < v32)) {
					v40 = (((v11 as u64)) as *const u32).read_unaligned();
					(((v14 as u64)) as *mut u32).write_unaligned(v40);
					break 'b5;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v36 = fla((fp as u64).wrapping_add(1536), 8);
	cpy(at((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), iota(0), 8), [(v11 as u64); 8], &v2, 8);
	return ;
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i69d461dcab807a32(cx: Cx) {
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
	i8b8a8a62a63217bd(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

