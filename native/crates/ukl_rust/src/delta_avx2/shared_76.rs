//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_names_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib95deb8ff80eb34a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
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
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v166: R<1>;
	let mut v167: u32;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v198: u32;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v247: R<2>;
	let mut v256: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v271: R<1>;
	let mut v269: R<1>;
	let mut v281: u32;
	let mut v272: R<2>;
	let mut v273: u64;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	v24 = k;
	v54 = 0u32;
	v68 = (l64(a3)[first(&v24)] as u64);
	v70 = eq64(a3, splat64(v68 as u64));
	v71 = bic_r(v24, v70);
	v72 = any(&v71);
	if v72 {
		v74 = (cx.fp as u64 + 7936);
		v75 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v77 = (cx.fp as u64 + 40960);
		{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v75 as u64) as *mut u8, 176); }
		{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v74 as u64) as *mut u8, 176); }
		v80 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
		v82 = ceq_r(v80, splat(4294967295u32 as u32));
		v83 = and_r(v24, v82);
		v84 = bic_r(v24, v83);
		v85 = any(&v84);
		if v85 {
			'b7: {
				v89 = (words1(v80)[first(&v84)] as u32);
				v90 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v84, a5, a3, v89);
				v92 = lda_u32(add64(a3, splat64(12u64 as u64)), v84);
				v97 = bsl_w(v84, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v80, v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = mul64(cat_w(mul_r(v80, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v105 = bsl_w(v84, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v84, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v90), splat(8u32 as u32)), a28);
				v111 = lda_u32(a3, v84);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v84, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v84, v136);
			v138 = orr_r(v83, v137);
			v139 = bic_r(v84, v138);
			v140 = any(&v139);
			if v140 {
				'b13: {
					v143 = lda_u32(add64(v97, splat64(40u64 as u64)), v139);
					v144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v143);
					v146 = lda_u32(add64(v97, splat64(36u64 as u64)), v139);
					v147 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v146);
					v148 = fla(cx.fp as u64 + 20480, 16);
					v150 = lda_u32(add64(v97, splat64(32u64 as u64)), v139);
					v151 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v150);
					v152 = fla(cx.fp as u64 + 24320, 16);
					zro(at((cx.fp as u64 + 24320), iota(0), 16), &v139, 16);
					{ let i = words1(iota(0)); stj_u64(v139, v151, |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v155 = fla(cx.fp as u64 + 24328, 16);
					v157 = lda_u32(add64(v151, splat64(40u64 as u64)), v139);
					{ let i = words1(iota(0)); stj_u32(v139, v157, |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v159 = fla(cx.fp as u64 + 25088, 16);
					cpy(at((cx.fp as u64 + 25088), iota(0), 16), at((cx.fp as u64 + 24320), iota(0), 16), &v139, 16);
					v161 = fla(cx.fp as u64 + 20992, 16);
					cpy(at((cx.fp as u64 + 20992), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v139, 16);
					cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 20992), iota(0), 16), &v139, 16);
					if v140 {
						(v166, v167, v168) = (splat(v54 as u32), 0u32, splat(v54 as u32));
						'l12: loop {
							v169 = fla(cx.fp as u64 + 21760, 24);
							v171 = lda_u32(add64(v147, splat64(332u64 as u64)), v139);
							v172 = bsl_r(v139, v171, v166);
							v174 = add_r(sub_r(v172, splat(24u32 as u32)), splat(v167 as u32));
							v175 = fla(cx.fp as u64 + 22528, 24);
							v176 = (l64(v147)[first(&v139)] as u64);
							i5820270161bbd486(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v176, v174);
							v178 = fla(cx.fp as u64 + 26624, 24);
							cpy(at((cx.fp as u64 + 22528), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v139, 24);
							cpy(at((cx.fp as u64 + 21760), iota(0), 24), at((cx.fp as u64 + 22528), iota(0), 24), &v139, 24);
							v181 = i51a095c0c0dddea5(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v169);
							v182 = ie00859aee109f624(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v169, v181);
							v186 = add64(v144, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v167)) as u64)) as u64));
							v188 = ceq_r(v182, splat(4294967295u32 as u32));
							v189 = and_r(v139, v188);
							v190 = bic_r(v139, v188);
							v192 = bsl_r(v190, v182, bsl_r(v189, splat(0u32 as u32), v168));
							sta_u32(v186, v139, v192);
							if v140 {
								v198 = v167.wrapping_add(1u32);
								if v140 {
									if ((v198 < 24u32)) {
										(v166, v167, v168) = (v172, v198, v192);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				'b21: {
					if v140 {
						(v206, v207, v208) = (0u32, splat(v54 as u32), splat(v54 as u32));
						'l20: loop {
							'b28: {
								if ((v206 != 0u32)) {
									if ((v206 != 111u32)) {
										'b33: {
											v247 = fla(cx.fp as u64 + 22016, 24);
											if ((v206 < 111u32)) {
												v266 = bsl_r(v139, splat(v206.wrapping_sub(1u32) as u32), v207);
												v271 = v266;
												break 'b33;
											} else {
												v269 = bsl_r(v139, splat(v206.wrapping_sub(2u32) as u32), v207);
												v271 = v269;
												break 'b33;
											}
										}
										v272 = fla(cx.fp as u64 + 22784, 24);
										v273 = (l64(v147)[first(&v139)] as u64);
										i5820270161bbd486(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v273, v271);
										v275 = fla(cx.fp as u64 + 26624, 24);
										cpy(at((cx.fp as u64 + 22784), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v139, 24);
										cpy(at((cx.fp as u64 + 22016), iota(0), 24), at((cx.fp as u64 + 22784), iota(0), 24), &v139, 24);
										v278 = i51a095c0c0dddea5(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v247);
										v279 = ie00859aee109f624(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v247, v278);
										(v251, v252) = (v279, v271);
										break 'b28;
									} else {
										(v251, v252) = (splat(4294967295u32 as u32), v207);
										break 'b28;
									}
								} else {
									(v251, v252) = (splat(4294967295u32 as u32), v207);
									break 'b28;
								}
							}
							v256 = add64(v144, splat64(((576u32.wrapping_add(4u32.wrapping_mul(v206)) as u64)) as u64));
							v258 = ceq_r(v251, splat(4294967295u32 as u32));
							v259 = and_r(v139, v258);
							v260 = bic_r(v139, v258);
							v262 = bsl_r(v260, v251, bsl_r(v259, splat(0u32 as u32), v208));
							sta_u32(v256, v139, v262);
							if v140 {
								v281 = v206.wrapping_add(1u32);
								if v140 {
									if ((v281 < 156u32)) {
										(v206, v207, v208) = (v281, v252, v262);
										continue 'l20;
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
					} else {
						break 'b21;
					}
				}
				sta_u32(add64(v144, splat64(452u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(456u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(460u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(464u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(468u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(472u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(476u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(480u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(496u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(500u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(508u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(512u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(520u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(528u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(536u64 as u64)), v139, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2e5834ef29d6fc84(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v68, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9894abc2fc5744a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib8f75fad37fc7e0a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98a20b211bd23a6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98ac33c8c3aa61b(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v7: R<1>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: bool;
	let mut v157: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: i64;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: i64;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: i64;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	v4 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v14 as u64) as *mut u8, 248); }
	v16 = (cx.fp as u64 + 88);
	v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
	if v17 {
		v19 = v14.wrapping_add(96u64);
		v20 = fla(cx.fp as u64 + 12800, 64);
		cpy(at((cx.fp as u64 + 12800), iota(0), 64), [(v19 as u64); 8], &v4, 64);
		return ;
	} else {
		'b5: {
			v23 = fla(cx.fp as u64 + 7936, 64);
			v24 = (cx.fp as u64 + 84);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (((v14 as u64)) as *const i64).read_unaligned();
			v27 = (cx.fp as u64 + 15360);
			(((v27 as u64)) as *mut u32).write_unaligned(0u32);
			v29 = (cx.fp as u64 + 15364);
			(((v29 as u64)) as *mut u32).write_unaligned(0u32);
			v31 = (cx.fp as u64 + 15368);
			(((v31 as u64)) as *mut u32).write_unaligned(0u32);
			v33 = (cx.fp as u64 + 15372);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			v35 = (cx.fp as u64 + 15376);
			(((v35 as u64)) as *mut u32).write_unaligned(v25);
			v37 = (cx.fp as u64 + 15384);
			(((v37 as u64)) as *mut i64).write_unaligned(v26);
			v39 = (cx.fp as u64 + 15392);
			(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v41 = (cx.fp as u64 + 15400);
			(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v43 = (cx.fp as u64 + 15408);
			(((v43 as u64)) as *mut u64).write_unaligned(1u64);
			v45 = (cx.fp as u64 + 15416);
			(((v45 as u64)) as *mut u64).write_unaligned(0u64);
			v47 = (cx.fp as u64 + 17408);
			{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 64); }
			v49 = (cx.fp as u64 + 9984);
			{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 64); }
			cpy(at((cx.fp as u64 + 7936), iota(0), 64), [(v49 as u64); 8], &v4, 64);
			v52 = (cx.fp as u64 + 200);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 208);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v56 = v53.wrapping_add(v55);
			v57 = (cx.fp as u64 + 216);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			v59 = (cx.fp as u64 + 224);
			v60 = (((v59 as u64)) as *const u64).read_unaligned();
			v61 = v58.wrapping_add(v60);
			v62 = (cx.fp as u64 + 192);
			v63 = (((v62 as u64)) as *const u64).read_unaligned();
			if ((v56 < v63)) {
				v68 = v56;
				break 'b5;
			} else {
				v68 = v63;
				break 'b5;
			}
		}
		'b8: {
			v69 = (cx.fp as u64 + 232);
			v70 = (((v69 as u64)) as *const u64).read_unaligned();
			v72 = splat(if ((v70 < v68)) { u32::MAX } else { 0 });
			v73 = and_r(v4, v72);
			v74 = bic_r(v4, v72);
			v75 = (((base_on(&v73, (v69 as u64)) as u64)) as *const u64).read_unaligned();
			v76 = if any(&v74) { v68 } else { v75 };
			v77 = (cx.fp as u64 + 240);
			v78 = (((v77 as u64)) as *const u64).read_unaligned();
			v79 = (v78 == v61);
			if v79 {
				v81 = (((v77 as u64)) as *const u64).read_unaligned();
				v82 = (v81 < v76);
				v85 = v82;
				break 'b8;
			} else {
				v85 = v79;
				break 'b8;
			}
		}
		'b11: {
			v86 = splat(if v85 { u32::MAX } else { 0 });
			v87 = and_r(v4, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words1(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v91 = fla(cx.fp as u64 + 7940, 64);
				v92 = (cx.fp as u64 + 168);
				v93 = (((v92 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v87, splat(v93 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v95 = fla(cx.fp as u64 + 7944, 64);
				v96 = (cx.fp as u64 + 172);
				v97 = (((v96 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v87, splat(v97 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v99 = fla(cx.fp as u64 + 7948, 64);
				v100 = (((v24 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v87, splat(v100.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32) as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v105 = fla(cx.fp as u64 + 7984, 64);
				v106 = (((v57 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v87, splat64(v106 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v108 = fla(cx.fp as u64 + 7992, 64);
				v109 = (((v59 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v87, splat64(v109 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v111 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v87, 64);
				v115 = v87;
				break 'b11;
			} else {
				v115 = v7;
				break 'b11;
			}
		}
		v116 = bic_r(v4, v115);
		v117 = any(&v116);
		if v117 {
			v119 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v119 == v56)) {
				{ let i = words1(iota(0)); stj_u32(v116, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 7940, 64);
				v125 = (cx.fp as u64 + 160);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v116, splat(v126 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 7944, 64);
				v129 = (cx.fp as u64 + 164);
				v130 = (((v129 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v116, splat(v130 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 7948, 64);
				v133 = (cx.fp as u64 + 80);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v116, splat(v134 as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v136 = fla(cx.fp as u64 + 7984, 64);
				v137 = (((v52 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v116, splat64(v137 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v139 = fla(cx.fp as u64 + 7992, 64);
				v140 = (((v54 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v116, splat64(v140 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v116, 64);
				return ;
			} else {
				if v117 {
					'b20: {
						v146 = (((v77 as u64)) as *const u64).read_unaligned();
						v147 = (((v69 as u64)) as *const u64).read_unaligned();
						v148 = (v146 == v147);
						if v148 {
							v151 = (((v69 as u64)) as *const u64).read_unaligned();
							v152 = (((v62 as u64)) as *const u64).read_unaligned();
							v154 = if any(&v116) { ((v151 < v152)) } else { v148 };
							v157 = v154;
							break 'b20;
						} else {
							v157 = v148;
							break 'b20;
						}
					}
					'b23: {
						v158 = splat(if v157 { u32::MAX } else { 0 });
						v159 = and_r(v116, v158);
						v160 = any(&v159);
						if v160 {
							{ let i = words1(iota(0)); stj_u32(v159, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v163 = fla(cx.fp as u64 + 7940, 64);
							v164 = (cx.fp as u64 + 176);
							v165 = (((v164 as u64)) as *const u32).read_unaligned();
							{ let i = words1(iota(0)); stj_u32(v159, splat(v165 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v167 = fla(cx.fp as u64 + 7960, 64);
							v168 = (cx.fp as u64 + 24);
							v169 = (((v168 as u64)) as *const i64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v169 as u64), |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v171 = fla(cx.fp as u64 + 7968, 64);
							v172 = (cx.fp as u64 + 32);
							v173 = (((v172 as u64)) as *const i64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v173 as u64), |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v175 = fla(cx.fp as u64 + 7976, 64);
							v176 = (cx.fp as u64 + 184);
							v177 = (((v176 as u64)) as *const i64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v177 as u64), |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v179 = fla(cx.fp as u64 + 7984, 64);
							v180 = (((v69 as u64)) as *const u64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v180 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v182 = fla(cx.fp as u64 + 12800, 64);
							cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v159, 64);
							v184 = orr_r(v115, v159);
							v187 = v184;
							break 'b23;
						} else {
							v187 = v115;
							break 'b23;
						}
					}
					v188 = bic_r(v116, v187);
					v189 = any(&v188);
					if v189 {
						{ let i = words1(iota(0)); stj_u32(v188, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v192 = fla(cx.fp as u64 + 7940, 64);
						v193 = (cx.fp as u64 + 160);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v188, splat(v194 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v196 = fla(cx.fp as u64 + 7984, 64);
						v197 = (((v62 as u64)) as *const u64).read_unaligned();
						{ let i = words1(iota(0)); stj_u64(v188, splat64(v197 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v199 = fla(cx.fp as u64 + 12800, 64);
						cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v188, 64);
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
}

/// `clif_f17_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9a3c590507591ff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = icc68dd6690a88ec0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9b633d696df100b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v169: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = ceq_r(v36, splat(1u32 as u32));
		v40 = orr_r(v37, ceq_r(v36, splat(2u32 as u32)));
		v41 = and_r(v5, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i4b84d3dc35088b59(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, a0, a2, false, a3, a4);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v5, v47);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v53 = ceq_r(v36, splat(7u32 as u32));
				v54 = and_r(v49, v53);
				v55 = bic_r(v49, v53);
				v56 = any(&v54);
				if v56 {
					v61 = ide006d38ffbd763f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v54, a0, a1, a2);
					v62 = v61;
					v63 = bic_r(v54, v62);
					v64 = bsl_r(v63, splat(0u32 as u32), splat(1u32 as u32));
					v67 = v64;
					break 'b9;
				} else {
					v67 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v68 = any(&v55);
				if v68 {
					'b15: {
						v70 = ceq_r(v36, splat(4u32 as u32));
						v71 = v70;
						v72 = and_r(v55, v71);
						v73 = any(&v72);
						if v73 {
							v84 = add_r(a2, splat(12u32 as u32));
							v87 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v72, v84), 1);
							v91 = bsl_r(v72, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v70);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v70;
							break 'b15;
						}
					}
					'b23: {
						v95 = v94;
						v96 = and_r(v55, v95);
						v97 = bic_r(v55, v95);
						v98 = any(&v96);
						if v98 {
							'b24: {
								v100 = ibdf4d84745c1fd61(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, 0u32);
								v101 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
								v102 = v101;
								v103 = and_r(v96, v102);
								v104 = any(&v103);
								if v104 {
									v110 = ibdf4d84745c1fd61(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v103, a0, a2, 1u32);
									v112 = bsl_r(v103, ceq_r(v110, R([vdupq_n_u32(0); 1])), v101);
									v115 = v112;
									break 'b24;
								} else {
									v115 = v101;
									break 'b24;
								}
							}
							v116 = v115;
							v117 = bic_r(v96, v116);
							v119 = bsl_r(v96, bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)), v67);
							v107 = v119;
							break 'b23;
						} else {
							v107 = v67;
							break 'b23;
						}
					}
					v108 = any(&v97);
					if v108 {
						'b29: {
							v123 = orr_r(ceq_r(v36, splat(3u32 as u32)), v70);
							v124 = and_r(v97, v123);
							v125 = bic_r(v97, v123);
							v126 = any(&v124);
							if v126 {
								v129 = i4b84d3dc35088b59(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v124, a0, a2, true, 0u64, splat(0u32 as u32));
								v130 = cgt_r(v129, splat(0u32 as u32));
								v131 = add_r(a2, splat(12u32 as u32));
								v134 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v124, v131), 1);
								v138 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v141 = cne_r(and_r(v130, splat(1)), v138);
								v142 = bic_r(v124, v141);
								v144 = bsl_r(v124, bsl_r(v142, splat(0u32 as u32), splat(1u32 as u32)), v107);
								v147 = v144;
								break 'b29;
							} else {
								v147 = v107;
								break 'b29;
							}
						}
						v148 = any(&v125);
						if v148 {
							v150 = add_r(a2, splat(12u32 as u32));
							v153 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v125, v150), 1);
							v154 = and_r(v153, splat(255u32 as u32));
							v156 = ib30b85a766872a79(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(32u32 as u32)));
							v158 = ib30b85a766872a79(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(48u32 as u32)));
							v159 = ib3f1a1786111700a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, v154, v156, v158);
							v160 = v159;
							v161 = bic_r(v125, v160);
							v163 = bsl_r(v125, bsl_r(v161, splat(0u32 as u32), splat(1u32 as u32)), v147);
							v76 = v163;
							break 'b14;
						} else {
							v76 = v147;
							break 'b14;
						}
					} else {
						v76 = v107;
						break 'b14;
					}
				} else {
					v76 = v67;
					break 'b14;
				}
			}
			'b20: {
				v77 = ceq_r(v76, splat(1u32 as u32));
				v80 = and_r(v77, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
				v81 = and_r(v49, v80);
				v82 = any(&v81);
				if v82 {
					ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v81, v31, splat(v33 as u32), a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v169 = bsl_r(v49, v76, v48);
			v59 = v169;
			break 'b8;
		} else {
			v59 = v48;
			break 'b8;
		}
	}
	return v59;
}

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9b95322dafbfb0c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = iba1e48498d397e33(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
		ibddfa364046d65cd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9d4f9a4b036c400(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 53760);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 168);
					v128 = fla(cx.fp as u64 + 25344, 168);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i4e9edacd854f850c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v129, v130);
					v132 = fla(cx.fp as u64 + 49664, 168);
					cpy(at((cx.fp as u64 + 25344), iota(0), 168), at((cx.fp as u64 + 49664), iota(0), 168), &v124, 168);
					cpy(at((cx.fp as u64 + 19968), iota(0), 168), at((cx.fp as u64 + 25344), iota(0), 168), &v124, 168);
					v135 = fla(cx.fp as u64 + 30720, 16);
					v137 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 37120, 16);
					zro(at((cx.fp as u64 + 37120), iota(0), 16), &v124, 16);
					{ let i = words1(iota(0)); stj_u64(v124, v138, |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v142 = fla(cx.fp as u64 + 37128, 16);
					v144 = lda_u32(add64(v138, splat64(40u64 as u64)), v124);
					{ let i = words1(iota(0)); stj_u32(v124, v144, |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v146 = fla(cx.fp as u64 + 37888, 16);
					cpy(at((cx.fp as u64 + 37888), iota(0), 16), at((cx.fp as u64 + 37120), iota(0), 16), &v124, 16);
					v148 = fla(cx.fp as u64 + 31232, 16);
					cpy(at((cx.fp as u64 + 31232), iota(0), 16), at((cx.fp as u64 + 37888), iota(0), 16), &v124, 16);
					cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 31232), iota(0), 16), &v124, 16);
					v151 = fla(cx.fp as u64 + 31744, 56);
					v152 = fla(cx.fp as u64 + 33536, 56);
					v153 = (l64(v127)[first(&v124)] as u64);
					v155 = eq64(v127, splat64(v153 as u64));
					v156 = bic_r(v124, v155);
					v157 = any(&v156);
					if v157 {
						i7f5cd23b92146b0a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v127, v95);
						v161 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v124, 56);
						break 'b12;
					} else {
						i62872099032de16a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v153, v95);
						v165 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v124, 56);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 31744), iota(0), 56), at((cx.fp as u64 + 33536), iota(0), 56), &v124, 56);
					v169 = fla(cx.fp as u64 + 31792, 56);
					v170 = cne_r(ld_u8(((cx.fp as u64 + 31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v171 = v170;
					v172 = and_r(v124, v171);
					v173 = any(&v172);
					if v173 {
						v175 = i51a095c0c0dddea5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, v151);
						v176 = ie00859aee109f624(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, v135, v151, v175);
						v177 = bsl_r(v172, v176, splat(0u32 as u32));
						v179 = ceq_r(v177, splat(4294967295u32 as u32));
						v180 = and_r(v172, v179);
						v181 = fla(cx.fp as u64 + 31793, 56);
						v182 = cne_r(ld_u8(((cx.fp as u64 + 31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
						v183 = v182;
						v184 = bic_r(v180, v183);
						v186 = bsl_r(v180, bsl_r(v184, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v177);
						v189 = v186;
						break 'b15;
					} else {
						v189 = splat(0u32 as u32);
						break 'b15;
					}
				}
				'b18: {
					v190 = fla(cx.fp as u64 + 31794, 56);
					v191 = cne_r(ld_u8(((cx.fp as u64 + 31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v192 = v191;
					v193 = and_r(v124, v192);
					v194 = any(&v193);
					if v194 {
						v196 = add64(v151, splat64(24u64 as u64));
						v197 = i51a095c0c0dddea5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v193, v196);
						v198 = ie00859aee109f624(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v193, v135, v196, v197);
						v199 = bsl_r(v193, v198, splat(0u32 as u32));
						v201 = ceq_r(v199, splat(4294967295u32 as u32));
						v202 = and_r(v193, v201);
						v203 = bsl_r(v202, splat(4294967295u32 as u32), v199);
						v206 = v203;
						break 'b18;
					} else {
						v206 = splat(0u32 as u32);
						break 'b18;
					}
				}
				v208 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
				v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v208);
				v211 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v95));
				v212 = cat_w(v211, R([vdupq_n_u32(0); 1]));
				sta_u32(add64(v209, cat_w(v211, R([vdupq_n_u32(0); 1]))), v124, v189);
				sta_u32(add64(v209, add64(v212, splat64(4u64 as u64))), v124, v206);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i4e7432926f7a15ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba0d62aab31416f9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v6 = fla(cx.fp as u64 + 6400, 352);
		v7 = fla(cx.fp as u64 + 17664, 352);
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			ib6b2934aca75b874(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
			v15 = fla(cx.fp as u64 + 57856, 352);
			cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
			break 'b3;
		} else {
			icfc16f0299d08995(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, v8, a1);
			v19 = fla(cx.fp as u64 + 57856, 352);
			cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v23 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `ch_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba16eebb84aad2bc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v85: R<2>;
	v0 = k;
	v12 = fla(cx.fp as u64 + 7680, 208);
	cpy(at((cx.fp as u64 + 7680), iota(0), 208), l64(a0), &v0, 176);
	v14 = fla(cx.fp as u64 + 7856, 208);
	v15 = lda_u64(a1, v0);
	v17 = eq64(v15, splat64(18446744073709551615u64 as u64));
	v18 = bic_r(v0, v17);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v18, (lo::<1, 2>(v15)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7856)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 7860, 208);
	v24 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v26 = eq64(v24, splat64(18446744073709551615u64 as u64));
	v27 = bic_r(v0, v26);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v27, (lo::<1, 2>(v24)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7860)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 7864, 208);
	v33 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v36, (lo::<1, 2>(v33)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7864)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 7868, 208);
	v42 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v44 = eq64(v42, splat64(18446744073709551615u64 as u64));
	v45 = bic_r(v0, v44);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v45, (lo::<1, 2>(v42)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7868)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 7872, 208);
	v51 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v53 = eq64(v51, splat64(18446744073709551615u64 as u64));
	v54 = bic_r(v0, v53);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v54, (lo::<1, 2>(v51)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7872)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7876, 208);
	v60 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v62 = eq64(v60, splat64(18446744073709551615u64 as u64));
	v63 = bic_r(v0, v62);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v63, (lo::<1, 2>(v60)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7876)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 7880, 208);
	v69 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v71 = eq64(v69, splat64(18446744073709551615u64 as u64));
	v72 = bic_r(v0, v71);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v72, (lo::<1, 2>(v69)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7880)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v76 = fla(cx.fp as u64 + 7884, 208);
	v78 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v80 = eq64(v78, splat64(18446744073709551615u64 as u64));
	v81 = bic_r(v0, v80);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v81, (lo::<1, 2>(v78)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7884)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v85 = fla(cx.fp as u64 + 14336, 208);
	cpy(at((cx.fp as u64 + 14336), iota(0), 208), at((cx.fp as u64 + 7680), iota(0), 208), &v0, 208);
	return ;
}

/// `order_fences_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba1e48498d397e33(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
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
					i4951454fd860b3ee(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v29 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					ia35c59efc77474bb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v9, a1, a2);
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
			v44 = fla(cx.fp as u64 + 7536, 144);
			v45 = ld_u32(((cx.fp as u64 + 7536)) as *const u8, iota(0), 144);
			v46 = bsl_r(v43, v45, splat(0u32 as u32));
			v26 = v46;
			break 'b5;
		} else {
			v24 = i0d9fb41b06a8b51c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba71cb574a78f450(cx: Cx) {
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
	i50715c8d8458b692(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa1344f0a7c0024(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v187: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v267: u64;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: u64;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v282: R<2>;
	let mut v286: R<2>;
	let mut v279: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v301: u64;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v313: R<2>;
	let mut v317: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v325: R<2>;
	let mut v326: u64;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: u64;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v339: R<2>;
	let mut v343: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 143360);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 145920, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 145920), iota(0), 208), &v99, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, splat(v119 as u32));
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v124 = (l64(v120)[first(&v99)] as u64);
				v126 = eq64(v120, splat64(v124 as u64));
				v127 = bic_r(v99, v126);
				v128 = any(&v127);
				if v128 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v120, v122);
					v132 = fla(cx.fp as u64 + 129536, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 129536), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v124, v122);
					v136 = fla(cx.fp as u64 + 129536, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 129536), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v99, 64);
				v140 = (((v118 as u64)) as *const u32).read_unaligned();
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, splat(v140 as u32));
				v142 = fla(cx.fp as u64 + 37632, 104);
				v144 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, splat(v144 as u32));
				v146 = fla(cx.fp as u64 + 126464, 64);
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v148 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v150 = lda_u32(add64(v148, splat64(4u64 as u64)), v99);
				v151 = fla(cx.fp as u64 + 40960, 104);
				v152 = (l64(v145)[first(&v99)] as u64);
				v154 = eq64(v145, splat64(v152 as u64));
				v155 = bic_r(v99, v154);
				v156 = (l64(v111)[first(&v99)] as u64);
				v158 = eq64(v111, splat64(v156 as u64));
				v159 = bic_r(v99, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v145, v111, v150);
					v164 = fla(cx.fp as u64 + 152064, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 152064), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v152, v156, v150);
					v168 = fla(cx.fp as u64 + 152064, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 152064), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v99, 104);
				v172 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v173 = fla(cx.fp as u64 + 37656, 104);
				v174 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v175 = fla(cx.fp as u64 + 37660, 104);
				v176 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v178 = lda_u32(add64(v172, splat64(36u64 as u64)), v99);
				v180 = cne_r(v178, splat(0u32 as u32));
				v181 = bic_r(v99, v180);
				v182 = bsl_r(v181, v174, v176);
				v183 = fla(cx.fp as u64 + 20152, 208);
				v184 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v185 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v184);
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v187 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v189 = lda_u32(add64(v187, splat64(4u64 as u64)), v99);
				v192 = clt_r(v80, mul_r(v185, v189));
				v193 = and_r(v99, v192);
				v194 = any(&v193);
				if v194 {
					'b22: {
						v196 = fla(cx.fp as u64 + 44544, 472);
						v197 = (l64(v111)[first(&v193)] as u64);
						v199 = eq64(v111, splat64(v197 as u64));
						v200 = bic_r(v193, v199);
						v201 = (l64(v141)[first(&v193)] as u64);
						v203 = eq64(v141, splat64(v201 as u64));
						v204 = bic_r(v193, v203);
						v205 = orr_r(v200, v204);
						v206 = any(&v205);
						if v206 {
							i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v193, v111, v141);
							v219 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 44544), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v193, 472);
							break 'b22;
						} else {
							i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v193, v197, v201);
							v223 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 44544), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v193, 472);
							break 'b22;
						}
					}
					ibe72a53a8597e7cb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v193, v111, v141, v196, v80);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v210 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v212 = lda_u32(add64(v210, splat64(0u64 as u64)), v99);
				v214 = clt_r(v80, v212);
				v215 = and_r(v99, v214);
				v216 = any(&v215);
				if v216 {
					i53645c0b4fcecd78(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v215, v111, v117, v141, v80);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v231 = fla(cx.fp as u64 + 59648, 216);
				v232 = any(&v159);
				if v232 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v235 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 59648), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b28;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v156);
					v239 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 59648), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b28;
				}
			}
			'b31: {
				v242 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 216);
				v243 = fla(cx.fp as u64 + 66560, 216);
				if v232 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v246 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 66560), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b31;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v156);
					v250 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 66560), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b31;
				}
			}
			'b36: {
				v254 = ld_u32(((cx.fp as u64 + 66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v255 = add_r(v242, v254);
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v257 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v259 = lda_u32(add64(v257, splat64(4u64 as u64)), v99);
				v262 = clt_r(v80, mul_r(v255, v259));
				v263 = and_r(v99, v262);
				v264 = any(&v263);
				if v264 {
					'b37: {
						v266 = fla(cx.fp as u64 + 73472, 472);
						v267 = (l64(v111)[first(&v263)] as u64);
						v269 = eq64(v111, splat64(v267 as u64));
						v270 = bic_r(v263, v269);
						v271 = (l64(v141)[first(&v263)] as u64);
						v273 = eq64(v141, splat64(v271 as u64));
						v274 = bic_r(v263, v273);
						v275 = orr_r(v270, v274);
						v276 = any(&v275);
						if v276 {
							i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v263, v111, v141);
							v282 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 73472), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v263, 472);
							break 'b37;
						} else {
							i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v263, v267, v271);
							v286 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 73472), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v263, 472);
							break 'b37;
						}
					}
					id2b07110d1ea374b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v263, v141, v142, v266, v182, v80);
					break 'b36;
				} else {
					break 'b36;
				}
			}
			'b40: {
				v279 = fla(cx.fp as u64 + 88576, 216);
				if v232 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v292 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 88576), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b40;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v156);
					v296 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 88576), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b40;
				}
			}
			'b43: {
				v299 = ld_u32(((cx.fp as u64 + 88576)) as *const u8, iota(0), 216);
				v300 = fla(cx.fp as u64 + 95488, 472);
				v301 = (l64(v141)[first(&v99)] as u64);
				v303 = eq64(v141, splat64(v301 as u64));
				v304 = bic_r(v99, v303);
				v305 = orr_r(v159, v304);
				v306 = any(&v305);
				if v306 {
					i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111, v141);
					v309 = fla(cx.fp as u64 + 163328, 472);
					cpy(at((cx.fp as u64 + 95488), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v99, 472);
					break 'b43;
				} else {
					i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v156, v301);
					v313 = fla(cx.fp as u64 + 163328, 472);
					cpy(at((cx.fp as u64 + 95488), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v99, 472);
					break 'b43;
				}
			}
			v317 = ld_u32(((cx.fp as u64 + 95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v321 = clt_r(v80, mul_r(v299, add_r(v317, splat(1u32 as u32))));
			v322 = and_r(v99, v321);
			v323 = any(&v322);
			if v323 {
				'b48: {
					v325 = fla(cx.fp as u64 + 110592, 472);
					v326 = (l64(v111)[first(&v322)] as u64);
					v328 = eq64(v111, splat64(v326 as u64));
					v329 = bic_r(v322, v328);
					v330 = (l64(v141)[first(&v322)] as u64);
					v332 = eq64(v141, splat64(v330 as u64));
					v333 = bic_r(v322, v332);
					v334 = orr_r(v329, v333);
					v335 = any(&v334);
					if v335 {
						i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v322, v111, v141);
						v339 = fla(cx.fp as u64 + 163328, 472);
						cpy(at((cx.fp as u64 + 110592), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v322, 472);
						break 'b48;
					} else {
						i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v322, v326, v330);
						v343 = fla(cx.fp as u64 + 163328, 472);
						cpy(at((cx.fp as u64 + 110592), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v322, 472);
						break 'b48;
					}
				}
				ic9b414e5aa5ca8b3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v322, v141, v142, v325, v182, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa50362dc2f0597(cx: Cx) {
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
	i74e1b870ad7c40db(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibad697f3f28e9629(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v187: R<1>;
	let mut v193: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v248: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v304: u64;
	let mut v273: R<1>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	v8 = k;
	v59 = (l64(a3)[first(&v8)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v8, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 48128);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v8, v73);
		v75 = bic_r(v8, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v65, v140);
				v143 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
				v144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v65, v143);
				v146 = lda_u32(add64(v94, splat64(12u64 as u64)), v136);
				v148 = lda_u32(add64(v94, splat64(8u64 as u64)), v136);
				v149 = (words1(v146)[first(&v136)] as u32);
				v150 = (words1(v148)[first(&v136)] as u32);
				v151 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v141, v144, v107, v149, v150);
				v152 = mul_r(splat(8u32 as u32), v107);
				v158 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v136);
				v159 = ceq_r(v151, splat(4294967295u32 as u32));
				v162 = orr_r(v159, ceq_r(v158, splat(268435455u32 as u32)));
				v163 = and_r(v136, v162);
				v164 = orr_r(v135, v163);
				v165 = bic_r(v136, v164);
				v166 = any(&v165);
				if v166 {
					v173 = add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
					v174 = lda_u32(v173, v165);
					v180 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v181 = mul_r(splat(8u32 as u32), v180);
					v187 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v181, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v193 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v199 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v181, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v201 = ceq_r(v174, splat(6u32 as u32));
					v202 = bic_r(v165, v201);
					v203 = bsl_r(v202, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
					v208 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(2u32 as u32), v151), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v165);
					v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v165, v65, v208);
					(v212, v213) = (v165, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v214 = any(&v212);
							if v214 {
								v235 = clt_r(v213, v199);
								v236 = and_r(v212, v235);
								v237 = any(&v236);
								if v237 {
									'b22: {
										v240 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v236, v65, v187, v193, v213);
										v241 = add_r(v213, splat(1u32 as u32));
										v243 = clt_r(v241, v199);
										v244 = and_r(v236, v243);
										v245 = any(&v244);
										if v245 {
											v248 = fla(cx.fp as u64 + 23296, 128);
											sta_u64(add64(v248, mul64(cat_w(v213, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v244, v240);
											break 'b22;
										} else {
											break 'b22;
										}
									}
									v255 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v258 = and_r(v255, ceq_r(v241, v199));
									v259 = and_r(v236, v258);
									v265 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v259);
									ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v236, v209, v158, v213, bsl_w(v259, cat_w(sub_r(splat(4294967295u32 as u32), v265), R([vdupq_n_u32(0); 1])), v240));
									v270 = bic_r(v236, v164);
									v271 = any(&v270);
									if v271 {
										v273 = bsl_r(v270, v241, v213);
										(v212, v213) = (v270, v273);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						v216 = v203;
						v218 = lda_u64(add64(v209, splat64(600u64 as u64)), v165);
						v223 = add64(v209, add64(v218, cat_w(mul_r(splat(4u32 as u32), v158), R([vdupq_n_u32(0); 1]))));
						v224 = v216;
						sta_u32(v223, v165, v224);
						i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v165, v209, v158, v224);
						v228 = cne_r(v148, splat(4u32 as u32));
						v229 = and_r(v165, v228);
						v230 = orr_r(v164, v229);
						v231 = bic_r(v165, v230);
						v232 = any(&v231);
						if v232 {
							'b27: {
								v276 = fla(cx.fp as u64 + 27392, 48);
								v277 = add64(v88, splat64(40u64 as u64));
								v278 = lda_u32(v277, v231);
								v279 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v65, v278);
								v280 = fla(cx.fp as u64 + 28928, 48);
								v281 = (l64(v144)[first(&v231)] as u64);
								v283 = eq64(v144, splat64(v281 as u64));
								v284 = bic_r(v231, v283);
								v285 = (l64(v279)[first(&v231)] as u64);
								v287 = eq64(v279, splat64(v285 as u64));
								v288 = bic_r(v231, v287);
								v289 = orr_r(v284, v288);
								v290 = any(&v289);
								if v290 {
									v293 = (l64(v88)[first(&v231)] as u64);
									v294 = (words1(v146)[first(&v231)] as u32);
									v295 = (words1(v148)[first(&v231)] as u32);
									i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v293, v144, v279, 2u32, v294, v295);
									v297 = fla(cx.fp as u64 + 34304, 48);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v231, 48);
									break 'b27;
								} else {
									v300 = (l64(v88)[first(&v231)] as u64);
									v301 = (words1(v146)[first(&v231)] as u32);
									v302 = (words1(v148)[first(&v231)] as u32);
									ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v300, v281, v285, 2u32, v301, v302);
									v304 = (cx.fp as u64 + 34304);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), [(v304 as u64); 8], &v231, 48);
									break 'b27;
								}
							}
							cpy(at((cx.fp as u64 + 27392), iota(0), 48), at((cx.fp as u64 + 28928), iota(0), 48), &v231, 48);
							v308 = lda_u32(v277, v231);
							v309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v65, v308);
							v310 = fla(cx.fp as u64 + 23296, 128);
							v311 = sub_r(v199, splat(1u32 as u32));
							v312 = R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i1e6218dccd8941b7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, splat64(v65 as u64), v141, v276, v309, v151, v310, v311, splat(if true { u32::MAX } else { 0 }), orr_r(v312, add_r(v158, splat(1u32 as u32))));
							v317 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v318 = bic_r(v231, v317);
							sta_u32(v173, v231, bsl_r(v318, splat(4u32 as u32), splat(3u32 as u32)));
							v322 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v323 = and_r(v231, v322);
							v324 = any(&v323);
							if v324 {
								v326 = lda_u32(v277, v323);
								v327 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v323, v65, v326);
								v329 = lda_u32(add64(v144, splat64(360u64 as u64)), v323);
								if2089b7461c2d26c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v323, v327, v329, v151, v209, v158);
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i74cde7541c806bcf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb140b32d1f7fdc7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i57442f21c5f7965c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb18fcaf8a43ade4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i050d4765abbf1b22(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
		i75ef5b78460ad3dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

