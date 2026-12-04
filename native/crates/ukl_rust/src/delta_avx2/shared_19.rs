//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2986ef685415d3fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73728);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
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
					v122 = fla(cx.fp as u64 + 19968, 216);
					v123 = fla(cx.fp as u64 + 26880, 216);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v119, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v119, 216);
					v130 = fla(cx.fp as u64 + 33792, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20180, 216);
					v135 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v136 = fla(cx.fp as u64 + 35840, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 38144, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56832, 64);
					cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 41472, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v119, 104);
						break 'b15;
					} else {
						ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v119, 104);
					v185 = fla(cx.fp as u64 + 44800, 360);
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
						i31ff3599f8ba7a49(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v119, 360);
						break 'b18;
					} else {
						i322eb6f509b41e3a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v169, v186, v191, v196);
						v208 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v119, 360);
						break 'b18;
					}
				}
				i46187dfe70932d81(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v119, v185, v154, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2f857b80b499323e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i299d685176ccfa29(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9603f5505e3a50e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29a0aa933edba751(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a3)[first(&v0)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 144);
				v21 = fla(cx.fp as u64 + 12032, 144);
				v22 = any(&v12);
				if v22 {
					i19f38aa96d30bec1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v29 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					i775841d21b379631(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v9, a1, a2);
					v33 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v38 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v39 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v38 as u32));
			v40 = fla(cx.fp as u64 + 7560, 144);
			v41 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
			v42 = v41;
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				v46 = fla(cx.fp as u64 + 7552, 144);
				v47 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
				v48 = fla(cx.fp as u64 + 7532, 144);
				v49 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
				v52 = lda_u32(add64(v39, cat_w(v47, R([vdupq_n_u32(0); 1]))), v43);
				v54 = clt_r(v52, v49);
				v55 = bic_r(v43, v54);
				v57 = bsl_r(v43, bsl_r(v55, splat(0u32 as u32), v49), splat(0u32 as u32));
				v26 = v57;
				break 'b5;
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = ie055c3cc0b50cbf5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29e68df75fe4dce2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v28: i32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v376: bool;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v465: R<1>;
	let mut v466: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v476: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v399: R<1>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: u64;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v522: R<2>;
	let mut v526: R<2>;
	let mut v589: R<2>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v411: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v221: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v537: bool;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v435: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v607: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v564: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v612: R<1>;
	let mut v613: bool;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v628: R<1>;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v692: bool;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v707: R<2>;
	let mut v708: u64;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v716: R<2>;
	let mut v720: R<2>;
	let mut v728: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v742: bool;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v674: R<1>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: u64;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v872: bool;
	let mut v764: R<2>;
	let mut v768: R<2>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: bool;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v779: bool;
	let mut v893: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v784: R<1>;
	let mut v785: R<2>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v906: R<1>;
	let mut v802: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v911: R<1>;
	let mut v913: R<1>;
	let mut v916: R<1>;
	let mut v813: R<2>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v820: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v830: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v840: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: bool;
	let mut v948: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v862: R<1>;
	'b5: {
		v3 = k;
		v12 = 0u32;
		v28 = 0i32;
		v32 = (l64(a0)[first(&v3)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3)] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = iae994616da39d0ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = i516ab9786f41ebfe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v12 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
							v147 = and_r(v136, ceq_r(v144, splat(4294967295u32 as u32)));
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b31: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v156, a0, v144);
										v164 = v161;
										break 'b31;
									} else {
										v164 = splat(v12 as u32);
										break 'b31;
									}
								}
								'b43: {
									v165 = bsl_r(v157, splat(0u32 as u32), v164);
									v166 = lda_u64(v43, v151);
									v167 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v166, v97, v51);
									v168 = lda_u64(v45, v151);
									v170 = lda_u32(add64(v168, v64), v151);
									v173 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v174 = v173;
									v175 = and_r(v151, v174);
									v176 = any(&v175);
									if v176 {
										v178 = lda_u64(v80, v175);
										v179 = lda_u64(v80, v175);
										v180 = lda_u32(v83, v175);
										v182 = lda_u32(add64(v179, splat64(324u64 as u64)), v175);
										v189 = lda_u32(add64(v178, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v182, v180), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v175);
										v192 = bsl_r(v175, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v189.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v173);
										v195 = v192;
										break 'b43;
									} else {
										v195 = v173;
										break 'b43;
									}
								}
								'b56: {
									v196 = fla(cx.fp as u64 + 12288, 368);
									v197 = fla(cx.fp as u64 + 24064, 368);
									v198 = (l64(a0)[first(&v151)] as u64);
									v200 = eq64(a0, splat64(v198 as u64));
									v201 = bic_r(v151, v200);
									v202 = any(&v201);
									if v202 {
										if37cc647a2fd5472(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, a0, a1, v51, v95);
										v205 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v151, 368);
										break 'b56;
									} else {
										iedc581251d5ceedd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v198, a1, v51, v95);
										v209 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v151, 368);
										break 'b56;
									}
								}
								cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v151, 368);
								ie8b2a6866d850d92(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, a0, v196, v51, v167);
								v214 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v196);
								(v216, v217, v218, v219, v220) = (v151, v214, v150, splat(0u32 as u32), v149);
								'l62: loop {
									'b77: {
										v221 = any(&v216);
										if v221 {
											v230 = cne_r(v217, splat(4294967295u32 as u32));
											v231 = and_r(v216, v230);
											v232 = any(&v231);
											if v232 {
												'b94: {
													v235 = and_r(v231, v155);
													v236 = any(&v235);
													if v236 {
														'b102: {
															v239 = cge_r(v217, v165);
															v240 = v239;
															v241 = bic_r(v235, v240);
															v242 = any(&v241);
															if v242 {
																v252 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v241, a0, v144, v217);
																v254 = bsl_r(v241, ceq_r(v252, R([vdupq_n_u32(0); 1])), v239);
																v257 = v254;
																break 'b102;
															} else {
																v257 = v239;
																break 'b102;
															}
														}
														v258 = bsl_r(v235, v257, v136);
														v245 = v258;
														break 'b94;
													} else {
														v245 = v136;
														break 'b94;
													}
												}
												'b113: {
													v246 = v245;
													v247 = and_r(v231, v246);
													v248 = bic_r(v231, v247);
													v249 = bic_r(v248, v218);
													v250 = any(&v249);
													if v250 {
														v260 = i179ddf765776dc62(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v249, a0, a1, v51, v95, v217);
														v262 = ceq_r(v260, R([vdupq_n_u32(0); 1]));
														v263 = and_r(v249, v262);
														v264 = orr_r(v247, v263);
														v265 = bic_r(v249, v264);
														v266 = bic_r(v265, v218);
														v267 = any(&v266);
														if v267 {
															'b129: {
																v276 = cne_r(v167, splat(4294967295u32 as u32));
																v277 = v276;
																v278 = and_r(v266, v277);
																v279 = any(&v278);
																if v279 {
																	v282 = lda_u64(v43, v278);
																	v283 = ib5677be681055cf2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v278, a0, v282, v97, v51, v167, v95, v217, v195);
																	v285 = bsl_r(v278, ceq_r(v283, R([vdupq_n_u32(0); 1])), v276);
																	v288 = v285;
																	break 'b129;
																} else {
																	v288 = v276;
																	break 'b129;
																}
															}
															v289 = v288;
															v290 = and_r(v266, v289);
															v291 = orr_r(v264, v290);
															v292 = bic_r(v266, v291);
															v293 = bic_r(v292, v218);
															v294 = any(&v293);
															if v294 {
																v296 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v293, a0, a1, v217, splat((1i64 as i32) as u32), a3, a4, v219);
																v297 = bsl_r(v293, v296, v219);
																if a2 {
																	v300 = bsl_r(v293, v296, v220);
																	v301 = orr_r(v218, v293);
																	(v270, v271, v272) = (v301, v297, v300);
																	break 'b113;
																} else {
																	(v270, v271, v272) = (v218, v297, v220);
																	break 'b113;
																}
															} else {
																(v270, v271, v272) = (v218, v219, v220);
																break 'b113;
															}
														} else {
															(v270, v271, v272) = (v218, v219, v220);
															break 'b113;
														}
													} else {
														(v270, v271, v272) = (v218, v219, v220);
														break 'b113;
													}
												}
												v273 = bic_r(v231, v270);
												v274 = any(&v273);
												if v274 {
													v304 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v273, v196);
													v305 = bsl_r(v273, v304, v217);
													(v216, v217, v218, v219, v220) = (v273, v305, v270, v271, v272);
													continue 'l62;
												} else {
													(v223, v224, v225) = (v270, v271, v272);
													break 'b77;
												}
											} else {
												(v223, v224, v225) = (v218, v219, v220);
												break 'b77;
											}
										} else {
											(v223, v224, v225) = (v218, v219, v220);
											break 'b77;
										}
									}
									v226 = bic_r(v151, v223);
									v227 = any(&v226);
									if v227 {
										'b105: {
											v309 = cne_r(v167, splat(4294967295u32 as u32));
											v310 = and_r(v226, v309);
											v311 = bic_r(v226, v309);
											v312 = any(&v310);
											if v312 {
												v315 = i516ab9786f41ebfe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v310, a0, a1, v167, a2, a3, a4, v224);
												v318 = v315;
												break 'b105;
											} else {
												v318 = splat(v12 as u32);
												break 'b105;
											}
										}
										v320 = bsl_r(v226, bsl_r(v311, v224, v318), v225);
										v321 = orr_r(v223, v226);
										(v105, v106, v107) = (v321, v320, v224);
										break 'b10;
									} else {
										(v105, v106, v107) = (v223, v225, v224);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v323 = lda_u64(v43, v108);
						v324 = add64(a0, splat64(208u64 as u64));
						v325 = id453c3419d3622a6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v108, v323, v324, v51);
						v327 = cne_r(v325, splat(4294967295u32 as u32));
						v328 = and_r(v108, v327);
						v329 = any(&v328);
						if v329 {
							v332 = fla(cx.fp as u64 + 36864, 48);
							cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v324), &v328, 48);
							v334 = fla(cx.fp as u64 + 36872, 48);
							v335 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
							v340 = lda_u32(add64(v335, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v325)), R([vdupq_n_u32(0); 1]))), v328);
							v341 = i2dddb67b26784a6b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v328, v324, v325);
							v343 = cge_r(v340, v341);
							v344 = and_r(v328, v343);
							v345 = bsl_r(v344, splat(0u32 as u32), v106);
							v346 = orr_r(v105, v344);
							v347 = bic_r(v328, v346);
							v348 = any(&v347);
							if v348 {
								v357 = fla(cx.fp as u64 + 42496, 48);
								cpy(at((cx.fp as u64 + 42496), iota(0), 48), l64(v324), &v347, 48);
								v359 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
								v360 = fla(cx.fp as u64 + 42520, 48);
								v361 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
								v366 = lda_u32(add64(v359, mul64(cat_w(add_r(v361, v325), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v347);
								v367 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v347, a0, v366);
								(v370, v371, v372, v373, v374, v375) = (v347, v340, v346, splat(v28 as u32), v107, v345);
								'l28: loop {
									'b40: {
										v376 = any(&v370);
										if v376 {
											v386 = clt_r(v371, v341);
											v387 = and_r(v370, v386);
											v388 = any(&v387);
											if v388 {
												'b51: {
													v391 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v387, a0);
													v393 = ne64(v391, splat64(0u64 as u64));
													v394 = and_r(v387, v393);
													v395 = any(&v394);
													if v395 {
														{ let a = l64(add64(v391, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v394); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b51;
													} else {
														break 'b51;
													}
												}
												'b65: {
													v402 = i4f4d7e2d0469adf5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v387, a0, a1, v367, v371);
													v404 = ceq_r(v402, R([vdupq_n_u32(0); 1]));
													v405 = and_r(v387, v404);
													v406 = bic_r(v387, v405);
													v407 = bic_r(v406, v372);
													v408 = any(&v407);
													if v408 {
														v411 = lda_u64(add64(v367, splat64(600u64 as u64)), v407);
														v417 = lda_u32(add64(v367, add64(v411, cat_w(mul_r(splat(4u32 as u32), v371), R([vdupq_n_u32(0); 1])))), v407);
														v418 = bsl_r(v407, v417, v373);
														v419 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v407, a0, a1, v371, v418, a3, a4, v374);
														v420 = bsl_r(v407, v419, v374);
														if a2 {
															v430 = bsl_r(v407, v419, v375);
															v431 = orr_r(v372, v407);
															(v423, v424, v425, v426) = (v431, v418, v420, v430);
															break 'b65;
														} else {
															(v423, v424, v425, v426) = (v372, v418, v420, v375);
															break 'b65;
														}
													} else {
														(v423, v424, v425, v426) = (v372, v373, v374, v375);
														break 'b65;
													}
												}
												v427 = bic_r(v387, v423);
												v428 = any(&v427);
												if v428 {
													v435 = bsl_r(v427, add_r(v371, splat(1u32 as u32)), v371);
													(v370, v371, v372, v373, v374, v375) = (v427, v435, v423, v424, v425, v426);
													continue 'l28;
												} else {
													(v378, v379, v380) = (v423, v425, v426);
													break 'b40;
												}
											} else {
												(v378, v379, v380) = (v372, v374, v375);
												break 'b40;
											}
										} else {
											(v378, v379, v380) = (v372, v374, v375);
											break 'b40;
										}
									}
									v381 = bic_r(v347, v378);
									v382 = bsl_r(v381, v379, v380);
									v383 = orr_r(v378, v381);
									(v351, v352, v353) = (v383, v382, v379);
									break 'b25;
								}
							} else {
								(v351, v352, v353) = (v346, v345, v107);
								break 'b25;
							}
						} else {
							(v351, v352, v353) = (v105, v106, v107);
							break 'b25;
						}
					}
					v354 = bic_r(v108, v351);
					v355 = any(&v354);
					if v355 {
						v438 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v324), &v354, 48);
						v440 = fla(cx.fp as u64 + 36896, 48);
						v441 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
						v442 = cle_r(v441, splat(1u32 as u32));
						v443 = v442;
						v444 = bic_r(v354, v443);
						v445 = fla(cx.fp as u64 + 36900, 48);
						v446 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
						v450 = ceq_r(orr_r(v442, ceq_r(v446, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v451 = and_r(v354, v450);
						v452 = bsl_r(v451, splat(0u32 as u32), v352);
						v453 = orr_r(v351, v451);
						v454 = bic_r(v354, v453);
						v455 = any(&v454);
						if v455 {
							'b48: {
								v458 = lda_u64(v43, v454);
								v459 = mul_r(splat(8u32 as u32), v51);
								v465 = lda_u32(add64(v458, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v459, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v454);
								v466 = lda_u64(v43, v454);
								v472 = lda_u32(add64(v466, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v459, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v454);
								v473 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v465);
								v474 = lda_u64(v45, v454);
								v476 = lda_u32(add64(v474, v64), v454);
								v480 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v476.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v481 = bic_r(v454, v480);
								v483 = bsl_r(v481, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v484 = i556a9b718769aad0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0);
								v485 = v483;
								v486 = i6bbcd3f4554da390(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v324, v485, v484);
								v487 = sub_r(R([vdupq_n_u32(0); 1]), v485);
								v488 = i6bbcd3f4554da390(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v324, v487, v484);
								v490 = ceq_r(v472, splat(4294967295u32 as u32));
								v491 = and_r(v454, v490);
								v492 = any(&v491);
								if v492 {
									v495 = ceq_r(v465, splat(4294967295u32 as u32));
									v498 = orr_r(v495, ceq_r(v488, R([vdupq_n_u32(0); 1])));
									v499 = and_r(v491, v498);
									v500 = bsl_r(v499, splat(0u32 as u32), v452);
									v501 = orr_r(v453, v499);
									v502 = bic_r(v491, v501);
									v503 = any(&v502);
									if v503 {
										'b59: {
											v512 = fla(cx.fp as u64 + 12544, 368);
											v513 = fla(cx.fp as u64 + 24320, 368);
											v514 = (l64(a0)[first(&v502)] as u64);
											v516 = eq64(a0, splat64(v514 as u64));
											v517 = bic_r(v502, v516);
											v518 = any(&v517);
											if v518 {
												ica5e9f028ba781f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, a0, v465);
												v522 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v502, 368);
												break 'b59;
											} else {
												ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, v514, v465);
												v526 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v502, 368);
												break 'b59;
											}
										}
										cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v502, 368);
										v530 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, v512);
										(v532, v533, v534, v535, v536) = (v502, v530, v501, v353, v500);
										'l66: loop {
											'b80: {
												v537 = any(&v532);
												if v537 {
													v547 = cne_r(v533, splat(4294967295u32 as u32));
													v548 = and_r(v532, v547);
													v549 = any(&v548);
													if v549 {
														'b97: {
															v552 = i179ddf765776dc62(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v548, a0, a1, v51, v465, v533);
															v553 = ceq_r(v552, R([vdupq_n_u32(0); 1]));
															v554 = v553;
															v555 = bic_r(v548, v554);
															v556 = any(&v555);
															if v556 {
																v559 = i3002d3783d5be1c1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v555, a0, a1, v51, v533, (-1i64 as i32));
																v561 = bsl_r(v555, ceq_r(v559, R([vdupq_n_u32(0); 1])), v553);
																v564 = v561;
																break 'b97;
															} else {
																v564 = v553;
																break 'b97;
															}
														}
														'b116: {
															v565 = v564;
															v566 = and_r(v548, v565);
															v567 = bic_r(v548, v566);
															v568 = bic_r(v567, v534);
															v569 = any(&v568);
															if v569 {
																v571 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v568, a0, a1, v533, v487, a3, a4, v535);
																v572 = bsl_r(v568, v571, v535);
																if a2 {
																	v581 = bsl_r(v568, v571, v536);
																	v582 = orr_r(v534, v568);
																	(v575, v576, v577) = (v582, v572, v581);
																	break 'b116;
																} else {
																	(v575, v576, v577) = (v534, v572, v536);
																	break 'b116;
																}
															} else {
																(v575, v576, v577) = (v534, v535, v536);
																break 'b116;
															}
														}
														v578 = bic_r(v548, v575);
														v579 = any(&v578);
														if v579 {
															v585 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v578, v512);
															v586 = bsl_r(v578, v585, v533);
															(v532, v533, v534, v535, v536) = (v578, v586, v575, v576, v577);
															continue 'l66;
														} else {
															(v539, v540, v541) = (v575, v576, v577);
															break 'b80;
														}
													} else {
														(v539, v540, v541) = (v534, v535, v536);
														break 'b80;
													}
												} else {
													(v539, v540, v541) = (v534, v535, v536);
													break 'b80;
												}
											}
											v542 = bic_r(v502, v539);
											v543 = bsl_r(v542, v540, v541);
											v544 = orr_r(v539, v542);
											(v506, v507, v508) = (v544, v540, v543);
											break 'b48;
										}
									} else {
										(v506, v507, v508) = (v501, v353, v500);
										break 'b48;
									}
								} else {
									(v506, v507, v508) = (v453, v353, v452);
									break 'b48;
								}
							}
							v509 = bic_r(v454, v506);
							v510 = any(&v509);
							if v510 {
								'b67: {
									v589 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, a0);
									v590 = v486;
									v591 = and_r(v509, v590);
									v592 = bic_r(v509, v590);
									v593 = any(&v591);
									if v593 {
										v596 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v591, a0, v472);
										v599 = v596;
										break 'b67;
									} else {
										v599 = splat(v12 as u32);
										break 'b67;
									}
								}
								v600 = bsl_r(v592, v473, v599);
								(v602, v603, v604, v605, v606) = (v509, v473, v506, v507, v508);
								'l74: loop {
									'b91: {
										v607 = any(&v602);
										if v607 {
											v616 = clt_r(v603, v600);
											v617 = and_r(v602, v616);
											v618 = any(&v617);
											if v618 {
												'b108: {
													v622 = ne64(v589, splat64(0u64 as u64));
													v623 = and_r(v617, v622);
													v624 = any(&v623);
													if v624 {
														{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v623); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b126: {
													v631 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v617, a0, v472, v603);
													v632 = ceq_r(v631, R([vdupq_n_u32(0); 1]));
													v633 = v632;
													v634 = bic_r(v617, v633);
													v635 = any(&v634);
													if v635 {
														v637 = i179ddf765776dc62(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v634, a0, a1, v51, v472, v603);
														v639 = bsl_r(v634, ceq_r(v637, R([vdupq_n_u32(0); 1])), v632);
														v642 = v639;
														break 'b126;
													} else {
														v642 = v632;
														break 'b126;
													}
												}
												'b137: {
													v643 = v642;
													v644 = bic_r(v617, v643);
													v645 = any(&v644);
													if v645 {
														v647 = i3002d3783d5be1c1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v644, a0, a1, v51, v603, (1i64 as i32));
														v649 = bsl_r(v644, ceq_r(v647, R([vdupq_n_u32(0); 1])), v642);
														v652 = v649;
														break 'b137;
													} else {
														v652 = v642;
														break 'b137;
													}
												}
												'b151: {
													v653 = v652;
													v654 = and_r(v617, v653);
													v655 = bic_r(v617, v654);
													v656 = bic_r(v655, v604);
													v657 = any(&v656);
													if v657 {
														v659 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v656, a0, a1, v603, v485, a3, a4, v605);
														v660 = bsl_r(v656, v659, v605);
														if a2 {
															v669 = bsl_r(v656, v659, v606);
															v670 = orr_r(v604, v656);
															(v663, v664, v665) = (v670, v660, v669);
															break 'b151;
														} else {
															(v663, v664, v665) = (v604, v660, v606);
															break 'b151;
														}
													} else {
														(v663, v664, v665) = (v604, v605, v606);
														break 'b151;
													}
												}
												v666 = bic_r(v617, v663);
												v667 = any(&v666);
												if v667 {
													v674 = bsl_r(v666, add_r(v603, splat(1u32 as u32)), v603);
													(v602, v603, v604, v605, v606) = (v666, v674, v663, v664, v665);
													continue 'l74;
												} else {
													(v609, v610, v611) = (v663, v664, v665);
													break 'b91;
												}
											} else {
												(v609, v610, v611) = (v604, v605, v606);
												break 'b91;
											}
										} else {
											(v609, v610, v611) = (v604, v605, v606);
											break 'b91;
										}
									}
									v612 = bic_r(v509, v609);
									v613 = any(&v612);
									if v613 {
										v677 = ceq_r(v465, splat(4294967295u32 as u32));
										v680 = orr_r(v677, ceq_r(v488, R([vdupq_n_u32(0); 1])));
										v681 = and_r(v612, v680);
										v682 = bsl_r(v681, v610, v611);
										v683 = orr_r(v609, v681);
										v684 = bic_r(v612, v683);
										v685 = any(&v684);
										if v685 {
											(v690, v691) = (v684, v472);
											'l119: loop {
												'b134: {
													v692 = any(&v690);
													if v692 {
														v699 = cne_r(v691, splat(4294967295u32 as u32));
														v702 = and_r(v699, cne_r(v691, v465));
														v703 = and_r(v690, v702);
														v704 = any(&v703);
														if v704 {
															'b146: {
																v707 = fla(cx.fp as u64 + 13056, 80);
																v708 = (l64(a0)[first(&v703)] as u64);
																v710 = eq64(a0, splat64(v708 as u64));
																v711 = bic_r(v703, v710);
																v712 = any(&v711);
																if v712 {
																	ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, a0, v691);
																	v716 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v703, 80);
																	break 'b146;
																} else {
																	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, v708, v691);
																	v720 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v703, 80);
																	break 'b146;
																}
															}
															v724 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v725 = bsl_r(v703, v724, v691);
															v726 = bic_r(v703, v683);
															(v690, v691) = (v726, v725);
															continue 'l119;
														} else {
															break 'b134;
														}
													} else {
														break 'b134;
													}
												}
												'b148: {
													v695 = ceq_r(v691, v465);
													v696 = and_r(v684, v695);
													v697 = any(&v696);
													if v697 {
														v728 = bsl_r(v696, v472, v691);
														(v737, v738, v739, v740, v741) = (v696, v728, v683, v610, v682);
														'l147: loop {
															'b160: {
																v742 = any(&v737);
																if v742 {
																	v749 = cne_r(v738, v465);
																	v750 = and_r(v737, v749);
																	v751 = any(&v750);
																	if v751 {
																		'b166: {
																			v754 = fla(cx.fp as u64 + 13056, 80);
																			v755 = fla(cx.fp as u64 + 15616, 80);
																			v756 = (l64(a0)[first(&v750)] as u64);
																			v758 = eq64(a0, splat64(v756 as u64));
																			v759 = bic_r(v750, v758);
																			v760 = any(&v759);
																			if v760 {
																				ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, a0, v738);
																				v764 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v750, 80);
																				break 'b166;
																			} else {
																				i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, v756, v738);
																				v768 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v750, 80);
																				break 'b166;
																			}
																		}
																		cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v750, 80);
																		v772 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, v754);
																		(v774, v775, v776, v777, v778) = (v750, splat(0u32 as u32), v739, v740, v741);
																		'l170: loop {
																			'b178: {
																				v779 = any(&v774);
																				if v779 {
																					v790 = clt_r(v775, v772);
																					v791 = and_r(v774, v790);
																					v792 = any(&v791);
																					if v792 {
																						'b184: {
																							v796 = ne64(v589, splat64(0u64 as u64));
																							v797 = and_r(v791, v796);
																							v798 = any(&v797);
																							if v798 {
																								{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v797); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v805 = i4eeaf5e46843e7bc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v791, a0, v754, v775);
																							v806 = ceq_r(v805, splat(4294967295u32 as u32));
																							v808 = orr_r(v806, cge_r(v805, v473));
																							v809 = v808;
																							v810 = bic_r(v791, v809);
																							v811 = any(&v810);
																							if v811 {
																								v813 = fla(cx.fp as u64 + 13108, 80);
																								v814 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																								v815 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v810, a0, v814, v805);
																								v817 = bsl_r(v810, ceq_r(v815, R([vdupq_n_u32(0); 1])), v808);
																								v820 = v817;
																								break 'b190;
																							} else {
																								v820 = v808;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v821 = v820;
																							v822 = bic_r(v791, v821);
																							v823 = any(&v822);
																							if v823 {
																								v825 = i179ddf765776dc62(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v822, a0, a1, v51, v465, v805);
																								v827 = bsl_r(v822, ceq_r(v825, R([vdupq_n_u32(0); 1])), v820);
																								v830 = v827;
																								break 'b196;
																							} else {
																								v830 = v820;
																								break 'b196;
																							}
																						}
																						'b204: {
																							v831 = v830;
																							v832 = bic_r(v791, v831);
																							v833 = any(&v832);
																							if v833 {
																								v835 = i3002d3783d5be1c1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v832, a0, a1, v51, v805, (-1i64 as i32));
																								v837 = bsl_r(v832, ceq_r(v835, R([vdupq_n_u32(0); 1])), v830);
																								v840 = v837;
																								break 'b204;
																							} else {
																								v840 = v830;
																								break 'b204;
																							}
																						}
																						'b211: {
																							v841 = v840;
																							v842 = and_r(v791, v841);
																							v843 = bic_r(v791, v842);
																							v844 = bic_r(v843, v776);
																							v845 = any(&v844);
																							if v845 {
																								v847 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v844, a0, a1, v805, v487, a3, a4, v777);
																								v848 = bsl_r(v844, v847, v777);
																								if a2 {
																									v857 = bsl_r(v844, v847, v778);
																									v858 = orr_r(v776, v844);
																									(v851, v852, v853) = (v858, v848, v857);
																									break 'b211;
																								} else {
																									(v851, v852, v853) = (v776, v848, v778);
																									break 'b211;
																								}
																							} else {
																								(v851, v852, v853) = (v776, v777, v778);
																								break 'b211;
																							}
																						}
																						v854 = bic_r(v791, v851);
																						v855 = any(&v854);
																						if v855 {
																							v862 = bsl_r(v854, add_r(v775, splat(1u32 as u32)), v775);
																							(v774, v775, v776, v777, v778) = (v854, v862, v851, v852, v853);
																							continue 'l170;
																						} else {
																							(v781, v782, v783) = (v851, v852, v853);
																							break 'b178;
																						}
																					} else {
																						(v781, v782, v783) = (v776, v777, v778);
																						break 'b178;
																					}
																				} else {
																					(v781, v782, v783) = (v776, v777, v778);
																					break 'b178;
																				}
																			}
																			v784 = bic_r(v750, v781);
																			v785 = fla(cx.fp as u64 + 13108, 80);
																			v786 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																			v787 = bsl_r(v784, v786, v738);
																			(v737, v738, v739, v740, v741) = (v784, v787, v781, v782, v783);
																			continue 'l147;
																		}
																	} else {
																		break 'b160;
																	}
																} else {
																	break 'b160;
																}
															}
															v744 = bic_r(v696, v739);
															v745 = bsl_r(v744, v740, v741);
															v746 = orr_r(v739, v744);
															(v731, v732, v733) = (v746, v740, v745);
															break 'b148;
														}
													} else {
														(v731, v732, v733) = (v683, v610, v682);
														break 'b148;
													}
												}
												v734 = bic_r(v684, v731);
												v735 = any(&v734);
												if v735 {
													(v867, v868, v869, v870, v871) = (v734, splat(0u32 as u32), v731, v732, v733);
													'l161: loop {
														'b169: {
															v872 = any(&v867);
															if v872 {
																v881 = clt_r(v868, v473);
																v882 = and_r(v867, v881);
																v883 = any(&v882);
																if v883 {
																	'b175: {
																		v887 = ne64(v589, splat64(0u64 as u64));
																		v888 = and_r(v882, v887);
																		v889 = any(&v888);
																		if v889 {
																			{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v888); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b175;
																		} else {
																			break 'b175;
																		}
																	}
																	'b183: {
																		v896 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v882, a0, v465, v868);
																		v897 = ceq_r(v896, R([vdupq_n_u32(0); 1]));
																		v898 = v897;
																		v899 = bic_r(v882, v898);
																		v900 = any(&v899);
																		if v900 {
																			v902 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v899, a0, v472, v868);
																			v903 = bsl_r(v899, v902, v897);
																			v906 = v903;
																			break 'b183;
																		} else {
																			v906 = v897;
																			break 'b183;
																		}
																	}
																	'b189: {
																		v907 = v906;
																		v908 = bic_r(v882, v907);
																		v909 = any(&v908);
																		if v909 {
																			v911 = i179ddf765776dc62(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v908, a0, a1, v51, v465, v868);
																			v913 = bsl_r(v908, ceq_r(v911, R([vdupq_n_u32(0); 1])), v906);
																			v916 = v913;
																			break 'b189;
																		} else {
																			v916 = v906;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v917 = v916;
																		v918 = bic_r(v882, v917);
																		v919 = any(&v918);
																		if v919 {
																			v921 = i3002d3783d5be1c1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v918, a0, a1, v51, v868, (-1i64 as i32));
																			v923 = bsl_r(v918, ceq_r(v921, R([vdupq_n_u32(0); 1])), v916);
																			v926 = v923;
																			break 'b195;
																		} else {
																			v926 = v916;
																			break 'b195;
																		}
																	}
																	'b203: {
																		v927 = v926;
																		v928 = and_r(v882, v927);
																		v929 = bic_r(v882, v928);
																		v930 = bic_r(v929, v869);
																		v931 = any(&v930);
																		if v931 {
																			v933 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v930, a0, a1, v868, v487, a3, a4, v870);
																			v934 = bsl_r(v930, v933, v870);
																			if a2 {
																				v943 = bsl_r(v930, v933, v871);
																				v944 = orr_r(v869, v930);
																				(v937, v938, v939) = (v944, v934, v943);
																				break 'b203;
																			} else {
																				(v937, v938, v939) = (v869, v934, v871);
																				break 'b203;
																			}
																		} else {
																			(v937, v938, v939) = (v869, v870, v871);
																			break 'b203;
																		}
																	}
																	v940 = bic_r(v882, v937);
																	v941 = any(&v940);
																	if v941 {
																		v948 = bsl_r(v940, add_r(v868, splat(1u32 as u32)), v868);
																		(v867, v868, v869, v870, v871) = (v940, v948, v937, v938, v939);
																		continue 'l161;
																	} else {
																		(v874, v875, v876) = (v937, v938, v939);
																		break 'b169;
																	}
																} else {
																	(v874, v875, v876) = (v869, v870, v871);
																	break 'b169;
																}
															} else {
																(v874, v875, v876) = (v869, v870, v871);
																break 'b169;
															}
														}
														v877 = bic_r(v734, v874);
														v878 = bsl_r(v877, v875, v876);
														v60 = v878;
														break 'b5;
													}
												} else {
													v60 = v733;
													break 'b5;
												}
											}
										} else {
											v60 = v682;
											break 'b5;
										}
									} else {
										v60 = v611;
										break 'b5;
									}
								}
							} else {
								v60 = v508;
								break 'b5;
							}
						} else {
							v60 = v452;
							break 'b5;
						}
					} else {
						v60 = v352;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = ifce5528d383ca9aa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `wv_xany`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a07033bfaa7c7a1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v29 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v22, v28);
			v31 = ceq_r(v29, splat(4294967295u32 as u32));
			v32 = and_r(v3, v31);
			v33 = bic_r(v3, v32);
			v34 = any(&v33);
			if v34 {
				v40 = add64(a0, splat64(192u64 as u64));
				v41 = lda_u64(v40, v33);
				v42 = lda_u64(v40, v33);
				v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
				v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v33);
				v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
				v55 = iae994616da39d0ff(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla(cx.fp as u64 + 9984, 368);
						v65 = fla(cx.fp as u64 + 21760, 368);
						v66 = (l64(a0)[first(&v60)] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							if37cc647a2fd5472(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla(cx.fp as u64 + 69120, 368);
							cpy(at((cx.fp as u64 + 21760), iota(0), 368), at((cx.fp as u64 + 69120), iota(0), 368), &v60, 368);
							break 'b10;
						} else {
							iedc581251d5ceedd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla(cx.fp as u64 + 69120, 368);
							cpy(at((cx.fp as u64 + 21760), iota(0), 368), at((cx.fp as u64 + 69120), iota(0), 368), &v60, 368);
							break 'b10;
						}
					}
					cpy(at((cx.fp as u64 + 9984), iota(0), 368), at((cx.fp as u64 + 21760), iota(0), 368), &v60, 368);
					v82 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i179ddf765776dc62(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v106, v64);
										v111 = bsl_r(v106, v110, v85);
										(v84, v85, v86, v87) = (v106, v111, v104, v105);
										continue 'l11;
									} else {
										(v90, v91) = (v105, v104);
										break 'b16;
									}
								} else {
									(v90, v91) = (v87, v86);
									break 'b16;
								}
							} else {
								(v90, v91) = (v87, v86);
								break 'b16;
							}
						}
						v92 = bic_r(v60, v90);
						v93 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v91);
						v38 = v93;
						break 'b5;
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = ia9df60d3b038a206(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a33f4cee450be9b(cx: Cx) {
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
	i045534ef697d651a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a3941713beab9ea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2acb71619e52580e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae67824c0404af7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = id1c702beecd318b8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9b40124961b2db5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `unheld_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af810abd116747a(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: u32, a5: u32, a6: R<2>, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v19: i32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v87: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v127: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v141: R<2>;
	let mut v142: i32;
	let mut v159: R<1>;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i32;
		v21 = (l64(a0)[first(&v4)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = (l64(a3)[first(&v4)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a6)[first(&v4)] as u64);
		v32 = eq64(a6, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(a1 as u32), a2);
			v39 = ceq_r(v37, R([vdupq_n_u32(0); 1]));
			v40 = and_r(v4, v39);
			v41 = bic_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				v48 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v41, a0, splat(a1 as u32), a2, splat(a5 as u32));
				v50 = lda_u32(add64(a3, splat64(336u64 as u64)), v41);
				v52 = lda_u32(add64(a3, splat64(332u64 as u64)), v41);
				v54 = clt_r(v50, v52);
				v55 = bic_r(v41, v54);
				v56 = bsl_r(v55, v52, v50);
				(v59, v60, v61, v62, v63, v64, v65) = (v41, splat(0u32 as u32), v56, splat(v19 as u32), splat(0u32 as u32), v40, v13);
				'l6: loop {
					'b11: {
						v66 = any(&v59);
						if v66 {
							v72 = clt_r(v60, v61);
							v73 = and_r(v59, v72);
							v74 = any(&v73);
							if v74 {
								'b16: {
									v78 = R(core::array::from_fn(|r| vshlq_u32(add_r(v60, v61).0[r], vdupq_n_s32(-1))));
									v79 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, a3, v78, splat(0u32 as u32));
									v81 = eq64(v79, v48);
									v82 = and_r(v73, v81);
									v83 = any(&v82);
									if v83 {
										v87 = lda_u64(add64(a3, splat64(600u64 as u64)), v82);
										v93 = lda_u32(add64(a3, add64(v87, cat_w(mul_r(splat(4u32 as u32), v78), R([vdupq_n_u32(0); 1])))), v82);
										v94 = bsl_r(v82, v93, v62);
										v96 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v94.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v97 = and_r(v82, v96);
										v98 = bsl_r(v97, splat(0u32 as u32), v63);
										v99 = orr_r(v64, v97);
										v100 = bic_r(v82, v65);
										v101 = bic_r(v100, v99);
										v102 = orr_r(v65, v101);
										(v105, v106, v107, v108) = (v102, v99, v94, v98);
										break 'b16;
									} else {
										(v105, v106, v107, v108) = (v65, v64, v62, v63);
										break 'b16;
									}
								}
								v109 = bic_r(v73, v105);
								v110 = bic_r(v109, v106);
								v112 = lt64s(v79, v48);
								v113 = and_r(v110, v112);
								v114 = bic_r(v110, v112);
								v116 = bsl_r(v113, add_r(v78, splat(1u32 as u32)), v60);
								v117 = bsl_r(v114, v78, v61);
								(v59, v60, v61, v62, v63, v64, v65) = (v110, v116, v117, v107, v108, v106, v105);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v68 = bic_r(v41, v64);
					v69 = any(&v68);
					if v69 {
						'b20: {
							v120 = ne64(a6, splat64(0u64 as u64));
							v121 = and_r(v68, v120);
							v122 = any(&v121);
							if v122 {
								(v129, v130) = (v121, splat(0u32 as u32));
								'l19: loop {
									'b25: {
										v131 = any(&v129);
										if v131 {
											v147 = clt_r(v130, splat(a4 as u32));
											v148 = and_r(v129, v147);
											v149 = any(&v148);
											if v149 {
												v152 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v148, a0, splat(a1 as u32), a2, v130);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v148, a6, a7, v130, v152);
												v154 = bic_r(v148, v64);
												v155 = any(&v154);
												if v155 {
													v159 = bsl_r(v154, add_r(v130, splat(1u32 as u32)), v130);
													(v129, v130) = (v154, v159);
													continue 'l19;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
									v133 = bic_r(v121, v64);
									v134 = ((-1i64 as i32) as u32);
									v136 = lda_u64(add64(a6, splat64(600u64 as u64)), v133);
									v141 = add64(a6, add64(v136, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 1]))));
									v142 = (v134 as i32);
									sta_u32(v141, v133, splat(v142 as u32));
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v133, a6, a7, splat(v142 as u32));
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v127 = bsl_r(v68, splat(1u32 as u32), v63);
						v46 = v127;
						break 'b5;
					} else {
						v46 = v63;
						break 'b5;
					}
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v44 = id8deeb3f366af411(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v21, a1, a2, v25, a4, a5, v30, a7);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `gone_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2afb2b8bf120a45f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: R<1>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = id8deeb3f366af411(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i8968b7c0de36aa5d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b18bd191b75a4ab(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v6: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<1>;
	v6 = k;
	v17 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = v17;
	v22 = lo::<1, 2>(shr64(v20, (56u64 as u32) % 64));
	v24 = orr_r(shl64(v20, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v26, v27, v28) = (v6, v24, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v26);
			if v29 {
				v49 = eq64(and_r(v27, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v50 = and_r(v26, v49);
				v51 = any(&v50);
				if v51 {
					v55 = bsl_w(v50, shl64(v27, (1u64 as u32) % 64), v27);
					v57 = bsl_r(v50, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28) = (v50, v55, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = add_r(v28, splat(1u32 as u32));
		v32 = mul_r(v22, splat(32u32 as u32));
		v34 = clt_r(v31, splat(32u32 as u32));
		v35 = bic_r(v6, v34);
		v38 = sub_r(add_r(v32, bsl_r(v35, splat(32u32 as u32), v31)), splat(1u32 as u32));
		v41 = add64(splat64(v18 as u64), mul64(cat_w(v38, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v42 = (a2 as u32);
		v43 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v38), 4);
		{ let i = words1(v38); stj_u32(v6, add_r(v43, splat(v42 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b314b185e0f81d7(cx: Cx) {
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
	i02c334997e5a643f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

