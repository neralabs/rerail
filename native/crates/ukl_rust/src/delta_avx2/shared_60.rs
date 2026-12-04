//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_map_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9338cd5b5d2b2dee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v68: bool;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v108: R<1>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v114: bool;
	let mut v97: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v142: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a2 as u64)) as *const u64).read_unaligned();
		v28 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v30 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v33 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = mul_r(splat(8u32 as u32), v30);
			v40 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(0u32 as u32))));
			v43 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v40), 1);
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
			v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v47), 1);
			v53 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(1u32 as u32))));
			v56 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v53), 1);
			(v64, v65, v66, v67) = (v34, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v68 = any(&v64);
					if v68 {
						v77 = clt_r(v65, a6);
						v78 = and_r(v64, v77);
						v79 = any(&v78);
						if v79 {
							v82 = i5afed69d7a9f2828(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v78, splat64(a0 as u64), splat64(a1 as u64), v43, v50, v56, v65);
							v86 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v78, v65), 8);
							v88 = ne64(v82, v86);
							v89 = and_r(v78, v88);
							v90 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v66);
							v91 = orr_r(v67, v89);
							v92 = bic_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = bsl_r(v92, add_r(v65, splat(1u32 as u32)), v65);
								(v64, v65, v66, v67) = (v92, v97, v90, v91);
								continue 'l3;
							} else {
								(v70, v71) = (v91, v90);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					} else {
						(v70, v71) = (v67, v66);
						break 'b11;
					}
				}
				v72 = bic_r(v34, v70);
				v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v71);
				v74 = orr_r(v70, v72);
				(v59, v60) = (v74, v73);
				break 'b4;
			}
		} else {
			(v59, v60) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v61 = bic_r(v2, v59);
		v62 = any(&v61);
		if v62 {
			v100 = add_r(splat(v28 as u32), a3);
			v104 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v61, v100), 4);
			v105 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v61, a0, v104);
			(v110, v111, v112, v113) = (v61, splat(0u32 as u32), v60, v59);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(v111, a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v123, v105, v30, v111);
							v131 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v123, v111), 8);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v142 = bsl_r(v137, add_r(v111, splat(1u32 as u32)), v111);
								(v110, v111, v112, v113) = (v137, v142, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v61, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v60;
			break 'b13;
		}
	}
	return v108;
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937223c965c33dce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v46: u32;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v205: bool;
	let mut v288: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v235: bool;
	let mut v323: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	v16 = k;
	v46 = 0u32;
	v60 = (l64(a3)[first(&v16)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v16, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 39936);
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v16)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v16)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v16, v74);
		v76 = bic_r(v16, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(8u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b12: {
					v141 = lda_u32(add64(v89, splat64(0u64 as u64)), v137);
					v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v137, v66, v141);
					v144 = lda_u32(add64(v89, splat64(12u64 as u64)), v137);
					v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v137, v66, v144);
					v147 = lda_u32(add64(v89, splat64(8u64 as u64)), v137);
					v148 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v137, v66, v147);
					v150 = lda_u32(add64(v95, splat64(8u64 as u64)), v137);
					v151 = add64(v148, splat64(324u64 as u64));
					v152 = lda_u32(v151, v137);
					v153 = lda_u32(v151, v137);
					v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v153, v108), splat(0u32 as u32))));
					v159 = ceq_r(v150, splat(0u32 as u32));
					v160 = and_r(v137, v159);
					v161 = bic_r(v137, v159);
					v162 = any(&v160);
					if v162 {
						v166 = lda_u32(add64(v142, splat64(500u64 as u64)), v160);
						v167 = bsl_r(v160, { let w0 = words1(v108); let w1 = words1(v166); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v169 = lda_u32(add64(v142, splat64(504u64 as u64)), v160);
						v174 = lda_u32(add64(v142, cat_w(add_r(v169, mul_r(splat(4u32 as u32), v167)), R([vdupq_n_u32(0); 1]))), v160);
						v176 = bsl_r(v160, bsl_r(v160, { let w0 = words1(v108); let w1 = words1(v166); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(0u32 as u32));
						(v179, v180) = (v174, v176);
						break 'b12;
					} else {
						(v179, v180) = (splat(v46 as u32), splat(0u32 as u32));
						break 'b12;
					}
				}
				'b17: {
					v181 = any(&v161);
					if v181 {
						'b18: {
							v184 = ceq_r(v150, splat(1u32 as u32));
							v185 = and_r(v161, v184);
							v186 = bic_r(v161, v184);
							v187 = any(&v185);
							if v187 {
								v195 = lda_u32(add64(v142, splat64(516u64 as u64)), v185);
								v200 = lda_u32(add64(v142, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v185);
								v201 = bsl_r(v185, v200, v179);
								v204 = v201;
								break 'b18;
							} else {
								v204 = v179;
								break 'b18;
							}
						}
						v205 = any(&v186);
						if v205 {
							'b29: {
								v208 = ceq_r(v150, splat(2u32 as u32));
								v209 = and_r(v186, v208);
								v210 = bic_r(v186, v208);
								v211 = any(&v209);
								if v211 {
									v215 = lda_u32(add64(v145, splat64(352u64 as u64)), v209);
									v217 = ceq_r(v215, splat(1u32 as u32));
									v218 = and_r(v209, v217);
									v219 = bic_r(v209, v217);
									v221 = lda_u32(add64(v142, splat64(536u64 as u64)), v218);
									v223 = add_r(bsl_r(v219, splat(0u32 as u32), v221), v108);
									v225 = lda_u32(add64(v142, splat64(524u64 as u64)), v209);
									v230 = lda_u32(add64(v142, cat_w(add_r(v225, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1]))), v209);
									v231 = bsl_r(v209, v230, v204);
									v234 = v231;
									break 'b29;
								} else {
									v234 = v204;
									break 'b29;
								}
							}
							v235 = any(&v210);
							if v235 {
								'b38: {
									v238 = lda_u32(add64(v142, splat64(528u64 as u64)), v210);
									v239 = bsl_r(v210, { let w0 = words1(v108); let w1 = words1(v238); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v241 = lda_u32(add64(v142, splat64(532u64 as u64)), v210);
									v246 = lda_u32(add64(v142, cat_w(add_r(v241, mul_r(splat(4u32 as u32), v239)), R([vdupq_n_u32(0); 1]))), v210);
									v247 = bsl_r(v210, v246, v234);
									v249 = lda_u32(add64(v145, splat64(352u64 as u64)), v210);
									v251 = cne_r(v249, splat(0u32 as u32));
									v252 = and_r(v210, v251);
									v253 = bic_r(v210, v251);
									v254 = any(&v252);
									if v254 {
										v258 = lda_u32(add64(v89, splat64(20u64 as u64)), v252);
										v259 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v252, v66, v258);
										v265 = lda_u32(add64(v259, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v252, { let w0 = words1(v108); let w1 = words1(v238); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])))), R([vdupq_n_u32(0); 1]))), v252);
										v268 = v265;
										break 'b38;
									} else {
										v268 = splat(v46 as u32);
										break 'b38;
									}
								}
								'b41: {
									v269 = any(&v253);
									if v269 {
										v272 = bsl_r(v253, bsl_r(v253, { let w0 = words1(v108); let w1 = words1(v238); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v268);
										v275 = v272;
										break 'b41;
									} else {
										v275 = v268;
										break 'b41;
									}
								}
								v276 = bsl_r(v210, v275, v180);
								v283 = lda_u32(add64(v145, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v276), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v210);
								v284 = bsl_r(v210, v283, splat(0u32 as u32));
								(v190, v191, v192) = (v247, v276, v284);
								break 'b17;
							} else {
								(v190, v191, v192) = (v234, v180, splat(0u32 as u32));
								break 'b17;
							}
						} else {
							(v190, v191, v192) = (v204, v180, splat(0u32 as u32));
							break 'b17;
						}
					} else {
						(v190, v191, v192) = (v179, v180, splat(0u32 as u32));
						break 'b17;
					}
				}
				(v286, v287) = (v137, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v288 = any(&v286);
						if v288 {
							v308 = clt_r(v287, v152);
							v309 = and_r(v286, v308);
							v310 = any(&v309);
							if v310 {
								sta_u32(add64(v148, cat_w(add_r(v157, mul_r(splat(4u32 as u32), v287)), R([vdupq_n_u32(0); 1]))), v309, splat(0u32 as u32));
								v318 = bic_r(v309, v136);
								v319 = any(&v318);
								if v319 {
									v323 = bsl_r(v318, add_r(v287, splat(1u32 as u32)), v287);
									(v286, v287) = (v318, v323);
									continue 'l19;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						} else {
							break 'b28;
						}
					}
					sta_u32(add64(v148, cat_w(add_r(v157, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v137, v190);
					sta_u32(add64(v148, cat_w(add_r(v157, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v137, v191);
					sta_u32(add64(v148, cat_w(add_r(v157, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v137, splat(1u32 as u32));
					v303 = cgt_r(v152, splat(4u32 as u32));
					v304 = and_r(v137, v303);
					v305 = any(&v304);
					if v305 {
						sta_u32(add64(v148, cat_w(add_r(v157, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v304, v192);
						return ;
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
		id924ce0f53bb6e80(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v16, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ord_a0`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i938172af81e7d368(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v52: R<2>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(v24, cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v52 = bsl_w(v43, mul64(v24, splat64(16u64 as u64)), v24);
								(v23, v24, v25) = (v43, v52, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(120u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(132u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = iee33512e725af3c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93a5858f25351d99(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93e4a5deaadd42fe(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v93: u64;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v104: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v126: u64;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v143: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a3)[first(&v2)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 80896, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 80896), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 80896, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 80896), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v2)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v45, v47);
					v56 = fla(cx.fp as u64 + 64512, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v49, v47);
					v60 = fla(cx.fp as u64 + 64512, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 61440, 64);
			cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v68 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v2, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
					v77 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
					v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
					v80 = fla(cx.fp as u64 + 25088, 216);
					v81 = (l64(v25)[first(&v73)] as u64);
					v83 = eq64(v25, splat64(v81 as u64));
					v84 = bic_r(v73, v83);
					v85 = any(&v84);
					if v85 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v89 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v93 = (cx.fp as u64 + 76800);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v93 as u64); 8], &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v96 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v97 = fla(cx.fp as u64 + 32000, 216);
					if v85 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v100 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v104 = (cx.fp as u64 + 76800);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v104 as u64); 8], &v73, 216);
						break 'b17;
					}
				}
				'b20: {
					v108 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v109 = add_r(v96, v108);
					cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
					v111 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
					v113 = lda_u32(add64(v111, splat64(4u64 as u64)), v73);
					v114 = mul_r(v109, v113);
					v116 = cgt_r(v79, v114);
					v117 = bic_r(v73, v116);
					v118 = bsl_r(v117, v114, v79);
					v119 = fla(cx.fp as u64 + 38912, 216);
					if v85 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v122 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b20;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v126 = (cx.fp as u64 + 76800);
						cpy(at((cx.fp as u64 + 38912), iota(0), 216), [(v126 as u64); 8], &v73, 216);
						break 'b20;
					}
				}
				'b23: {
					v129 = ld_u32(((cx.fp as u64 + 38912)) as *const u8, iota(0), 216);
					v130 = fla(cx.fp as u64 + 45824, 472);
					v131 = (l64(v65)[first(&v73)] as u64);
					v133 = eq64(v65, splat64(v131 as u64));
					v134 = bic_r(v73, v133);
					v135 = orr_r(v84, v134);
					v136 = any(&v135);
					if v136 {
						icddeaffddaa5bdfd(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25, v65);
						v139 = fla(cx.fp as u64 + 98304, 472);
						cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v73, 472);
						break 'b23;
					} else {
						i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81, v131);
						v143 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 45824), iota(0), 472), [(v143 as u64); 8], &v73, 472);
						break 'b23;
					}
				}
				v147 = ld_u32(((cx.fp as u64 + 45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
				v149 = mul_r(v129, add_r(v147, splat(1u32 as u32)));
				v151 = cgt_r(v118, v149);
				v152 = bic_r(v73, v151);
				v153 = bsl_r(v152, v149, v118);
				v154 = fla(cx.fp as u64 + 7608, 208);
				v155 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v156 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v155);
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
				v158 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v160 = lda_u32(add64(v158, splat64(4u64 as u64)), v73);
				v161 = mul_r(v156, v160);
				v163 = cgt_r(v153, v161);
				v164 = bic_r(v73, v163);
				v166 = bsl_r(v73, bsl_r(v164, v161, v153), splat(0u32 as u32));
				v31 = v166;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i49b5d39e5392a7a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93e654400e83ef09(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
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

/// `merge_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93ec56ec27b80053(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				v124 = lda_u32(add64(v72, splat64(4u64 as u64)), v120);
				v125 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v49, v124);
				v126 = add64(v78, splat64(8u64 as u64));
				v127 = (l64(v125)[first(&v120)] as u64);
				v128 = (l64(v126)[first(&v120)] as u64);
				ibc866401c427deab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v127, v128, 1u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i766ffbee94df7b21(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93fb0329cfb821a7(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v7 = (cx.fp as u64 + 2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64 + 2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64 + 2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64 + 2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = if3fbb86de4713342(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(8u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9403676859ec8fe0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i940d09e877ffad04(cx: Cx) {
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
	iaab51c78a49caa79(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i941b0e7ab5314e45(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = fla(cx.fp as u64 + 39424, 208);
				cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v46, 208);
				v51 = fla(cx.fp as u64 + 39608, 208);
				v52 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v46);
				v55 = add_r(v54, splat(8u32 as u32));
				v56 = fla(cx.fp as u64 + 25088, 216);
				v57 = (l64(v10)[first(&v46)] as u64);
				v59 = eq64(v10, splat64(v57 as u64));
				v60 = bic_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v67 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v71 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v71 as u64); 8], &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v74 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v75 = fla(cx.fp as u64 + 32000, 216);
				if v61 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v78 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v82 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v82 as u64); 8], &v46, 216);
					break 'b12;
				}
			}
			v86 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v87 = add_r(v74, v86);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v46, 64);
			v89 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v46);
			v92 = mul_r(v87, v91);
			v94 = cgt_r(v55, v92);
			v95 = bic_r(v46, v94);
			v97 = bsl_r(v46, bsl_r(v95, v92, v55), splat(0u32 as u32));
			v64 = v97;
			break 'b8;
		} else {
			v64 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v64;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i941fa72279ceb4f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i052676ee3467dd86(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i695a08adbd592be5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9438cd249a42e9c5(cx: Cx) {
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
	ia974d9b0fd4941c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94bec2a01c7f7a1d(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 768, 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla(cx.fp as u64 + 1024, 4);
						v35 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = idbf3679b0d5939f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c6d4f9acf8f49a(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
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
	v3 = k;
	v9 = (cx.fp as u64 + 5888);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v9 as u64) as *mut u8, 176); }
	v11 = (cx.fp as u64 + 6192);
	(((v11 as u64)) as *mut u32).write_unaligned(a1);
	v13 = (cx.fp as u64 + 6196);
	(((v13 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v15 = (cx.fp as u64 + 6200);
	(((v15 as u64)) as *mut u32).write_unaligned(a1);
	v17 = (cx.fp as u64 + 6188);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64 + 6204);
	(((v19 as u64)) as *mut u32).write_unaligned(2u32);
	v21 = (cx.fp as u64 + 6208);
	(((v21 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v23 = (cx.fp as u64 + 6212);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	v25 = (cx.fp as u64 + 6216);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v27 = (cx.fp as u64 + 6220);
	(((v27 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 6224);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 6232);
	(((v31 as u64)) as *mut u64).write_unaligned(0u64);
	v33 = (cx.fp as u64 + 6064);
	(((v33 as u64)) as *mut u64).write_unaligned(0u64);
	v35 = (cx.fp as u64 + 6184);
	(((v35 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = (cx.fp as u64 + 6152);
	(((v37 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v39 = (cx.fp as u64 + 6160);
	(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v41 = (cx.fp as u64 + 6168);
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	v43 = (cx.fp as u64 + 6176);
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	v45 = (cx.fp as u64 + 17408);
	{ let f = [(v9 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v45 as u64) as *mut u8, 352); }
	return ;
}

/// `sort_items`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i952ec26eb6b3f2c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = i116016eac934e015(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95a665014e4da0cf(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v131: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	'b5: {
		v7 = k;
		v19 = (l64(a0)[first(&v7)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v7, v21);
		v23 = (l64(a3)[first(&v7)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v7, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = fla(cx.fp as u64 + 7424, 208);
				v31 = fla(cx.fp as u64 + 14080, 208);
				v32 = any(&v22);
				if v32 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a1, a2, true);
					v39 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v7, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v19, a1, a2, true);
					v43 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v7, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v7, 208);
				v47 = fla(cx.fp as u64 + 20736, 64);
				v48 = a1.wrapping_add(4u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				v50 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v49 as u32));
				v51 = fla(cx.fp as u64 + 7628, 208);
				v52 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v53 = fla(cx.fp as u64 + 22784, 64);
				v54 = (l64(v50)[first(&v7)] as u64);
				v56 = eq64(v50, splat64(v54 as u64));
				v57 = bic_r(v7, v56);
				v58 = any(&v57);
				if v58 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v50, v52);
					v61 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v7, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v54, v52);
					v65 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v7, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v7, 64);
			v69 = (((v48 as u64)) as *const u32).read_unaligned();
			v70 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v69 as u32));
			v71 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v7, 64);
			v73 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v75 = lda_u32(add64(v73, splat64(8u64 as u64)), v7);
			v77 = cne_r(v75, splat(0u32 as u32));
			v78 = and_r(v7, v77);
			v79 = bic_r(v7, v78);
			v80 = any(&v79);
			if v80 {
				'b14: {
					v82 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v79, 64);
					v84 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v86 = lda_u32(add64(v84, splat64(0u64 as u64)), v79);
					v87 = add64(v82, splat64(24u64 as u64));
					v88 = lda_u32(v87, v79);
					v90 = cge_r(v88, v86);
					v91 = and_r(v79, v90);
					v92 = bic_r(v79, v91);
					v93 = any(&v92);
					if v93 {
						v96 = mul_r(splat(16u32 as u32), v88);
						sta_u32(v87, v92, v96);
						v98 = add64(v82, splat64(28u64 as u64));
						v99 = lda_u32(v98, v92);
						sta_u32(v98, v92, eor_r(v99, splat(1u32 as u32)));
						v103 = bsl_r(v92, clt_r(v96, v86), splat(if false { u32::MAX } else { 0 }));
						v106 = v103;
						break 'b14;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v107 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v108 = fla(cx.fp as u64 + 25600, 216);
					v109 = (l64(v30)[first(&v79)] as u64);
					v111 = eq64(v30, splat64(v109 as u64));
					v112 = bic_r(v79, v111);
					v113 = any(&v112);
					if v113 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v116 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v79, 216);
						break 'b17;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v120 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), [(v120 as u64); 8], &v79, 216);
						break 'b17;
					}
				}
				'b20: {
					v123 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v124 = fla(cx.fp as u64 + 32512, 216);
					if v113 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v127 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v79, 216);
						break 'b20;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v131 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), [(v131 as u64); 8], &v79, 216);
						break 'b20;
					}
				}
				'b23: {
					v135 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v136 = add_r(v123, v135);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v79, 64);
					v138 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v79);
					v141 = mul_r(v136, v140);
					v142 = add64(v107, splat64(32u64 as u64));
					v143 = lda_u32(v142, v79);
					v145 = cge_r(v143, v141);
					v146 = and_r(v79, v145);
					v147 = bic_r(v79, v146);
					v148 = any(&v147);
					if v148 {
						v150 = mul_r(splat(16u32 as u32), v143);
						sta_u32(v142, v147, v150);
						v152 = add64(v107, splat64(36u64 as u64));
						v153 = lda_u32(v152, v147);
						sta_u32(v152, v147, eor_r(v153, splat(1u32 as u32)));
						v157 = bsl_r(v147, clt_r(v150, v141), splat(if false { u32::MAX } else { 0 }));
						v160 = v157;
						break 'b23;
					} else {
						v160 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v162 = bsl_r(v79, orr_r(v106, v160), splat(if false { u32::MAX } else { 0 }));
				v36 = v162;
				break 'b5;
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = i6537a860c97fb3f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v19, a1, a2, v23, a4, a5);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95d2fb54a4611ffb(cx: Cx) {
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
	ie64fcad142084086(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95d56d4f8c47af81(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
										v240 = i3804ebe29818d823(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v236, v65, v187, v193, v213);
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
						i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v165, v209, v158, v224);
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
							i839c97b310efa168(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, splat64(v65 as u64), v141, v276, v309, v151, v310, v311, splat(if true { u32::MAX } else { 0 }), orr_r(v312, add_r(v158, splat(1u32 as u32))));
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
		i7451748dea01265c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95d61f205409f8bd(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95e2cb86a60498f0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v94: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v18 = (l64(a0)[first(&v0)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v0, v20);
	v22 = (l64(a2)[first(&v0)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v0, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(184u64 as u64));
		v30 = lda_u64(v29, v0);
		v31 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v30);
		(v35, v36, v37, v38) = (v0, splat(0u32 as u32), splat(v7 as u32), v5);
		'l3: loop {
			v39 = any(&v35);
			if v39 {
				v42 = clt_r(v36, v31);
				v43 = and_r(v35, v42);
				v44 = any(&v43);
				if v44 {
					v48 = lda_u32(add64(a2, splat64(220u64 as u64)), v43);
					v51 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v48, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v54, v55) = (v43, splat(1u32 as u32));
					'l8: loop {
						'b13: {
							v56 = any(&v54);
							if v56 {
								v72 = clt_r(v55, v51);
								v73 = and_r(v54, v72);
								v74 = any(&v73);
								if v74 {
									v78 = bsl_r(v73, mul_r(v55, splat(2u32 as u32)), v55);
									(v54, v55) = (v73, v78);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b16: {
							v58 = bsl_r(v43, v55, v37);
							v59 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v43, a3, 1u32, 64u32, 64u32);
							v61 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v43, a3, 1u32, mul_r(splat(8u32 as u32), v58), 64u32);
							v62 = ceq_r(v59, splat(4294967295u32 as u32));
							v65 = orr_r(v62, ceq_r(v61, splat(4294967295u32 as u32)));
							v66 = and_r(v43, v65);
							v67 = orr_r(v38, v66);
							v68 = bic_r(v43, v67);
							v69 = any(&v68);
							if v69 {
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v68, a1, v59, v61, v58, 8u32);
								v82 = lda_u64(v29, v68);
								v83 = i30e33aa9a44e4bff(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v68, v82, v36);
								v85 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v83));
								v87 = add64(splat64(a1 as u64), cat_w(v85, R([vdupq_n_u32(0); 1])));
								{ let i = words1(v85); stj_u64(v68, cat_w(v59, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b16;
							} else {
								break 'b16;
							}
						}
						if v69 {
							v94 = bsl_r(v68, add_r(v36, splat(1u32 as u32)), v36);
							(v35, v36, v37, v38) = (v68, v94, v58, v67);
							continue 'l3;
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
	} else {
		i01f330ff8b1097c7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, v22, a3);
		return ;
	}
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95f82f133573bfee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 53760);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, v58);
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
				v111 = fla(cx.fp as u64 + 19968, 168);
				v112 = fla(cx.fp as u64 + 25344, 168);
				ib2247c9e0fb94725(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v66, v69);
				v114 = fla(cx.fp as u64 + 49664, 168);
				cpy(at((cx.fp as u64 + 25344), iota(0), 168), at((cx.fp as u64 + 49664), iota(0), 168), &v99, 168);
				cpy(at((cx.fp as u64 + 19968), iota(0), 168), at((cx.fp as u64 + 25344), iota(0), 168), &v99, 168);
				v117 = fla(cx.fp as u64 + 30720, 16);
				v119 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 37120, 16);
				zro(at((cx.fp as u64 + 37120), iota(0), 16), &v99, 16);
				{ let i = words1(iota(0)); stj_u64(v99, splat64(v120 as u64), |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 37128, 16);
				v126 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v99, splat(v126 as u32), |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 37888, 16);
				cpy(at((cx.fp as u64 + 37888), iota(0), 16), at((cx.fp as u64 + 37120), iota(0), 16), &v99, 16);
				v130 = fla(cx.fp as u64 + 31232, 16);
				cpy(at((cx.fp as u64 + 31232), iota(0), 16), at((cx.fp as u64 + 37888), iota(0), 16), &v99, 16);
				cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 31232), iota(0), 16), &v99, 16);
				v133 = fla(cx.fp as u64 + 31744, 56);
				v134 = fla(cx.fp as u64 + 33536, 56);
				v135 = (l64(v111)[first(&v99)] as u64);
				v137 = eq64(v111, splat64(v135 as u64));
				v138 = bic_r(v99, v137);
				v139 = any(&v138);
				if v139 {
					iebd74fa30b3f16fe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v111, v80);
					v143 = fla(cx.fp as u64 + 40448, 56);
					cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v99, 56);
					break 'b13;
				} else {
					i85d00446eb1fe8be(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v135, v80);
					v147 = fla(cx.fp as u64 + 40448, 56);
					cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v99, 56);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 31744), iota(0), 56), at((cx.fp as u64 + 33536), iota(0), 56), &v99, 56);
				v151 = fla(cx.fp as u64 + 31792, 56);
				v152 = cne_r(ld_u8(((cx.fp as u64 + 31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v153 = v152;
				v154 = and_r(v99, v153);
				v155 = any(&v154);
				if v155 {
					v157 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v154, v133);
					v158 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v154, v117, v133, v157);
					v159 = bsl_r(v154, v158, splat(0u32 as u32));
					v161 = ceq_r(v159, splat(4294967295u32 as u32));
					v162 = and_r(v154, v161);
					v163 = fla(cx.fp as u64 + 31793, 56);
					v164 = cne_r(ld_u8(((cx.fp as u64 + 31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v165 = v164;
					v166 = bic_r(v162, v165);
					v168 = bsl_r(v162, bsl_r(v166, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v159);
					v171 = v168;
					break 'b16;
				} else {
					v171 = splat(0u32 as u32);
					break 'b16;
				}
			}
			'b19: {
				v172 = fla(cx.fp as u64 + 31794, 56);
				v173 = cne_r(ld_u8(((cx.fp as u64 + 31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v174 = v173;
				v175 = and_r(v99, v174);
				v176 = any(&v175);
				if v176 {
					v178 = add64(v133, splat64(24u64 as u64));
					v179 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, v178);
					v180 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, v117, v178, v179);
					v181 = bsl_r(v175, v180, splat(0u32 as u32));
					v183 = ceq_r(v181, splat(4294967295u32 as u32));
					v184 = and_r(v175, v183);
					v185 = bsl_r(v184, splat(4294967295u32 as u32), v181);
					v188 = v185;
					break 'b19;
				} else {
					v188 = splat(0u32 as u32);
					break 'b19;
				}
			}
			v190 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v190);
			v193 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v80));
			v194 = cat_w(v193, R([vdupq_n_u32(0); 1]));
			{ let i = words1(v193); stj_u32(v99, v171, |j| ((0u64.wrapping_add((v191 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			{ let i = words1(v193); stj_u32(v99, v188, |j| ((0u64.wrapping_add(4u64).wrapping_add((v191 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9626eaa3dbe422ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = ie791a3c87a9f4b43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9629318a98321320(cx: Cx) {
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
	idb76df812e0d5f0a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

