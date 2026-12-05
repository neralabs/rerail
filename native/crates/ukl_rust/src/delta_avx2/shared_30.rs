//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_few_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59a75c11e16afe4a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v12: i64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v23: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v84: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i64;
	(v15, v16, v17, v18) = (v2, splat(0u32 as u32), v7, splat64(v12 as u64));
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = cat_w(v16, R([vdupq_n_u32(0); 1]));
				v29 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v31 = lt64(v27, splat64(v29 as u64));
				v32 = and_r(v15, v31);
				v33 = any(&v32);
				if v33 {
					'b11: {
						v36 = a0.wrapping_add(1360u64);
						v39 = add64(splat64(v36 as u64), mul64(cat_w(v16, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v41 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v32, v16), 16);
						v43 = ne64(v41, a1);
						v44 = and_r(v32, v43);
						v45 = bic_r(v32, v44);
						v46 = bic_r(v45, v17);
						v47 = any(&v46);
						if v47 {
							v50 = add64(v39, splat64(8u64 as u64));
							v51 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v16), 16);
							v53 = ge64s(splat64((0i64 as i64) as u64), v51);
							v54 = and_r(v46, v53);
							v56 = bsl_w(v54, splat64((((-1i64 as i32) as i64)) as u64), v18);
							v57 = orr_r(v17, v54);
							v58 = bic_r(v46, v44);
							v59 = bic_r(v58, v57);
							v60 = any(&v59);
							if v60 {
								v68 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v71 = lt64s(splat64((0i64 as i64) as u64), sub64(v68, splat64(a2 as u64)));
								v72 = and_r(v59, v71);
								v73 = bic_r(v59, v71);
								v74 = ld_u64(base_on(&v72, 0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)), ix_on(v72, v16), 16);
								{ let i = words1(v16); stj_u64(v59, bsl_w(v73, splat64((0i64 as i64) as u64), sub64(v74, splat64(a2 as u64))), |j| ((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
								v78 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v79 = bsl_w(v59, v78, v56);
								v80 = orr_r(v57, v59);
								(v63, v64) = (v80, v79);
								break 'b11;
							} else {
								(v63, v64) = (v57, v56);
								break 'b11;
							}
						} else {
							(v63, v64) = (v17, v18);
							break 'b11;
						}
					}
					v65 = bic_r(v32, v63);
					v66 = any(&v65);
					if v66 {
						v84 = bsl_r(v65, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v65, v84, v63, v64);
						continue 'l1;
					} else {
						(v21, v22) = (v63, v64);
						break 'b6;
					}
				} else {
					(v21, v22) = (v17, v18);
					break 'b6;
				}
			} else {
				(v21, v22) = (v17, v18);
				break 'b6;
			}
		}
		v23 = bic_r(v2, v21);
		return bsl_w(v23, splat64((((-1i64 as i32) as i64)) as u64), v22);
	}
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a526fbf5e55147c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v151: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v36, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v36, v131);
		v133 = bic_r(v36, v132);
		v134 = any(&v133);
		if v134 {
			v146 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v146);
			i253287539c78d997(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v147, v103.wrapping_add(16u64), 16u32);
			v151 = (((v103.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v157 = v100.wrapping_add(8u64);
				v158 = (((v157 as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v158);
				(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v162 = (((v157 as u64)) as *const u32).read_unaligned();
				v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v162);
				(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v166 = (((v157 as u64)) as *const u32).read_unaligned();
				v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v166);
				(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v170 = (((v157 as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v170);
				(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v174 = (((v157 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v174);
				(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v157 as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v178);
				(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v157 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v182);
				(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v157 as u64)) as *const u32).read_unaligned();
				v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v186);
				(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v157 as u64)) as *const u32).read_unaligned();
				v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v190);
				(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v194 = (((v157 as u64)) as *const u32).read_unaligned();
				v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v194);
				(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v198 = (((v157 as u64)) as *const u32).read_unaligned();
				v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v198);
				(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v157 as u64)) as *const u32).read_unaligned();
				v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v202);
				(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v157 as u64)) as *const u32).read_unaligned();
				v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v206);
				(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v210 = (((v157 as u64)) as *const u32).read_unaligned();
				v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v210);
				(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v214 = (((v157 as u64)) as *const u32).read_unaligned();
				v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v214);
				(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v157 as u64)) as *const u32).read_unaligned();
				v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v218);
				(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v157 as u64)) as *const u32).read_unaligned();
				v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v222);
				(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v157 as u64)) as *const u32).read_unaligned();
				v227 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v226);
				(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v157 as u64)) as *const u32).read_unaligned();
				v231 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v230);
				(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v157 as u64)) as *const u32).read_unaligned();
				v235 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v234);
				(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v157 as u64)) as *const u32).read_unaligned();
				v239 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v238);
				(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v157 as u64)) as *const u32).read_unaligned();
				v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v242);
				(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v157 as u64)) as *const u32).read_unaligned();
				v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v246);
				(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v157 as u64)) as *const u32).read_unaligned();
				v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v250);
				(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v157 as u64)) as *const u32).read_unaligned();
				v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v254);
				(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v157 as u64)) as *const u32).read_unaligned();
				v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v258);
				(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v157 as u64)) as *const u32).read_unaligned();
				v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v262);
				(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v157 as u64)) as *const u32).read_unaligned();
				v267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v266);
				(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v157 as u64)) as *const u32).read_unaligned();
				v271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v270);
				(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v157 as u64)) as *const u32).read_unaligned();
				v275 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v274);
				(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v157 as u64)) as *const u32).read_unaligned();
				v279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v278);
				(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v157 as u64)) as *const u32).read_unaligned();
				v283 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v282);
				(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v157 as u64)) as *const u32).read_unaligned();
				v287 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v286);
				v288 = (((v86 as u64)) as *const u64).read_unaligned();
				v289 = (((v157 as u64)) as *const u32).read_unaligned();
				v290 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v288, v289);
				v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v287, v292);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a5630ee7377277d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v12: u32;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v7.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return ((v12 as i64));
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a64d874a434c49d(cx: Cx) {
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
	i6fcac2ef9e45c6b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aac3bafc79ba964(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac292996eca108b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = (cx.fp as u64).wrapping_add(19200);
	(((v57 as u64)) as *mut u64).write_unaligned(v22.wrapping_add(((v28 as u64))));
	v61 = (cx.fp as u64).wrapping_add(19208);
	(((v61 as u64)) as *mut u64).write_unaligned(v36.wrapping_add(((v42 as u64))));
	v65 = (cx.fp as u64).wrapping_add(19216);
	(((v65 as u64)) as *mut u64).write_unaligned(v56);
	v67 = (cx.fp as u64).wrapping_add(19224);
	(((v67 as u64)) as *mut u64).write_unaligned(a2);
	v69 = (((v61 as u64)) as *const u64).read_unaligned();
	i20157f5e26775d20(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, v57.wrapping_add(32u64));
	v72 = (cx.fp as u64).wrapping_add(24576);
	core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 168);
	v74 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v72 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
	v76 = (cx.fp as u64).wrapping_add(11776);
	core::ptr::copy((v74 as u64) as *const u8, (v76 as u64) as *mut u8, 168);
	return ;
}

