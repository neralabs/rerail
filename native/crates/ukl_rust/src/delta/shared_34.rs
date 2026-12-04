//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_put`, called.
pub(super) unsafe fn i49b1a97ee298fae1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i491a0d0520072884(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i49ba35bc940abc84(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7d24269a7e0c0536(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i5827603dd9128f7c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_crows`, called.
pub(super) unsafe fn i49d0be3367254e01(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_enc_inner`, called.
pub(super) unsafe fn i4a22223728fa4b37(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v208: u64;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words2(v54)[first(&v58)] as u32);
				v64 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v119, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					} else {
						ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					} else {
						i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						i71eac554bf0876c4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v119, 352);
						break 'b18;
					} else {
						ie6c9d16879960e3a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v208 as u64); 8], &v119, 352);
						break 'b18;
					}
				}
				i1de0a9e25ee4a23a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		id1c5059ebd99cfd8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_ranks_inner`, called.
pub(super) unsafe fn i4a344962f82e51ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v81: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v240: R<4>;
	let mut v241: bool;
	let mut v244: R<4>;
	let mut v248: u64;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v259: u64;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v292: R<4>;
	let mut v296: u64;
	let mut v299: R<4>;
	let mut v300: u64;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<4>;
	let mut v317: u64;
	let mut v320: R<4>;
	let mut v321: bool;
	let mut v324: R<4>;
	let mut v328: u64;
	let mut v331: R<2>;
	let mut v332: R<4>;
	let mut v335: R<4>;
	let mut v339: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 114176);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words2(v58)[first(&v62)] as u32);
				v68 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v62);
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
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v128, v129, true);
					v131 = fla(cx.fp as u64 + 116736, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 116736), &v123, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v123, 208);
					v134 = fla(cx.fp as u64 + 33280, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20172, 208);
					v139 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v140 = fla(cx.fp as u64 + 35328, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 100352, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v123, 64);
						break 'b12;
					} else {
						ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 100352, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 37632, 104);
					v161 = lda_u32(add64(v75, splat64(12u64 as u64)), v123);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 97280, 64);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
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
						i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 122880, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v123, 104);
						break 'b15;
					} else {
						i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 122880, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v123, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v123, 104);
					v189 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(20u64 as u64)), v123);
					v193 = clt_r(v94, v191);
					v194 = and_r(v123, v193);
					v195 = any(&v194);
					if v195 {
						idb47bedcd41cd29c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v194, v126, v134, v159, v158, v94);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v123, 64);
					v201 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v203 = lda_u32(add64(v201, splat64(0u64 as u64)), v123);
					v205 = clt_r(v94, v203);
					v206 = and_r(v123, v205);
					v207 = any(&v206);
					if v207 {
						v209 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v210 = fla(cx.fp as u64 + 33296, 64);
						v211 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v206, 64);
						v213 = fla(cx.fp as u64 + 99328, 16);
						v214 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u64(v206, v214, |j| (((cx.fp as u64 + 99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v216 = fla(cx.fp as u64 + 99336, 16);
						v217 = fla(cx.fp as u64 + 97304, 64);
						v218 = ld_u32(((cx.fp as u64 + 97304)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v218, |j| (((cx.fp as u64 + 99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v220 = fla(cx.fp as u64 + 99340, 16);
						v221 = fla(cx.fp as u64 + 97324, 64);
						v222 = ld_u32(((cx.fp as u64 + 97324)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v222, |j| (((cx.fp as u64 + 99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v224 = fla(cx.fp as u64 + 99840, 16);
						cpyb((cx.fp as u64 + 99840), (cx.fp as u64 + 99328), &v206, 16);
						v226 = fla(cx.fp as u64 + 44288, 16);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 99840), &v206, 16);
						cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v206, 64);
						v229 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						v231 = lda_u32(add64(v229, splat64(0u64 as u64)), v206);
						v232 = i1b1db187c8a11f70(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v206, v226, v231, v94);
						sta_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v232)), R([vdupq_n_u32(0); 2]))), v206, v94);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v240 = fla(cx.fp as u64 + 44800, 216);
					v241 = any(&v176);
					if v241 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v244 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 44800), (cx.fp as u64 + 112640), &v123, 216);
						break 'b24;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v248 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), [(v248 as u64); 8], &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v251 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
					v252 = fla(cx.fp as u64 + 51712, 216);
					if v241 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v255 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 112640), &v123, 216);
						break 'b27;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v259 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), [(v259 as u64); 8], &v123, 216);
						break 'b27;
					}
				}
				v263 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v264 = add_r(v251, v263);
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v123, 64);
				v266 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v268 = lda_u32(add64(v266, splat64(4u64 as u64)), v123);
				v271 = clt_r(v94, mul_r(v264, v268));
				v272 = and_r(v123, v271);
				v273 = any(&v272);
				if v273 {
					'b32: {
						v275 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v276 = fla(cx.fp as u64 + 37656, 104);
						v277 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v278 = fla(cx.fp as u64 + 67584, 472);
						v279 = (l64(v126)[first(&v272)] as u64);
						v281 = eq64(v126, splat64(v279 as u64));
						v282 = bic_r(v272, v281);
						v283 = (l64(v158)[first(&v272)] as u64);
						v285 = eq64(v158, splat64(v283 as u64));
						v286 = bic_r(v272, v285);
						v287 = orr_r(v282, v286);
						v288 = any(&v287);
						if v288 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126, v158);
							v292 = fla(cx.fp as u64 + 134144, 472);
							cpyb((cx.fp as u64 + 67584), (cx.fp as u64 + 134144), &v272, 472);
							break 'b32;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279, v283);
							v296 = (cx.fp as u64 + 134144);
							cpy(at((cx.fp as u64 + 67584), iota(0), 472), [(v296 as u64); 8], &v272, 472);
							break 'b32;
						}
					}
					'b35: {
						v299 = fla(cx.fp as u64 + 58624, 280);
						v300 = (l64(v159)[first(&v272)] as u64);
						v302 = eq64(v159, splat64(v300 as u64));
						v303 = bic_r(v272, v302);
						v304 = (l64(v278)[first(&v272)] as u64);
						v306 = eq64(v278, splat64(v304 as u64));
						v307 = bic_r(v272, v306);
						v308 = orr_r(v303, v307);
						v309 = orr_r(v308, v286);
						v310 = any(&v309);
						if v310 {
							if702d33cd4920642(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v159, v278, v158);
							v313 = fla(cx.fp as u64 + 124928, 280);
							cpyb((cx.fp as u64 + 58624), (cx.fp as u64 + 124928), &v272, 280);
							break 'b35;
						} else {
							i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v300, v304, v283);
							v317 = (cx.fp as u64 + 124928);
							cpy(at((cx.fp as u64 + 58624), iota(0), 280), [(v317 as u64); 8], &v272, 280);
							break 'b35;
						}
					}
					'b38: {
						v320 = fla(cx.fp as u64 + 82688, 216);
						v321 = any(&v282);
						if v321 {
							i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v324 = fla(cx.fp as u64 + 112640, 216);
							cpyb((cx.fp as u64 + 82688), (cx.fp as u64 + 112640), &v272, 216);
							break 'b38;
						} else {
							i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v328 = (cx.fp as u64 + 112640);
							cpy(at((cx.fp as u64 + 82688), iota(0), 216), [(v328 as u64); 8], &v272, 216);
							break 'b38;
						}
					}
					'b41: {
						v331 = ld_u32(((cx.fp as u64 + 82688)) as *const u8, iota(0), 216);
						v332 = fla(cx.fp as u64 + 89600, 216);
						if v321 {
							i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v335 = fla(cx.fp as u64 + 112640, 216);
							cpyb((cx.fp as u64 + 89600), (cx.fp as u64 + 112640), &v272, 216);
							break 'b41;
						} else {
							i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v339 = (cx.fp as u64 + 112640);
							cpy(at((cx.fp as u64 + 89600), iota(0), 216), [(v339 as u64); 8], &v272, 216);
							break 'b41;
						}
					}
					v343 = ld_u32(((cx.fp as u64 + 89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v344 = add_r(v331, v343);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v272, 64);
					v346 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v348 = lda_u32(add64(v346, splat64(4u64 as u64)), v272);
					v350 = icb97fdade667fe1f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v299, mul_r(v344, v348), v94);
					sta_u32(add64(v275, cat_w(add_r(v277, mul_r(splat(4u32 as u32), v350)), R([vdupq_n_u32(0); 2]))), v272, v94);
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
		if68c4c15305c2737(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_header_inner`, called.