/// `src_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac48c70227e5d27(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: i32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v68: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0i32;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u64(v20, v1);
			v23 = lda_u32(add64(v21, splat64(0u64 as u64)), v1);
			(v29, v30, v31, v32) = (v1, splat(0u32 as u32), splat(v10 as u32), v5);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, v23);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = lda_u64(v20, v42);
							v50 = lda_u8(add64(v46, cat_w(add_r(splat(48u32 as u32), v30), R([vdupq_n_u32(0); 1]))), v42);
							v51 = v50;
							v52 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v42, a0, a1, v51);
							v53 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v42, a0, a2, v51);
							v55 = ne64(v52, v53);
							v56 = and_r(v42, v55);
							v58 = lt64s(v52, v53);
							v59 = bic_r(v56, v58);
							v61 = bsl_r(v56, bsl_r(v59, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v31);
							v62 = orr_r(v32, v56);
							v63 = bic_r(v42, v62);
							v64 = any(&v63);
							if v64 {
								v68 = bsl_r(v63, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v63, v68, v61, v62);
								continue 'l3;
							} else {
								(v35, v36) = (v62, v61);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v1, v35);
				v38 = bsl_r(v37, splat((0i64 as i32) as u32), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = idc0be8442547daea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b070f759bc91f4d(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v3: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = ic91cb562959180e3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = i8a634453ac9d7830(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b4efd8037f4011f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i94136ea543843865(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			ibac9cc4384e9ca16(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, splat64(v125 as u64), v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b566b724bbc1c05(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b97b0fac514f9e5(cx: Cx) {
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
	i16907b8bb346692d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xbound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb078b7ecf99db6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v74: bool;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v168: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: u64;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<2>;
	let mut v332: u64;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v357: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: u64;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v359: R<1>;
	let mut v377: R<2>;
	let mut v381: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = add64(a0, splat64(176u64 as u64));
			v33 = lda_u64(v32, v1);
			v37 = lda_u32(add64(v33, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v38 = i12db7c124e0f3a5f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v31, v37);
			v39 = lda_u64(v32, v1);
			v41 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
			v43 = lda_u32(add64(v39, v41), v1);
			v45 = and_r(R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v47 = ceq_r(v38, splat(4294967295u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v48);
			v50 = any(&v49);
			if v50 {
				'b10: {
					v57 = ceq_r(v45, splat(2u32 as u32));
					v58 = and_r(v49, v57);
					v59 = bic_r(v49, v57);
					v60 = any(&v58);
					if v60 {
						'b11: {
							v63 = lda_u64(v30, v58);
							v64 = add64(a0, splat64(208u64 as u64));
							v65 = i88190622a4da30e0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v58, v63, v64, v38);
							v67 = cne_r(v65, splat(4294967295u32 as u32));
							v68 = and_r(v58, v67);
							v69 = any(&v68);
							if v69 {
								v76 = fla((cx.fp as u64).wrapping_add(35840), 48);
								cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 48), l64(v64), &v68, 48);
								v78 = fla((cx.fp as u64).wrapping_add(35848), 48);
								v79 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 48);
								v84 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v65)), R([vdupq_n_u32(0); 1]))), v68);
								v85 = i993dfc482327666c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v68, v64, v65);
								v87 = clt_r(v84, v85);
								v88 = bic_r(v68, v87);
								v91 = bsl_r(v68, bsl_r(v88, splat(0u32 as u32), sub_r(v85, v84)), splat(0u32 as u32));
								v92 = orr_r(v48, v68);
								(v95, v96) = (v92, v91);
								break 'b11;
							} else {
								(v95, v96) = (v48, splat(0u32 as u32));
								break 'b11;
							}
						}
						v97 = bic_r(v58, v95);
						v98 = any(&v97);
						if v98 {
							v100 = fla((cx.fp as u64).wrapping_add(35840), 48);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 48), l64(v64), &v97, 48);
							v102 = fla((cx.fp as u64).wrapping_add(35872), 48);
							v103 = ld_u32(((cx.fp as u64).wrapping_add(35872)) as *const u8, iota(0), 48);
							v104 = cle_r(v103, splat(1u32 as u32));
							v105 = v104;
							v106 = bic_r(v97, v105);
							v107 = fla((cx.fp as u64).wrapping_add(35876), 48);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(35876)) as *const u8, iota(0), 48);
							v112 = ceq_r(orr_r(v104, ceq_r(v108, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
							v113 = and_r(v97, v112);
							v114 = bsl_r(v113, splat(0u32 as u32), v96);
							v115 = orr_r(v95, v113);
							(v72, v73) = (v114, v115);
							break 'b10;
						} else {
							(v72, v73) = (v96, v95);
							break 'b10;
						}
					} else {
						(v72, v73) = (splat(0u32 as u32), v48);
						break 'b10;
					}
				}
				'b18: {
					v74 = any(&v59);
					if v74 {
						'b19: {
							v118 = add64(a0, splat64(192u64 as u64));
							v119 = lda_u64(v118, v59);
							v120 = lda_u64(v118, v59);
							v122 = lda_u32(add64(a0, splat64(200u64 as u64)), v59);
							v124 = lda_u32(add64(v120, splat64(324u64 as u64)), v59);
							v131 = lda_u32(add64(v119, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v59);
							v133 = ibe71d17e586ad6d1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, a0, v38, v45, v131);
							v134 = lda_u64(v30, v59);
							v136 = ic699021163ae2130(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, v134, add64(a0, splat64(208u64 as u64)), v38);
							v138 = cne_r(v136, splat(4294967295u32 as u32));
							v139 = and_r(v59, v138);
							v140 = bic_r(v59, v138);
							v141 = any(&v139);
							if v141 {
								v149 = i61c5360d44d492bc(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0, a1, v136);
								v152 = v149;
								break 'b19;
							} else {
								v152 = splat(v12 as u32);
								break 'b19;
							}
						}
						v153 = bsl_r(v140, splat(0u32 as u32), v152);
						v155 = ceq_r(v133, splat(4294967295u32 as u32));
						v156 = and_r(v59, v155);
						v157 = bsl_r(v156, v153, v72);
						v158 = orr_r(v73, v156);
						v159 = bic_r(v59, v158);
						v160 = any(&v159);
						if v160 {
							'b31: {
								v162 = ceq_r(v45, splat(4u32 as u32));
								v163 = v162;
								v164 = and_r(v159, v163);
								v165 = any(&v164);
								if v165 {
									v168 = lda_u64(v30, v164);
									v175 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v164);
									v177 = bsl_r(v164, ceq_r(v175, splat(4294967295u32 as u32)), v162);
									v180 = v177;
									break 'b31;
								} else {
									v180 = v162;
									break 'b31;
								}
							}
							v181 = v180;
							v182 = and_r(v159, v181);
							v183 = bsl_r(v182, splat(0u32 as u32), v157);
							v184 = orr_r(v158, v182);
							v185 = bic_r(v159, v184);
							v186 = any(&v185);
							if v186 {
								'b44: {
									v188 = fla((cx.fp as u64).wrapping_add(10496), 368);
									v189 = fla((cx.fp as u64).wrapping_add(22272), 368);
									v190 = (l64(a0)[first(&v185) & 7] as u64);
									v192 = eq64(a0, splat64(v190 as u64));
									v193 = bic_r(v185, v192);
									v194 = any(&v193);
									if v194 {
										i9314637bcdbdf0af(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, a1, v38, v133);
										v198 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									} else {
										ief8e04f96ee16f11(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v190, a1, v38, v133);
										v202 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(22272), &v185, 368);
								i64e8035a668c12c8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, v188, v38, v136);
								v207 = i00e0e66ecc561dc1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v188);
								v209 = bsl_r(v185, add_r(v207, v153), v183);
								v210 = orr_r(v184, v185);
								(v144, v145) = (v210, v209);
								break 'b18;
							} else {
								(v144, v145) = (v184, v183);
								break 'b18;
							}
						} else {
							(v144, v145) = (v158, v157);
							break 'b18;
						}
					} else {
						(v144, v145) = (v73, v72);
						break 'b18;
					}
				}
				v146 = bic_r(v49, v144);
				v147 = any(&v146);
				if v147 {
					'b30: {
						v212 = lda_u64(v30, v146);
						v213 = mul_r(splat(8u32 as u32), v38);
						v219 = lda_u32(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v146);
						v220 = lda_u64(v30, v146);
						v226 = lda_u32(add64(v220, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v146);
						v227 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0, v219);
						v228 = lda_u64(v32, v146);
						v230 = lda_u32(add64(v228, v41), v146);
						v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v235 = bic_r(v146, v234);
						v236 = bsl_r(v235, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
						v237 = i7a224df8ea60beae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0);
						v238 = add64(a0, splat64(208u64 as u64));
						v239 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, v236, v237);
						v241 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, sub_r(R([vdupq_n_u32(0); 1]), v236), v237);
						v243 = ceq_r(v226, splat(4294967295u32 as u32));
						v244 = and_r(v146, v243);
						v245 = any(&v244);
						if v245 {
							v248 = ceq_r(v219, splat(4294967295u32 as u32));
							v251 = orr_r(v248, ceq_r(v241, R([vdupq_n_u32(0); 1])));
							v252 = and_r(v244, v251);
							v253 = bsl_r(v252, splat(0u32 as u32), v145);
							v254 = orr_r(v144, v252);
							v255 = bic_r(v244, v254);
							v256 = any(&v255);
							if v256 {
								'b38: {
									v264 = fla((cx.fp as u64).wrapping_add(11520), 368);
									v265 = fla((cx.fp as u64).wrapping_add(23296), 368);
									v266 = (l64(a0)[first(&v255) & 7] as u64);
									v268 = eq64(a0, splat64(v266 as u64));
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v219);
										v274 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									} else {
										i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v266, v219);
										v278 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(23296), &v255, 368);
								v282 = i00e0e66ecc561dc1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v264);
								v283 = bsl_r(v255, v282, v253);
								v284 = orr_r(v254, v255);
								(v259, v260) = (v284, v283);
								break 'b30;
							} else {
								(v259, v260) = (v254, v253);
								break 'b30;
							}
						} else {
							(v259, v260) = (v144, v145);
							break 'b30;
						}
					}
					v261 = bic_r(v146, v259);
					v262 = any(&v261);
					if v262 {
						'b43: {
							v286 = v239;
							v287 = and_r(v261, v286);
							v288 = bic_r(v261, v286);
							v289 = any(&v287);
							if v289 {
								v292 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v287, a0, v226);
								v293 = sub_r(v292, v227);
								v296 = v293;
								break 'b43;
							} else {
								v296 = splat(v12 as u32);
								break 'b43;
							}
						}
						v297 = bsl_r(v288, splat(0u32 as u32), v296);
						v298 = ceq_r(v219, splat(4294967295u32 as u32));
						v301 = orr_r(v298, ceq_r(v241, R([vdupq_n_u32(0); 1])));
						v302 = and_r(v261, v301);
						v303 = bsl_r(v302, v297, v260);
						v304 = orr_r(v259, v302);
						v305 = bic_r(v261, v304);
						v306 = any(&v305);
						if v306 {
							(v310, v311) = (v305, v226);
							'l47: loop {
								'b52: {
									v312 = any(&v310);
									if v312 {
										v323 = cne_r(v311, splat(4294967295u32 as u32));
										v326 = and_r(v323, cne_r(v311, v219));
										v327 = and_r(v310, v326);
										v328 = any(&v327);
										if v328 {
											'b57: {
												v331 = fla((cx.fp as u64).wrapping_add(12032), 80);
												v332 = (l64(a0)[first(&v327) & 7] as u64);
												v334 = eq64(a0, splat64(v332 as u64));
												v335 = bic_r(v327, v334);
												v336 = any(&v335);
												if v336 {
													if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, a0, v311);
													v340 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												} else {
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, v332, v311);
													v344 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												}
											}
											v348 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
											v349 = bsl_r(v327, v348, v311);
											v350 = bic_r(v327, v304);
											(v310, v311) = (v350, v349);
											continue 'l47;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								}
								v315 = cne_r(v311, v219);
								v316 = and_r(v305, v315);
								v318 = bsl_r(v316, add_r(v297, v227), v303);
								v319 = orr_r(v304, v316);
								v320 = bic_r(v305, v319);
								v321 = any(&v320);
								if v321 {
									(v354, v355, v356) = (v320, v226, v297);
									'l58: loop {
										'b63: {
											v357 = any(&v354);
											if v357 {
												v362 = cne_r(v355, v219);
												v363 = and_r(v354, v362);
												v364 = any(&v363);
												if v364 {
													'b66: {
														v367 = fla((cx.fp as u64).wrapping_add(12032), 80);
														v368 = fla((cx.fp as u64).wrapping_add(14592), 80);
														v369 = (l64(a0)[first(&v363) & 7] as u64);
														v371 = eq64(a0, splat64(v369 as u64));
														v372 = bic_r(v363, v371);
														v373 = any(&v372);
														if v373 {
															if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, a0, v355);
															v377 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														} else {
															ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v369, v355);
															v381 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														}
													}
													cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v363, 80);
													v385 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v367);
													v387 = bsl_r(v363, add_r(v356, v385), v356);
													v388 = fla((cx.fp as u64).wrapping_add(12084), 80);
													v389 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
													v390 = bsl_r(v363, v389, v355);
													v391 = bic_r(v363, v319);
													(v354, v355, v356) = (v391, v390, v387);
													continue 'l58;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										v359 = bsl_r(v320, v356, v318);
										v54 = v359;
										break 'b5;
									}
								} else {
									v54 = v318;
									break 'b5;
								}
							}
						} else {
							v54 = v303;
							break 'b5;
						}
					} else {
						v54 = v260;
						break 'b5;
					}
				} else {
					v54 = v145;
					break 'b5;
				}
			} else {
				v54 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v52 = ia4f17f777e66abdd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bbd0286f425d7d6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v32: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v24, v25, v26, v27) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(v25, splat(v22 as u32));
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = i0b985884141428ca(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v56 = bsl_r(v51, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v51, v56, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ch_sj`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c15224620eab1ec(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(3u32 as u32));
	return v12;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c5b81863c277ffc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v95: R<1>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = ld_u8(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, a1), 1);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v40), 1);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 1]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<1, 2>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `plan_order_patterns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c60e0db4b07144d(cx: Cx) {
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
	i10129f8b452ceb72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c62c83f670ff635(cx: Cx) {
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
	i1198b3400c335574(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c720196b011fab3(cx: Cx) {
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
	i3a435cdda42a7770(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c7e5d254acfe308(cx: Cx) {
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
	i67c90c8b3571bb05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c82aaaa31fe54e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `xctx`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dc77dcd8044bd39(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18944), 288);
	v16 = lda_u64(a0, v2);
	{ let i = words1(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18952), 288);
	{ let i = words1(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18960), 288);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18960)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18964), 288);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18964)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18968), 288);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18968)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18972), 288);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18972)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18976), 288);
	v38 = lda_u32(a1, v2);
	{ let i = words1(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18976)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18980), 288);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 1]))), v2);
	{ let i = words1(iota(0)); stj_u32(v2, (lo::<1, 2>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18980)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(232u64 as u64))), &v2, 248);
	v58 = fla((cx.fp as u64).wrapping_add(28160), 288);
	cpyb((cx.fp as u64).wrapping_add(28160), (cx.fp as u64).wrapping_add(18944), &v2, 288);
	return ;
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dff52ec0131a346(cx: Cx) {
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
	ib00089d5d064db67(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e2c91d84ca0f63b(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v41: u32;
	let mut v48: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u64;
	let mut v65: u32;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v182: bool;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v166: R<1>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v207: R<1>;
	v8 = k;
	v31 = (l64(a1)[first(&v8) & 7] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v8, v33);
	v35 = any(&v34);
	if v35 {
		v37 = a4.wrapping_add(40u32);
		v41 = (((a3.wrapping_add(((v37.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v41 == 0u32)) {
			return ;
		} else {
			v48 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v48 != 3u64)) {
				'b11: {
					v52 = ceq_r(a6, splat(0u32 as u32));
					v53 = and_r(v8, v52);
					v54 = any(&v53);
					if v54 {
						i2ea7df2131c1139f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v53, a0, a1, a2, a3, a4, a5, 0u32, v41);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				return ;
			} else {
				'b12: {
					v56 = (((a0 as u64)) as *const u64).read_unaligned();
					if ((v56 < ((v41 as u64)))) {
						v65 = (v56 as u32);
						v68 = v65;
						break 'b12;
					} else {
						v68 = v41;
						break 'b12;
					}
				}
				(v70, v71) = (v8, a6);
				'l13: loop {
					'b18: {
						v72 = any(&v70);
						if v72 {
							v81 = clt_r(v71, splat(v68 as u32));
							v82 = and_r(v70, v81);
							v83 = any(&v82);
							if v83 {
								'b23: {
									v86 = i4926cf9f6d917dd1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v82, a3, v37, v71, 1u32);
									v88 = lo::<1, 2>(v86);
									v89 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, splat(a2 as u32), v88);
									v90 = fla((cx.fp as u64).wrapping_add(16128), 80);
									v91 = (l64(a1)[first(&v82) & 7] as u64);
									v93 = eq64(a1, splat64(v91 as u64));
									v94 = bic_r(v82, v93);
									v95 = any(&v94);
									if v95 {
										if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, v89);
										v99 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									} else {
										ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v91, v89);
										v103 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									}
								}
								v106 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v90, v88, splat(a5 as u32));
								v110 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v82, 0u64, 0u32, v106);
								v111 = a0.wrapping_add(336u64);
								v113 = v110;
								v116 = lo::<1, 2>(and_r(shr64(v113, (8u64 as u32) % 64), splat64(255u64 as u64)));
								v119 = add64(splat64(v111 as u64), mul64(cat_w(v116, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v122 = eq64(and_r(v113, splat64(1u64 as u64)), splat64(0u64 as u64));
								v123 = bic_r(v82, v122);
								{ let a = at(0u64.wrapping_add((v111 as u64)), v116, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v123, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 8]; let b = bits(&v82); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v128 = a0.wrapping_add(51536u64);
								v130 = lo::<1, 2>(shr64(v113, (56u64 as u32) % 64));
								v132 = orr_r(shl64(v113, (8u64 as u32) % 64), splat64(128u64 as u64));
								(v134, v135, v136) = (v82, v132, splat(0u32 as u32));
								'l25: loop {
									'b34: {
										v137 = any(&v134);
										if v137 {
											v154 = eq64(and_r(v135, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
											v155 = and_r(v134, v154);
											v156 = any(&v155);
											if v156 {
												v160 = bsl_w(v155, shl64(v135, (1u64 as u32) % 64), v135);
												v162 = bsl_r(v155, add_r(v136, splat(1u32 as u32)), v136);
												(v134, v135, v136) = (v155, v160, v162);
												continue 'l25;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									}
									v139 = add_r(v136, splat(1u32 as u32));
									v140 = mul_r(v130, splat(32u32 as u32));
									v142 = clt_r(v139, splat(32u32 as u32));
									v143 = bic_r(v82, v142);
									id7090b14db202ba4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v82, add64(splat64(v128 as u64), mul64(cat_w(sub_r(add_r(v140, bsl_r(v143, splat(32u32 as u32), v139)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
									if v83 {
										v166 = bsl_r(v82, add_r(v71, splat(a7 as u32)), v71);
										(v70, v71) = (v82, v166);
										continue 'l13;
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					'b24: {
						v76 = ceq_r(a6, splat(0u32 as u32));
						v77 = and_r(v8, v76);
						v78 = any(&v77);
						if v78 {
							(((a0 as u64)) as *mut u64).write_unaligned(v56.wrapping_sub(((v68 as u64))));
							break 'b24;
						} else {
							break 'b24;
						}
					}
					'b31: {
						if ((v68 != 0u32)) {
							(v180, v181) = (v8, a6);
							'l30: loop {
								v182 = any(&v180);
								if v182 {
									v185 = clt_r(v181, splat(256u32 as u32));
									v186 = and_r(v180, v185);
									v187 = any(&v186);
									if v187 {
										'b43: {
											v190 = a0.wrapping_add(80u64);
											v192 = add64(splat64(v190 as u64), cat_w(v181, R([vdupq_n_u32(0); 1])));
											v193 = ld_u8((0u64.wrapping_add((v190 as u64))) as *const u8, ix_on(v186, v181), 1);
											v196 = cle_r(v193, splat(32u32 as u32));
											v197 = and_r(v186, v196);
											v198 = any(&v197);
											if v198 {
												v201 = i6d3f9cee8995952f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v197, a0, v181);
												{ let i = words1(v181); stj_u8(v197, v201, |j| ((0u64.wrapping_add((v190 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b43;
											} else {
												break 'b43;
											}
										}
										if v187 {
											v207 = bsl_r(v186, add_r(v181, splat(a7 as u32)), v181);
											(v180, v181) = (v186, v207);
											continue 'l30;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
						} else {
							break 'b31;
						}
					}
					return ;
				}
			}
		}
	} else {
		if09adf08d56c89d2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, v31, a2, a3, a4, a5, a6, a7, a8);
		return ;
	}
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e39576231ecf18b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: bool;
	let mut v16: bool;
	let mut v18: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: bool;
	let mut v40: bool;
	let mut v32: u32;
	let mut v53: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v64: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v176: bool;
	let mut v59: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v162: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v181: u32;
	let mut v184: u64;
	let mut v185: u32;
	let mut v195: u32;
	let mut v200: u32;
	let mut v204: u32;
	let mut v210: bool;
	let mut v95: u32;
	let mut v211: u32;
	let mut v97: u32;
	let mut v101: u32;
	let mut v102: bool;
	let mut v216: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: bool;
	let mut v125: u32;
	let mut v130: u32;
	let mut v134: u32;
	let mut v140: u32;
	let mut v154: u32;
	let mut v109: bool;
	let mut v149: u32;
	'b4: {
		v2 = k;
		v15 = false;
		v16 = (0u32 < a1);
		if v16 {
			v18 = 0u32;
			'l3: loop {
				v23 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
				v24 = (((v23 as u64)) as *const u32).read_unaligned();
				(((v23 as u64)) as *mut u32).write_unaligned(((v24 & ((!4u32)))));
				v28 = any(&v2);
				if v28 {
					v32 = v18.wrapping_add(1u32);
					if v28 {
						if ((v32 < a1)) {
							v18 = v32;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v40 = any(&v2);
			if v40 {
				if v16 {
					(v43, v44) = (0u32, false);
					'l16: loop {
						'b24: {
							v46 = 1200u32.wrapping_add(16u32.wrapping_mul(v43));
							v50 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v51 = (v50 == 0u32);
							if v51 {
								v64 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v65 = (v64 > 0u32);
								v68 = v65;
								break 'b24;
							} else {
								v68 = v51;
								break 'b24;
							}
						}
						'b32: {
							if ((!v68)) {
								v59 = v44;
								break 'b32;
							} else {
								v74 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
								v75 = (((v74 as u64)) as *const u32).read_unaligned();
								if ((((v75 & 4u32)) != 0u32)) {
									v59 = v44;
									break 'b32;
								} else {
									if v40 {
										v83 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
										v88 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v83)) as u64))) as u64)) as *const u32).read_unaligned();
										v92 = (((a0.wrapping_add(((v88.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if v40 {
											if v16 {
												v95 = 0u32;
												'l55: loop {
													'b62: {
														v97 = 1200u32.wrapping_add(16u32.wrapping_mul(v95));
														v101 = (((a0.wrapping_add(((v97.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v102 = (v101 == 0u32);
														if v102 {
															v115 = (((a0.wrapping_add(((v97.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v116 = (v115 > 0u32);
															v119 = v116;
															break 'b62;
														} else {
															v119 = v102;
															break 'b62;
														}
													}
													'b67: {
														if ((!v119)) {
															break 'b67;
														} else {
															'b74: {
																v125 = (((a0.wrapping_add(((v97 as u64))) as u64)) as *const u32).read_unaligned();
																v130 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v125)) as u64))) as u64)) as *const u32).read_unaligned();
																v134 = (((a0.wrapping_add(((v130.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v134 != a3)) {
																	v140 = (((a0.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((((v140 & 4u32)) == 0u32)) {
																		break 'b67;
																	} else {
																		break 'b74;
																	}
																} else {
																	break 'b74;
																}
															}
															v109 = ieb3d7e637b5912d1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v95, v92);
															if ((!v109)) {
																break 'b67;
															} else {
																if v40 {
																	v149 = (((v74 as u64)) as *const u32).read_unaligned();
																	(((v74 as u64)) as *mut u32).write_unaligned(((v149 | 4u32)));
																	v59 = true;
																	break 'b32;
																} else {
																	break 'b67;
																}
															}
														}
													}
													if v40 {
														v154 = v95.wrapping_add(1u32);
														if v40 {
															if ((v154 < a1)) {
																v95 = v154;
																continue 'l55;
															} else {
																v59 = v44;
																break 'b32;
															}
														} else {
															v59 = v44;
															break 'b32;
														}
													} else {
														v59 = v44;
														break 'b32;
													}
												}
											} else {
												v59 = v44;
												break 'b32;
											}
										} else {
											v59 = v44;
											break 'b32;
										}
									} else {
										v59 = v44;
										break 'b32;
									}
								}
							}
						}
						if v40 {
							v162 = v43.wrapping_add(1u32);
							if v40 {
								if ((v162 < a1)) {
									(v43, v44) = (v162, v59);
									continue 'l16;
								} else {
									v53 = v59;
									break 'b13;
								}
							} else {
								v53 = v59;
								break 'b13;
							}
						} else {
							v53 = v59;
							break 'b13;
						}
					}
				} else {
					v53 = false;
					break 'b13;
				}
			} else {
				v53 = false;
				break 'b13;
			}
		}
		'b23: {
			if v40 {
				if v53 {
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v40 {
				if v40 {
					if v16 {
						(v178, v179) = (0u32, false);
						'l41: loop {
							'b54: {
								v181 = 1200u32.wrapping_add(16u32.wrapping_mul(v178));
								v184 = a0.wrapping_add(((v181.wrapping_add(8u32) as u64)));
								v185 = (((v184 as u64)) as *const u32).read_unaligned();
								if ((((v185 & 4u32)) != 0u32)) {
									v195 = (((a0.wrapping_add(((v181 as u64))) as u64)) as *const u32).read_unaligned();
									v200 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v195)) as u64))) as u64)) as *const u32).read_unaligned();
									v204 = (((a0.wrapping_add(((v200.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v204 == a4)) {
										v210 = true;
										break 'b54;
									} else {
										v210 = v179;
										break 'b54;
									}
								} else {
									v210 = v179;
									break 'b54;
								}
							}
							v211 = (((v184 as u64)) as *const u32).read_unaligned();
							(((v184 as u64)) as *mut u32).write_unaligned(((v211 & ((!4u32)))));
							if v40 {
								v216 = v178.wrapping_add(1u32);
								if v40 {
									if ((v216 < a1)) {
										(v178, v179) = (v216, v210);
										continue 'l41;
									} else {
										v176 = v210;
										break 'b31;
									}
								} else {
									v176 = v210;
									break 'b31;
								}
							} else {
								v176 = v210;
								break 'b31;
							}
						}
					} else {
						v176 = false;
						break 'b31;
					}
				} else {
					v176 = false;
					break 'b31;
				}
			} else {
				v176 = v15;
				break 'b31;
			}
		}
		return v176;
	}
}