pub(super) unsafe fn i4a38af2eb694f718(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `text_utf8`, called.
pub(super) unsafe fn i4a61d967f8e49447(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_places_items_inner`, called.
pub(super) unsafe fn i4a706d3916a90ab5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ieaed4f8d585bc69c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_sizes`, called.
pub(super) unsafe fn i4a972f98f917e024(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: u64;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: bool;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: i64;
	let mut v94: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: i64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v147: bool;
	let mut v149: u64;
	let mut v159: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v157: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v173: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v191: u64;
	let mut v195: u64;
	let mut v196: u64;
	let mut v197: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v231: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v243: u64;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = (cx.fp as u64 + 3072);
		{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v40 as u64) as *mut u8, 88); }
		v42 = (cx.fp as u64 + 3160);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		(((v42 as u64)) as *mut u8).write_unaligned((v48 as u8));
		v50 = v40.wrapping_add(96u64);
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64 + 24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64 + 24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64 + 24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64 + 24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64 + 24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64 + 24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64 + 24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64 + 24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64 + 24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64 + 24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64 + 26112);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v75 as u64) as *mut u8, 64); }
	v77 = (cx.fp as u64 + 11008);
	{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v77 as u64) as *mut u8, 64); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v50 as u64) as *mut u8, 64); }
	v80 = ((((v42 as u64)) as *const u8).read_unaligned() != 0);
	if v80 {
		v82 = (cx.fp as u64 + 15360);
		{ let f = [(v40 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v82 as u64) as *mut u8, 248); }
		return ;
	} else {
		'b13: {
			v85 = (cx.fp as u64 + 13312);
			v86 = a0.wrapping_add(56u64);
			v87 = (cx.fp as u64 + 13824);
			iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v9, v86, v30);
			v89 = (cx.fp as u64 + 25088);
			{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v87 as u64) as *mut u8, 16); }
			{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v85 as u64) as *mut u8, 16); }
			v92 = (v31 as i64);
			v94 = (v92.wrapping_shr((63i64 as i64) as u32) == v33);
			v95 = (cx.fp as u64 + 3304);
			v96 = (!0u64);
			(((v95 as u64)) as *mut u64).write_unaligned(v96);
			v98 = (cx.fp as u64 + 3248);
			(((v98 as u64)) as *mut u32).write_unaligned(64u32);
			v100 = (cx.fp as u64 + 3256);
			(((v100 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v102 = (cx.fp as u64 + 13320);
			v103 = (((v102 as u64)) as *const i64).read_unaligned();
			if ((v103 == (0i64 as i64))) {
				if v94 {
					v108 = (((v85 as u64)) as *const u64).read_unaligned();
					v109 = (v108.leading_zeros() as u64);
					(((v98 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v109 as u32))));
					v113 = (v26 as u64);
					v114 = (((v98 as u64)) as *const u32).read_unaligned();
					(((v95 as u64)) as *mut u64).write_unaligned(v113.wrapping_mul(((v114 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
					(((v100 as u64)) as *mut i64).write_unaligned(v92);
					break 'b13;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b16: {
			v124 = (cx.fp as u64 + 3232);
			v125 = (v29 as u64);
			v126 = (v27 as u64);
			v128 = (v125.wrapping_sub(v126).leading_zeros() as u64);
			(((v124 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v128 as u32))));
			v132 = (cx.fp as u64 + 3264);
			v133 = (v26 as u64);
			v134 = (((v124 as u64)) as *const u32).read_unaligned();
			(((v132 as u64)) as *mut u64).write_unaligned(v133.wrapping_mul(((v134 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v141 = (cx.fp as u64 + 3236);
			v142 = (v133.leading_zeros() as u64);
			(((v141 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v142 as u32))));
			v146 = (cx.fp as u64 + 3272);
			v147 = (v35 > a1);
			if v147 {
				v149 = v96.checked_div(4u64).unwrap_or(0);
				v159 = v149;
				break 'b16;
			} else {
				v151 = (v35 as u64);
				v152 = (((v124 as u64)) as *const u32).read_unaligned();
				v157 = v151.wrapping_mul(((v152 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v159 = v157;
				break 'b16;
			}
		}
		'b19: {
			(((v146 as u64)) as *mut u64).write_unaligned(v159);
			v161 = (cx.fp as u64 + 3280);
			if v147 {
				v163 = v96.checked_div(4u64).unwrap_or(0);
				v173 = v163;
				break 'b19;
			} else {
				v165 = (v35 as u64);
				v166 = (((v141 as u64)) as *const u32).read_unaligned();
				v171 = v165.wrapping_mul(((v166 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v173 = v171;
				break 'b19;
			}
		}
		'b22: {
			(((v161 as u64)) as *mut u64).write_unaligned(v173);
			v177 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v178 = (cx.fp as u64 + 3240);
			v181 = ((((v37 as u64)).wrapping_sub(v126)).leading_zeros() as u64);
			(((v178 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v181 as u32))));
			v185 = (cx.fp as u64 + 3244);
			v186 = (v39.leading_zeros() as u64);
			(((v185 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v186 as u32)))));
			v191 = (cx.fp as u64 + 3288);
			(((v191 as u64)) as *mut u64).write_unaligned(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v195 = (cx.fp as u64 + 3296);
			v196 = (v177 as u64);
			v197 = (((v178 as u64)) as *const u32).read_unaligned();
			v202 = v196.wrapping_mul(((v197 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v203 = (((v185 as u64)) as *const u32).read_unaligned();
			(((v195 as u64)) as *mut u64).write_unaligned(v202.wrapping_add(v196.wrapping_mul(((v203 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v211 = (((v132 as u64)) as *const u64).read_unaligned();
			v212 = (((v146 as u64)) as *const u64).read_unaligned();
			v213 = (((v161 as u64)) as *const u64).read_unaligned();
			if ((v212.wrapping_add(v213) < v211)) {
				v217 = (((v146 as u64)) as *const u64).read_unaligned();
				v218 = (((v161 as u64)) as *const u64).read_unaligned();
				v219 = v217.wrapping_add(v218);
				v222 = v219;
				break 'b22;
			} else {
				v222 = v211;
				break 'b22;
			}
		}
		'b25: {
			v223 = (((v95 as u64)) as *const u64).read_unaligned();
			if ((v223 < v222)) {
				v226 = (((v95 as u64)) as *const u64).read_unaligned();
				v229 = v226;
				break 'b25;
			} else {
				v229 = v222;
				break 'b25;
			}
		}
		'b28: {
			v230 = (((v191 as u64)) as *const u64).read_unaligned();
			v231 = (((v195 as u64)) as *const u64).read_unaligned();
			if ((v230.wrapping_add(v231) < v229)) {
				v235 = (((v191 as u64)) as *const u64).read_unaligned();
				v236 = (((v195 as u64)) as *const u64).read_unaligned();
				v237 = v235.wrapping_add(v236);
				v240 = v237;
				break 'b28;
			} else {
				v240 = v229;
				break 'b28;
			}
		}
		v241 = (cx.fp as u64 + 3312);
		(((v241 as u64)) as *mut u64).write_unaligned(v240);
		v243 = (cx.fp as u64 + 15360);
		{ let f = [(v40 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v243 as u64) as *mut u8, 248); }
		return ;
	}
}

/// `rr_entry`, called.
pub(super) unsafe fn i4aa7c36e865c152f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i46e7b84bdbbd25cd(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i780b44dd83e59cea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_given`, called.
pub(super) unsafe fn i4aab69d9d391b388(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u64;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = add_r(a2, splat(4u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v36), 1);
		v40 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v29, v39);
		v41 = ceq_r(v40, splat(4294967295u32 as u32));
		v42 = v41;
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			v47 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v54 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v61 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v54).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v63 = bsl_r(v43, cne_r(splat(v61 as u32), v40), v41);
			v66 = v63;
			break 'b3;
		} else {
			v66 = v41;
			break 'b3;
		}
	}
	'b6: {
		v67 = v66;
		v68 = bic_r(v4, v67);
		v69 = any(&v68);
		if v69 {
			v71 = a0.wrapping_add(208u64);
			v73 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v80 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = ifa2e07f377e6328b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, v71, v80);
			v83 = bsl_r(v68, splat(if ((!v81)) { u32::MAX } else { 0 }), v66);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v66;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32))));
			v98 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v89, v95), 1);
			v100 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v100.wrapping_mul(v35).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v109 = ceq_r(v98, splat(4294967295u32 as u32));
			v110 = and_r(v89, v109);
			v111 = orr_r(v88, v110);
			v112 = bic_r(v89, v111);
			v113 = any(&v112);
			if v113 {
				(v120, v121, v122, v123, v124, v125, v126) = (v112, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v111, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v127 = any(&v120);
						if v127 {
							v134 = add_r(a2, splat(8u32 as u32));
							v137 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v120, v134), 1);
							v138 = bsl_r(v120, v137, v122);
							v140 = clt_r(v121, v138);
							v141 = and_r(v120, v140);
							v142 = any(&v141);
							if v142 {
								'b20: {
									v149 = bsl_r(v141, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v121)))), v123);
									v152 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v141, v149), 1);
									v153 = ceq_r(v152, splat(3u32 as u32));
									v154 = v153;
									v155 = and_r(v141, v154);
									v156 = any(&v155);
									if v156 {
										v159 = if6ee29d86f493877(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, v121);
										v160 = add_r(v149, splat(4u32 as u32));
										v163 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v155, v160), 1);
										v166 = if6ee29d86f493877(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v168 = bsl_r(v155, ne64(v159, v166), v153);
										v171 = v168;
										break 'b20;
									} else {
										v171 = v153;
										break 'b20;
									}
								}
								'b25: {
									v172 = v171;
									v173 = and_r(v141, v172);
									v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v124);
									v175 = orr_r(v125, v173);
									v176 = bic_r(v141, v175);
									v177 = any(&v176);
									if v177 {
										'b26: {
											v179 = ceq_r(v152, splat(4u32 as u32));
											v181 = orr_r(v179, ceq_r(v152, splat(5u32 as u32)));
											v182 = v181;
											v183 = and_r(v176, v182);
											v184 = any(&v183);
											if v184 {
												v193 = if6ee29d86f493877(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v183, a0, v29, v40, v98, v107, v121);
												v194 = add_r(v149, splat(8u32 as u32));
												v197 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v194), 1);
												v198 = cat_w(v197, R([vdupq_n_u32(0); 2]));
												v199 = add_r(v149, splat(12u32 as u32));
												v202 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v199), 1);
												v207 = bsl_w(v183, orr_r(v198, shl64(cat_w(v202, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v126);
												v209 = bsl_r(v183, ne64(v193, v207), v181);
												(v212, v213) = (v209, v207);
												break 'b26;
											} else {
												(v212, v213) = (v181, v126);
												break 'b26;
											}
										}
										v214 = v212;
										v215 = and_r(v176, v214);
										v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v174);
										v217 = orr_r(v175, v215);
										(v187, v188, v189) = (v217, v216, v213);
										break 'b25;
									} else {
										(v187, v188, v189) = (v175, v174, v126);
										break 'b25;
									}
								}
								v190 = bic_r(v141, v187);
								v191 = any(&v190);
								if v191 {
									v220 = bsl_r(v190, add_r(v121, splat(1u32 as u32)), v121);
									(v120, v121, v122, v123, v124, v125, v126) = (v190, v220, v138, v149, v188, v187, v189);
									continue 'l12;
								} else {
									(v129, v130) = (v187, v188);
									break 'b17;
								}
							} else {
								(v129, v130) = (v125, v124);
								break 'b17;
							}
						} else {
							(v129, v130) = (v125, v124);
							break 'b17;
						}
					}
					v131 = bic_r(v112, v129);
					v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v130);
					v116 = v132;
					break 'b11;
				}
			} else {
				v116 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v116 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v116;
}

