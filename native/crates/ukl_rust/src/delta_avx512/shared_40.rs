//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaee5afbd89c40066(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v144: R<1>;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v145: R<1>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v153: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v93 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v84) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v36, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v36, v133);
		v135 = bic_r(v36, v134);
		v136 = any(&v135);
		if v136 {
			v148 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v149 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v148);
			ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v149, v105.wrapping_add(16u64), 16u32);
			v153 = (((v105.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v153.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v159 = v102.wrapping_add(8u64);
				v160 = (((v159 as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v160);
				(((v161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v164 = (((v159 as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v164);
				(((v165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v168 = (((v159 as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v168);
				(((v169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v172 = (((v159 as u64)) as *const u32).read_unaligned();
				v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v172);
				(((v173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v176 = (((v159 as u64)) as *const u32).read_unaligned();
				v177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v176);
				(((v177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v180 = (((v159 as u64)) as *const u32).read_unaligned();
				v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v180);
				(((v181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v184 = (((v159 as u64)) as *const u32).read_unaligned();
				v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v184);
				(((v185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v188 = (((v159 as u64)) as *const u32).read_unaligned();
				v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v188);
				(((v189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v192 = (((v159 as u64)) as *const u32).read_unaligned();
				v193 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v192);
				(((v193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v196 = (((v159 as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v196);
				(((v197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v200 = (((v159 as u64)) as *const u32).read_unaligned();
				v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v200);
				(((v201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v204 = (((v159 as u64)) as *const u32).read_unaligned();
				v205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v204);
				(((v205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v208 = (((v159 as u64)) as *const u32).read_unaligned();
				v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v208);
				(((v209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v212 = (((v159 as u64)) as *const u32).read_unaligned();
				v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v212);
				(((v213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v216 = (((v159 as u64)) as *const u32).read_unaligned();
				v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v216);
				(((v217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v220 = (((v159 as u64)) as *const u32).read_unaligned();
				v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v220);
				(((v221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v224 = (((v159 as u64)) as *const u32).read_unaligned();
				v225 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v224);
				(((v225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v228 = (((v159 as u64)) as *const u32).read_unaligned();
				v229 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v228);
				(((v229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v232 = (((v159 as u64)) as *const u32).read_unaligned();
				v233 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v232);
				(((v233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v236 = (((v159 as u64)) as *const u32).read_unaligned();
				v237 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v236);
				(((v237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v240 = (((v159 as u64)) as *const u32).read_unaligned();
				v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v240);
				(((v241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v244 = (((v159 as u64)) as *const u32).read_unaligned();
				v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v244);
				(((v245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v248 = (((v159 as u64)) as *const u32).read_unaligned();
				v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v248);
				(((v249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v252 = (((v159 as u64)) as *const u32).read_unaligned();
				v253 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v252);
				(((v253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v256 = (((v159 as u64)) as *const u32).read_unaligned();
				v257 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v256);
				(((v257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v260 = (((v159 as u64)) as *const u32).read_unaligned();
				v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v260);
				(((v261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v264 = (((v159 as u64)) as *const u32).read_unaligned();
				v265 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v264);
				(((v265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v268 = (((v159 as u64)) as *const u32).read_unaligned();
				v269 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v268);
				(((v269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v272 = (((v159 as u64)) as *const u32).read_unaligned();
				v273 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v272);
				(((v273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v276 = (((v159 as u64)) as *const u32).read_unaligned();
				v277 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v276);
				(((v277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v280 = (((v159 as u64)) as *const u32).read_unaligned();
				v281 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v280);
				(((v281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v284 = (((v159 as u64)) as *const u32).read_unaligned();
				v285 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v284);
				(((v285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v288 = (((v159 as u64)) as *const u32).read_unaligned();
				v289 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v288);
				v290 = (((v159 as u64)) as *const u32).read_unaligned();
				v291 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v93, v290);
				v293 = (((v291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v289, v293);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef2f9e7b7d3d837(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf02a7dbb201c995(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf12385ddf59d1f2(cx: Cx) {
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
	i9d748a3b64711c70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf1e1768978e5810(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v88: i64;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v164: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v182: R<1>;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v201: u32;
	let mut v205: u32;
	let mut v206: bool;
	let mut v261: bool;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: bool;
	let mut v320: bool;
	let mut v222: u32;
	let mut v226: u32;
	let mut v227: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v281: u32;
	let mut v286: u32;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v370: R<1>;
	let mut v371: u32;
	let mut v247: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v329: u32;
	let mut v333: u32;
	let mut v334: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v340: u32;
	let mut v342: bool;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v372: bool;
	let mut v252: R<1>;
	let mut v254: u32;
	let mut v306: u32;
	let mut v347: bool;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v381: u32;
	let mut v385: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v415: bool;
	let mut v314: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v430: u32;
	let mut v433: u32;
	let mut v437: u32;
	let mut v441: u32;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v367: u32;
	let mut v402: u32;
	let mut v450: bool;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v600: R<1>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v474: bool;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v617: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v587: u32;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v487: u32;
	let mut v491: u32;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v506: u32;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: u32;
	let mut v634: u32;
	let mut v637: u32;
	let mut v641: u32;
	let mut v645: u32;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v653: R<1>;
	let mut v654: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v659: u64;
	let mut v661: i64;
	let mut v662: R<2>;
	let mut v664: i32;
	let mut v666: u32;
	let mut v669: i64;
	let mut v670: R<2>;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v698: bool;
	let mut v715: R<1>;
	let mut v716: u32;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v1060: u64;
	let mut v1062: u32;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: bool;
	let mut v584: u32;
	let mut v536: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v728: bool;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v1070: u64;
	let mut v547: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v1018: u32;
	let mut v561: u32;
	let mut v565: u32;
	let mut v566: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v736: u32;
	let mut v741: u32;
	let mut v745: u32;
	let mut v746: u32;
	let mut v750: u32;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v765: u32;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: u32;
	let mut v572: bool;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v581: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v796: u64;
	let mut v797: u32;
	let mut v800: R<1>;
	let mut v801: u32;
	let mut v802: R<1>;
	let mut v1015: u32;
	let mut v803: bool;
	let mut v828: bool;
	let mut v805: R<1>;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v806: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v820: u64;
	let mut v821: u32;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: u32;
	let mut v826: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v840: bool;
	let mut v936: R<1>;
	let mut v937: u32;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v888: bool;
	let mut v848: u32;
	let mut v850: R<1>;
	let mut v853: R<1>;
	let mut v940: bool;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v890: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v903: bool;
	let mut v904: R<1>;
	let mut v907: R<1>;
	let mut v860: u32;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v984: R<1>;
	let mut v985: u32;
	let mut v986: u32;
	let mut v987: bool;
	let mut v988: R<1>;
	let mut v991: R<1>;
	let mut v1007: R<1>;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: bool;
	let mut v1004: u32;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v88 = 0i64;
	v91 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3 as u64)) as *const u32).read_unaligned();
	v95 = (cx.fp as u64).wrapping_add(7936);
	v96 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v98 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	core::ptr::copy((v96 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	v101 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v101);
			v109 = a1.wrapping_add((((v101.wrapping_mul(v91) as u64)).wrapping_mul(4u64)));
			v112 = a2.wrapping_add(((v101.wrapping_mul(v93) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = a4.wrapping_add(v118);
			v120 = a5.wrapping_add(v118);
			v123 = add_r(splat(a27.wrapping_sub(v105).wrapping_mul(16u32) as u32), a28);
			v128 = (((v119.wrapping_add((((0u32.wrapping_add(v94) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v123, splat(v128 as u32));
			v130 = v129;
			v131 = bic_r(v28, v130);
			v132 = any(&v131);
			if v132 {
				'b8: {
					v135 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v136 = (v135 != 0u32);
					if v136 {
						v151 = splat(if v136 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v147 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v149 = bsl_r(v131, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v151 = v149;
						break 'b8;
					}
				}
				v152 = bsl_r(v131, v151, v129);
				v139 = v152;
				break 'b7;
			} else {
				v139 = v129;
				break 'b7;
			}
		}
		v140 = v139;
		v141 = and_r(v28, v140);
		v142 = bic_r(v28, v141);
		v143 = any(&v142);
		if v143 {
			v155 = cne_r(v123, splat(0u32 as u32));
			v156 = and_r(v142, v155);
			v157 = orr_r(v141, v156);
			v158 = bic_r(v142, v157);
			v159 = any(&v158);
			if v159 {
				v162 = (cx.fp as u64).wrapping_add(26624);
				ie33d8259c906257b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v112);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				v167 = (((v162.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v169 = (((v109.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v169);
				v171 = i6c49d3a7a9095e01(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v112);
				v173 = (((v170.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v175 = (((v170.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v177 = (((v170.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v178 = v170.wrapping_add(504u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				(v182, v183, v184) = (v158, 0u32, splat(v58 as u32));
				'l13: loop {
					'b18: {
						v185 = any(&v182);
						if v185 {
							v188 = splat(if ((v183 < v171)) { u32::MAX } else { 0 });
							v189 = and_r(v182, v188);
							v190 = any(&v189);
							if v190 {
								'b23: {
									v194 = 1200u32.wrapping_add(16u32.wrapping_mul(v183));
									v197 = (((v170.wrapping_add(((v194 as u64))) as u64)) as *const u32).read_unaligned();
									v201 = (((v170.wrapping_add(((v194.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v205 = (((v170.wrapping_add(((v194.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v206 = (v205 == 0u32);
									if v206 {
										v210 = bsl_r(v189, splat(if ((v201 > 0u32)) { u32::MAX } else { 0 }), splat(if v206 { u32::MAX } else { 0 }));
										v213 = v210;
										break 'b23;
									} else {
										v213 = splat(if v206 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v214 = v213;
									v215 = and_r(v189, v214);
									v216 = any(&v215);
									if v216 {
										'b40: {
											v222 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v197)) as u64))) as u64)) as *const u32).read_unaligned();
											v226 = (((v170.wrapping_add(((v222.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v227 = (v226 != 0u32);
											v228 = splat(if v227 { u32::MAX } else { 0 });
											v229 = and_r(v215, v228);
											v230 = any(&v229);
											if v230 {
												v247 = i685a4db45d455737(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v229, v170, v222);
												v248 = bsl_r(v229, splat(if v247 { u32::MAX } else { 0 }), splat(if v227 { u32::MAX } else { 0 }));
												v251 = v248;
												break 'b40;
											} else {
												v251 = splat(if v227 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v252 = bsl_r(v215, v251, splat(if false { u32::MAX } else { 0 }));
										v233 = v252;
										break 'b35;
									} else {
										v233 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v236 = v170.wrapping_add(((v194.wrapping_add(8u32) as u64)));
								v237 = v233;
								v238 = and_r(v189, v237);
								v239 = bic_r(v189, v237);
								v241 = bsl_r(v239, splat(0u32 as u32), bsl_r(v238, splat(1u32 as u32), v184));
								v242 = (words1(v241)[first(&v189) & 15] as u32);
								(((v236 as u64)) as *mut u32).write_unaligned(v242);
								v244 = bic_r(v189, v157);
								v245 = any(&v244);
								if v245 {
									v254 = v183.wrapping_add(1u32);
									(v182, v183, v184) = (v244, v254, v241);
									continue 'l13;
								} else {
									(v257, v258, v259, v260) = (v158, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b18;
								}
							} else {
								(v257, v258, v259, v260) = (v158, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b18;
							}
						} else {
							(v257, v258, v259, v260) = (v158, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v261 = any(&v257);
							if v261 {
								v264 = splat(if ((v258 < v171)) { u32::MAX } else { 0 });
								v265 = and_r(v257, v264);
								v266 = any(&v265);
								if v266 {
									'b36: {
										v270 = 1200u32.wrapping_add(16u32.wrapping_mul(v258));
										v273 = v170.wrapping_add(((v270.wrapping_add(8u32) as u64)));
										v274 = (((v273 as u64)) as *const u32).read_unaligned();
										v276 = (((v274 & 1u32)) != 0u32);
										if v276 {
											v281 = (((v170.wrapping_add(((v270 as u64))) as u64)) as *const u32).read_unaligned();
											v286 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v281)) as u64))) as u64)) as *const u32).read_unaligned();
											v290 = (((v170.wrapping_add(((v286.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v291 = bsl_r(v265, splat(v290 as u32), v259);
											v292 = v290;
											v293 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v265, v170, v171, v177, v292, v292);
											v294 = bsl_r(v265, splat(if v293 { u32::MAX } else { 0 }), v260);
											v295 = v293;
											v296 = bsl_r(v265, splat(if v295 { u32::MAX } else { 0 }), splat(if v276 { u32::MAX } else { 0 }));
											(v299, v300, v301) = (v296, v291, v294);
											break 'b36;
										} else {
											(v299, v300, v301) = (splat(if v276 { u32::MAX } else { 0 }), v259, v260);
											break 'b36;
										}
									}
									'b49: {
										v302 = v299;
										v303 = and_r(v265, v302);
										v304 = any(&v303);
										if v304 {
											v306 = (((v273 as u64)) as *const u32).read_unaligned();
											(((v273 as u64)) as *mut u32).write_unaligned(((v306 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v311 = bic_r(v265, v157);
									v312 = any(&v311);
									if v312 {
										v314 = v258.wrapping_add(1u32);
										(v257, v258, v259, v260) = (v311, v314, v300, v301);
										continue 'l18;
									} else {
										(v317, v318, v319) = (v158, 0u32, splat(if v71 { u32::MAX } else { 0 }));
										break 'b26;
									}
								} else {
									(v317, v318, v319) = (v158, 0u32, splat(if v71 { u32::MAX } else { 0 }));
									break 'b26;
								}
							} else {
								(v317, v318, v319) = (v158, 0u32, splat(if v71 { u32::MAX } else { 0 }));
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v320 = any(&v317);
								if v320 {
									v323 = splat(if ((v318 < v171)) { u32::MAX } else { 0 });
									v324 = and_r(v317, v323);
									v325 = any(&v324);
									if v325 {
										'b50: {
											v329 = 1200u32.wrapping_add(16u32.wrapping_mul(v318));
											v333 = (((v170.wrapping_add(((v329.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v334 = (v333 == 0u32);
											v335 = splat(if v334 { u32::MAX } else { 0 });
											v336 = and_r(v324, v335);
											v340 = (((base_on(&v336, (v170.wrapping_add(((v329.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v342 = (v334 & ((v340 > 0u32)));
											v343 = bsl_r(v324, splat(if v342 { u32::MAX } else { 0 }), v319);
											v344 = v342;
											if v344 {
												v347 = i0afe3f5d275ffc84(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v324, v170, v171, v177, v318);
												v348 = bsl_r(v324, splat(if v347 { u32::MAX } else { 0 }), splat(if v344 { u32::MAX } else { 0 }));
												v351 = v348;
												break 'b50;
											} else {
												v351 = splat(if v344 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v352 = v351;
											v353 = and_r(v324, v352);
											v354 = any(&v353);
											if v354 {
												v358 = v170.wrapping_add(((v329.wrapping_add(8u32) as u64)));
												v359 = (((v358 as u64)) as *const u32).read_unaligned();
												(((v358 as u64)) as *mut u32).write_unaligned(((v359 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v364 = bic_r(v324, v157);
										v365 = any(&v364);
										if v365 {
											v367 = v318.wrapping_add(1u32);
											(v317, v318, v319) = (v364, v367, v343);
											continue 'l26;
										} else {
											(v370, v371) = (v158, 0u32);
											break 'b39;
										}
									} else {
										(v370, v371) = (v158, 0u32);
										break 'b39;
									}
								} else {
									(v370, v371) = (v158, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v372 = any(&v370);
									if v372 {
										v375 = splat(if ((v371 < v171)) { u32::MAX } else { 0 });
										v376 = and_r(v370, v375);
										v377 = any(&v376);
										if v377 {
											'b63: {
												v381 = 1200u32.wrapping_add(16u32.wrapping_mul(v371));
												v385 = (((v170.wrapping_add(((v381.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v388 = splat(if ((((v385 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v389 = and_r(v376, v388);
												v390 = any(&v389);
												if v390 {
													(((v170.wrapping_add(((v381.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v399 = bic_r(v376, v157);
											v400 = any(&v399);
											if v400 {
												v402 = v371.wrapping_add(1u32);
												(v370, v371) = (v399, v402);
												continue 'l39;
											} else {
												(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v158, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v158, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v158, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v415 = any(&v405);
										if v415 {
											v424 = splat(if ((v406 < v171)) { u32::MAX } else { 0 });
											v425 = and_r(v405, v424);
											v426 = any(&v425);
											if v426 {
												'b76: {
													v430 = 1200u32.wrapping_add(16u32.wrapping_mul(v406));
													v433 = (((v170.wrapping_add(((v430 as u64))) as u64)) as *const u32).read_unaligned();
													v437 = (((v170.wrapping_add(((v430.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v441 = (((v170.wrapping_add(((v430.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v443 = splat(if ((v441 != 0u32)) { u32::MAX } else { 0 });
													v444 = and_r(v425, v443);
													v445 = bic_r(v425, v444);
													v446 = bic_r(v445, v157);
													v447 = any(&v446);
													if v447 {
														v450 = i64360e489692eebb(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v446, v170, v171, v177, v406);
														(v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v446, 0u32, v407, v408, v409, v410, v411, v412, v413, v414);
														'l75: loop {
															v474 = any(&v464);
															if v474 {
																v477 = splat(if ((v465 < v437)) { u32::MAX } else { 0 });
																v478 = and_r(v464, v477);
																v479 = any(&v478);
																if v479 {
																	'b101: {
																		'b97: {
																			v487 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v433.wrapping_add(v465))) as u64))) as u64)) as *const u32).read_unaligned();
																			v491 = (((v170.wrapping_add(((v487.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v493 = splat(if ((v491 == 0u32)) { u32::MAX } else { 0 });
																			v494 = and_r(v478, v493);
																			v495 = bsl_r(v494, splat(0u32 as u32), v466);
																			v496 = bic_r(v478, v494);
																			v498 = splat(if ((v491 == 2u32)) { u32::MAX } else { 0 });
																			v499 = and_r(v496, v498);
																			v500 = bsl_r(v499, splat(3u32 as u32), v495);
																			v501 = orr_r(v494, v499);
																			v502 = bic_r(v496, v501);
																			v506 = (((base_on(&v502, (v170.wrapping_add(((v487.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v508 = splat(if ((v506 == 4294967295u32)) { u32::MAX } else { 0 });
																			v509 = and_r(v502, v508);
																			v510 = bic_r(v502, v508);
																			v512 = bsl_r(v510, splat(2u32 as u32), bsl_r(v509, splat(1u32 as u32), v467));
																			v513 = bsl_r(v502, v512, v500);
																			v514 = (words1(v513)[first(&v478) & 15] as u32);
																			if v450 {
																				if ((v514 == 3u32)) {
																					(v523, v524, v525, v526, v527, v528) = (v468, v469, v470, v471, v472, v473);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v479 {
																			'b115: {
																				if ((v514 == 0u32)) {
																					v536 = bsl_r(v478, add_r(v468, splat(1u32 as u32)), v468);
																					(v540, v541, v542, v543) = (v536, v469, v470, v471);
																					break 'b115;
																				} else {
																					if ((v514 == 1u32)) {
																						v547 = bsl_r(v478, add_r(v469, splat(1u32 as u32)), v469);
																						(v540, v541, v542, v543) = (v468, v547, v470, v471);
																						break 'b115;
																					} else {
																						if ((v514 == 2u32)) {
																							v552 = bsl_r(v478, add_r(v470, splat(1u32 as u32)), v470);
																							(v540, v541, v542, v543) = (v468, v469, v552, v471);
																							break 'b115;
																						} else {
																							v555 = bsl_r(v478, add_r(v471, splat(1u32 as u32)), v471);
																							(v540, v541, v542, v543) = (v468, v469, v470, v555);
																							break 'b115;
																						}
																					}
																				}
																			}
																			if ((v514 == 2u32)) {
																				'b132: {
																					v561 = (((v170.wrapping_add(((v487.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v565 = (((v170.wrapping_add(((v487.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v566 = (v561 == v565);
																					v567 = splat(if v566 { u32::MAX } else { 0 });
																					v568 = bic_r(v478, v567);
																					v569 = any(&v568);
																					if v569 {
																						v572 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v568, v170, v171, v177, v561, v565);
																						v573 = bsl_r(v568, splat(if v572 { u32::MAX } else { 0 }), splat(if v566 { u32::MAX } else { 0 }));
																						v576 = v573;
																						break 'b132;
																					} else {
																						v576 = splat(if v566 { u32::MAX } else { 0 });
																						break 'b132;
																					}
																				}
																				v577 = bsl_r(v478, v576, v472);
																				v578 = (words1(v577)[first(&v478) & 15] != 0);
																				if v578 {
																					v581 = bsl_r(v478, add_r(v473, splat(1u32 as u32)), v473);
																					(v523, v524, v525, v526, v527, v528) = (v540, v541, v542, v543, v577, v581);
																					break 'b101;
																				} else {
																					(v523, v524, v525, v526, v527, v528) = (v540, v541, v542, v543, v577, v473);
																					break 'b101;
																				}
																			} else {
																				(v523, v524, v525, v526, v527, v528) = (v540, v541, v542, v543, v472, v473);
																				break 'b101;
																			}
																		} else {
																			(v523, v524, v525, v526, v527, v528) = (v468, v469, v470, v471, v472, v473);
																			break 'b101;
																		}
																	}
																	v529 = bic_r(v478, v157);
																	v530 = any(&v529);
																	if v530 {
																		v584 = v465.wrapping_add(1u32);
																		(v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v529, v584, v513, v512, v523, v524, v525, v526, v527, v528);
																		continue 'l75;
																	} else {
																		(v453, v454, v455, v456, v457, v458, v459, v460) = (v513, v512, v523, v524, v525, v526, v527, v528);
																		break 'b76;
																	}
																} else {
																	(v453, v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472, v473);
																	break 'b76;
																}
															} else {
																(v453, v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472, v473);
																break 'b76;
															}
														}
													} else {
														(v453, v454, v455, v456, v457, v458, v459, v460) = (v407, v408, v409, v410, v411, v412, v413, v414);
														break 'b76;
													}
												}
												v461 = bic_r(v425, v157);
												v462 = any(&v461);
												if v462 {
													v587 = v406.wrapping_add(1u32);
													(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v461, v587, v453, v454, v455, v456, v457, v458, v459, v460);
													continue 'l53;
												} else {
													(v417, v418, v419, v420, v421) = (v455, v456, v457, v460, v458);
													break 'b66;
												}
											} else {
												(v417, v418, v419, v420, v421) = (v409, v410, v411, v414, v412);
												break 'b66;
											}
										} else {
											(v417, v418, v419, v420, v421) = (v409, v410, v411, v414, v412);
											break 'b66;
										}
									}
									if v159 {
										v591 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v417));
										v593 = add_r(v591, mul_r(splat(4u32 as u32), v418));
										v595 = add_r(v593, mul_r(splat(4u32 as u32), v419));
										(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616) = (v158, 0u32, splat(0u32 as u32), splat64(v88 as u64), splat64(v88 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32), v420, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v617 = any(&v598);
												if v617 {
													v628 = splat(if ((v599 < v171)) { u32::MAX } else { 0 });
													v629 = and_r(v598, v628);
													v630 = any(&v629);
													if v630 {
														'b98: {
															v634 = 1200u32.wrapping_add(16u32.wrapping_mul(v599));
															v637 = (((v170.wrapping_add(((v634 as u64))) as u64)) as *const u32).read_unaligned();
															v641 = (((v170.wrapping_add(((v634.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v645 = (((v170.wrapping_add(((v634.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v647 = splat(if ((v645 != 0u32)) { u32::MAX } else { 0 });
															v648 = and_r(v629, v647);
															v649 = any(&v648);
															if v649 {
																v653 = bsl_r(v648, add_r(v600, splat(1u32 as u32)), v600);
																v654 = (cx.fp as u64).wrapping_add(45568);
																core::ptr::copy((v95 as u64) as *const u8, (v654 as u64) as *mut u8, 176);
																v656 = ic52a541b0b1835ca(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v167, v599);
																v657 = (cx.fp as u64).wrapping_add(51968);
																ie730fe2d3e71e2a2(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v656);
																v659 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v659 as u64) as *const u8, (v657 as u64) as *mut u8, 80);
																v661 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v657, v599, 0u32);
																v662 = bsl_w(v648, splat64(v661 as u64), v601);
																v664 = (words1((lo::<1, 2>(v662)))[first(&v648) & 15] as i32);
																core::ptr::copy((v95 as u64) as *const u8, (v654 as u64) as *mut u8, 176);
																v666 = ic52a541b0b1835ca(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v167, v599);
																ie730fe2d3e71e2a2(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v666);
																core::ptr::copy((v659 as u64) as *const u8, (v657 as u64) as *mut u8, 80);
																v669 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v657, v599, 1u32);
																v670 = bsl_w(v648, splat64(v669 as u64), v602);
																v672 = (words1((lo::<1, 2>(v670)))[first(&v648) & 15] as u32);
																v673 = ceq_r(v603, splat(0u32 as u32));
																v675 = orr_r(v673, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v664 as u32).0[r]), vreinterpretq_s32_u32(v604.0[r])))));
																v676 = ceq_r(splat(v664 as u32), v604);
																v680 = orr_r(v675, and_r(v676, clt_r(splat(v672 as u32), v605)));
																v681 = and_r(v648, v680);
																v682 = bsl_r(v681, splat(v664 as u32), v604);
																v683 = bsl_r(v681, splat(v672 as u32), v605);
																v684 = bsl_r(v681, splat(v645 as u32), v603);
																(v687, v688, v689, v690, v691, v692, v693) = (v648, v653, v662, v670, v684, v682, v683);
																break 'b98;
															} else {
																(v687, v688, v689, v690, v691, v692, v693) = (v60, v600, v601, v602, v603, v604, v605);
																break 'b98;
															}
														}
														'b112: {
															v694 = bic_r(v629, v687);
															v695 = bic_r(v694, v157);
															v696 = any(&v695);
															if v696 {
																v698 = i64360e489692eebb(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v695, v170, v171, v177, v599);
																(v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v695, 0u32, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616);
																'l111: loop {
																	v728 = any(&v715);
																	if v728 {
																		v731 = splat(if ((v716 < v641)) { u32::MAX } else { 0 });
																		v732 = and_r(v715, v731);
																		v733 = any(&v732);
																		if v733 {
																			'b138: {
																				'b135: {
																					v736 = v637.wrapping_add(v716);
																					v741 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v736)) as u64))) as u64)) as *const u32).read_unaligned();
																					v745 = (((v170.wrapping_add(((v741.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v746 = v741.wrapping_add(48u32);
																					v750 = (((v170.wrapping_add(((v741.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v752 = splat(if ((v750 == 0u32)) { u32::MAX } else { 0 });
																					v753 = and_r(v732, v752);
																					v754 = bsl_r(v753, splat(0u32 as u32), v717);
																					v755 = bic_r(v732, v753);
																					v757 = splat(if ((v750 == 2u32)) { u32::MAX } else { 0 });
																					v758 = and_r(v755, v757);
																					v759 = bsl_r(v758, splat(3u32 as u32), v754);
																					v760 = orr_r(v753, v758);
																					v761 = bic_r(v755, v760);
																					v765 = (((base_on(&v761, (v170.wrapping_add(((v741.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v767 = splat(if ((v765 == 4294967295u32)) { u32::MAX } else { 0 });
																					v768 = and_r(v761, v767);
																					v769 = bic_r(v761, v767);
																					v771 = bsl_r(v769, splat(2u32 as u32), bsl_r(v768, splat(1u32 as u32), v718));
																					v772 = bsl_r(v761, v771, v759);
																					v773 = (words1(v772)[first(&v732) & 15] as u32);
																					if v698 {
																						if ((v773 == 3u32)) {
																							(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v719, v720, v721, v722, v723, v724, v725, v726, v727);
																							break 'b138;
																						} else {
																							break 'b135;
																						}
																					} else {
																						break 'b135;
																					}
																				}
																				if v733 {
																					v796 = v170.wrapping_add(((v741.wrapping_add(8u32) as u64)));
																					v797 = (((v796 as u64)) as *const u32).read_unaligned();
																					(v800, v801, v802) = (v732, 0u32, splat(4294967295u32 as u32));
																					'l143: loop {
																						'b148: {
																							v803 = any(&v800);
																							if v803 {
																								'b149: {
																									v828 = (v801 < 8u32);
																									if v828 {
																										v832 = bsl_r(v800, ceq_r(v802, splat(4294967295u32 as u32)), splat(if v828 { u32::MAX } else { 0 }));
																										v835 = v832;
																										break 'b149;
																									} else {
																										v835 = splat(if v828 { u32::MAX } else { 0 });
																										break 'b149;
																									}
																								}
																								v836 = v835;
																								v837 = and_r(v800, v836);
																								v838 = any(&v837);
																								if v838 {
																									'b162: {
																										v840 = (v797 != 0u32);
																										if v840 {
																											v848 = (((v170.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v801))) as u64))) as u64)) as *const u32).read_unaligned();
																											v850 = bsl_r(v837, splat(if ((v848 == v797)) { u32::MAX } else { 0 }), splat(if v840 { u32::MAX } else { 0 }));
																											v853 = v850;
																											break 'b162;
																										} else {
																											v853 = splat(if v840 { u32::MAX } else { 0 });
																											break 'b162;
																										}
																									}
																									v854 = v853;
																									v855 = and_r(v837, v854);
																									v856 = bsl_r(v855, splat(v801 as u32), v802);
																									v857 = bic_r(v837, v157);
																									v858 = any(&v857);
																									if v858 {
																										v860 = v801.wrapping_add(1u32);
																										(v800, v801, v802) = (v857, v860, v856);
																										continue 'l143;
																									} else {
																										v805 = v856;
																										break 'b148;
																									}
																								} else {
																									v805 = v802;
																									break 'b148;
																								}
																							} else {
																								v805 = v802;
																								break 'b148;
																							}
																						}
																						'b154: {
																							v806 = bic_r(v732, v157);
																							if any(&v806) { (((v170.wrapping_add(((v741.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v805)[last(&v806)] as u32)); }
																							v811 = ceq_r(v805, splat(4294967295u32 as u32));
																							v812 = (v773 == 0u32);
																							v814 = and_r(v811, splat(if v812 { u32::MAX } else { 0 }));
																							v815 = and_r(v806, v814);
																							v817 = bsl_r(v815, add_r(v719, splat(1u32 as u32)), v719);
																							v820 = v170.wrapping_add(((v741.wrapping_add(28u32) as u64)));
																							v821 = (((base_on(&v806, (v820 as u64)) as u64)) as *const u32).read_unaligned();
																							v823 = cgt_r(splat(v821 as u32), v720);
																							v824 = and_r(v806, v823);
																							v825 = (((base_on(&v824, (v820 as u64)) as u64)) as *const u32).read_unaligned();
																							v826 = bsl_r(v824, splat(v825 as u32), v720);
																							if v812 {
																								v864 = bsl_r(v806, add_r(v721, splat(1u32 as u32)), v721);
																								v866 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v721));
																								{ let i = words1(v866); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v873, v874, v875, v876, v877, v878) = (v864, v722, v723, v724, v725, v726);
																								break 'b154;
																							} else {
																								if ((v773 == 1u32)) {
																									v881 = bsl_r(v806, add_r(v722, splat(1u32 as u32)), v722);
																									v883 = add_r(v591, mul_r(splat(4u32 as u32), v722));
																									{ let i = words1(v883); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v873, v874, v875, v876, v877, v878) = (v721, v881, v723, v724, v725, v726);
																									break 'b154;
																								} else {
																									'b167: {
																										v888 = (v773 == 2u32);
																										if v888 {
																											'b173: {
																												v895 = (((base_on(&v806, (v170.wrapping_add(((v746.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v896 = (((base_on(&v806, (v796 as u64)) as u64)) as *const u32).read_unaligned();
																												v897 = (v895 == v896);
																												v898 = splat(if v897 { u32::MAX } else { 0 });
																												v899 = bic_r(v806, v898);
																												v900 = any(&v899);
																												if v900 {
																													v903 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v899, v170, v171, v177, v895, v896);
																													v904 = bsl_r(v899, splat(if v903 { u32::MAX } else { 0 }), splat(if v897 { u32::MAX } else { 0 }));
																													v907 = v904;
																													break 'b173;
																												} else {
																													v907 = splat(if v897 { u32::MAX } else { 0 });
																													break 'b173;
																												}
																											}
																											v908 = bsl_r(v806, v907, v723);
																											v909 = (words1(v908)[first(&v806) & 15] != 0);
																											if v909 {
																												v912 = bsl_r(v806, add_r(v724, splat(1u32 as u32)), v724);
																												v914 = add_r(v593, mul_r(splat(4u32 as u32), v724));
																												{ let i = words1(v914); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v873, v874, v875, v876, v877, v878) = (v721, v722, v908, v912, v725, v726);
																												break 'b154;
																											} else {
																												v890 = v908;
																												break 'b167;
																											}
																										} else {
																											v890 = v723;
																											break 'b167;
																										}
																									}
																									if v888 {
																										v921 = bsl_r(v806, add_r(v725, splat(1u32 as u32)), v725);
																										v923 = add_r(v593, mul_r(splat(4u32 as u32), v725));
																										{ let i = words1(v923); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v873, v874, v875, v876, v877, v878) = (v721, v722, v890, v724, v921, v726);
																										break 'b154;
																									} else {
																										v929 = bsl_r(v806, add_r(v726, splat(1u32 as u32)), v726);
																										v931 = add_r(v595, mul_r(splat(4u32 as u32), v726));
																										{ let i = words1(v931); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v873, v874, v875, v876, v877, v878) = (v721, v722, v890, v724, v725, v929);
																										break 'b154;
																									}
																								}
																							}
																						}
																						(v936, v937, v938, v939) = (v806, 0u32, splat(v746 as u32), v727);
																						'l159: loop {
																							'b172: {
																								v940 = any(&v936);
																								if v940 {
																									v946 = splat(if ((v937 < v745)) { u32::MAX } else { 0 });
																									v947 = and_r(v936, v946);
																									v948 = any(&v947);
																									if v948 {
																										'b182: {
																											v953 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v938), 1);
																											v954 = add_r(v938, splat(4u32 as u32));
																											v957 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v954), 1);
																											v958 = add_r(v938, splat(8u32 as u32));
																											v961 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v958), 1);
																											v962 = add_r(v938, splat(12u32 as u32));
																											v965 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v962), 1);
																											v966 = add_r(v938, splat(28u32 as u32));
																											v969 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v966), 1);
																											v970 = cne_r(v953, splat(5u32 as u32));
																											v972 = and_r(v970, cne_r(v953, splat(7u32 as u32)));
																											v975 = and_r(v972, ceq_r(and_r(v965, splat(255u32 as u32)), splat(255u32 as u32)));
																											v977 = and_r(v975, cne_r(v969, splat(0u32 as u32)));
																											v978 = v977;
																											v979 = and_r(v947, v978);
																											v980 = any(&v979);
																											if v980 {
																												v984 = orr_r(v961, R(core::array::from_fn(|r| vshlq_u32(v969.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v985 = (words1(v957)[first(&v979) & 15] as u32);
																												v986 = (words1(v984)[first(&v979) & 15] as u32);
																												v987 = i6920af7e99f88e69(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v979, v170, v173, v175, v985, v986);
																												v988 = bsl_r(v979, splat(if v987 { u32::MAX } else { 0 }), v977);
																												v991 = v988;
																												break 'b182;
																											} else {
																												v991 = v977;
																												break 'b182;
																											}
																										}
																										v992 = v991;
																										v993 = and_r(v947, v992);
																										v995 = bsl_r(v993, add_r(v939, splat(1u32 as u32)), v939);
																										v1000 = bsl_r(v947, add_r(v938, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v961)))), v938);
																										v1001 = bic_r(v947, v157);
																										v1002 = any(&v1001);
																										if v1002 {
																											v1004 = v937.wrapping_add(1u32);
																											(v936, v937, v938, v939) = (v1001, v1004, v1000, v995);
																											continue 'l159;
																										} else {
																											(v942, v943) = (v1000, v995);
																											break 'b172;
																										}
																									} else {
																										(v942, v943) = (v938, v939);
																										break 'b172;
																									}
																								} else {
																									(v942, v943) = (v938, v939);
																									break 'b172;
																								}
																							}
																							if v698 {
																								v1007 = add_r(v942, splat(12u32 as u32));
																								v1009 = add64(splat64(v170 as u64), cat_w(v1007, R([vdupq_n_u32(0); 1])));
																								v1010 = ld_u32(base_on(&v806, 0u64.wrapping_add((v170 as u64))), ix_on(v806, v1007), 1);
																								{ let i = words1(v1007); stj_u32(v806, orr_r(v1010, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v817, v826, v873, v874, v875, v876, v877, v878, v943);
																								break 'b138;
																							} else {
																								(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v817, v826, v873, v874, v875, v876, v877, v878, v943);
																								break 'b138;
																							}
																						}
																					}
																				} else {
																					(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v719, v720, v721, v722, v723, v724, v725, v726, v727);
																					break 'b138;
																				}
																			}
																			v791 = bic_r(v732, v157);
																			v792 = any(&v791);
																			if v792 {
																				v1015 = v716.wrapping_add(1u32);
																				(v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v791, v1015, v772, v771, v782, v783, v784, v785, v786, v787, v788, v789, v790);
																				continue 'l111;
																			} else {
																				(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v772, v771, v782, v783, v784, v785, v786, v787, v788, v789, v790);
																				break 'b112;
																			}
																		} else {
																			(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
																			break 'b112;
																		}
																	} else {
																		(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
																		break 'b112;
																	}
																}
															} else {
																(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616);
																break 'b112;
															}
														}
														v712 = bic_r(v629, v157);
														v713 = any(&v712);
														if v713 {
															v1018 = v599.wrapping_add(1u32);
															(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616) = (v712, v1018, v688, v689, v690, v691, v692, v693, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711);
															continue 'l77;
														} else {
															(v619, v620, v621, v622, v623, v624, v625) = (v711, v688, v704, v703, v691, v692, v693);
															break 'b88;
														}
													} else {
														(v619, v620, v621, v622, v623, v624, v625) = (v616, v600, v609, v608, v603, v604, v605);
														break 'b88;
													}
												} else {
													(v619, v620, v621, v622, v623, v624, v625) = (v616, v600, v609, v608, v603, v604, v605);
													break 'b88;
												}
											}
											if v159 {
												'b106: {
													(((v170.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v158)] as u32));
													(((v170.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v158)] as u32));
													(((v170.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v621)[last(&v158)] as u32));
													(((v170.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v417)[last(&v158)] as u32));
													(((v178 as u64)) as *mut u32).write_unaligned(v179);
													(((v170.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v158)] as u32));
													(((v170.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v591)[last(&v158)] as u32));
													(((v170.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v158)] as u32));
													(((v170.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v593)[last(&v158)] as u32));
													(((v170.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v158)] as u32));
													(((v170.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v158)] as u32));
													(((v170.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v622)[last(&v158)] as u32));
													(((v170.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v158)] as u32));
													v1047 = cne_r(v623, splat(0u32 as u32));
													v1048 = and_r(v158, v1047);
													v1049 = any(&v1048);
													if v1049 {
														(((v170.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v623)[last(&v1048)] as u32));
														(((v170.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v624)[last(&v1048)] as i32));
														(((v170.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v625)[last(&v1048)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v1060 = v120.wrapping_add(408u64);
												v1062 = (((v170.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1060 as u64)) as *mut u32).write_unaligned(v1062.wrapping_sub(320u32));
												v1066 = cne_r(v620, splat(0u32 as u32));
												v1067 = and_r(v158, v1066);
												v1068 = any(&v1067);
												if v1068 {
													v1070 = v120.wrapping_add(360u64);
													(((v1070 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v623))[last(&v1067)] as u32));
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
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf315639f9f57e38(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `killed_above`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf44c36a8c435220(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: u32;
	'b4: {
		v2 = k;
		v12 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v13 = ifc5c03f7b07d49f5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, 0u32, splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = i774f3feb8c5a8324(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, add64(a0, splat64((((v25 as u64)).wrapping_mul(80u64)) as u64)), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf50a313f1e82a51(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf7136aa0898a3d3(cx: Cx) {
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
	i00e7c9d012642ed8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf8deaeb4d05bcc2(cx: Cx) {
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
	i5a576af8ca64e1bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafccebb83d1fae48(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v41: R<1>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i84f43b044f1c257b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, splat(a1 as u32), 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
	(v29, v30, v31, v32, v33, v34, v35, v36) = (v3, v27, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v37 = any(&v29);
			if v37 {
				v45 = cne_r(v30, splat(4294967295u32 as u32));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					(v52, v53, v54, v55) = (v46, 1u32, splat(if true { u32::MAX } else { 0 }), v31);
					'l7: loop {
						'b12: {
							v56 = any(&v52);
							if v56 {
								'b13: {
									v68 = (v53 < 4u32);
									if v68 {
										v71 = bsl_r(v52, v54, splat(if v68 { u32::MAX } else { 0 }));
										v74 = v71;
										break 'b13;
									} else {
										v74 = splat(if v68 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v75 = v74;
								v76 = and_r(v52, v75);
								v77 = any(&v76);
								if v77 {
									v79 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v89 = lda_u64(add64(a2, splat64((((v53 as u64)).wrapping_mul(8u64)) as u64)), v76);
									v91 = bsl_r(v76, eq64(v85, v89), v54);
									v92 = bic_r(v76, v32);
									v93 = any(&v92);
									if v93 {
										v96 = v53.wrapping_add(1u32);
										(v52, v53, v54, v55) = (v92, v96, v91, v85);
										continue 'l7;
									} else {
										(v58, v59) = (v91, v85);
										break 'b12;
									}
								} else {
									(v58, v59) = (v54, v55);
									break 'b12;
								}
							} else {
								(v58, v59) = (v54, v55);
								break 'b12;
							}
						}
						'b18: {
							v60 = bic_r(v46, v32);
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								sta_u32(a3, v65, (lo::<1, 2>(v105)));
								v108 = add64(a3, splat64(4u64 as u64));
								v109 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								sta_u32(v108, v65, (lo::<1, 2>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								sta_u32(v116, v65, (lo::<1, 2>(v121)));
								v124 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v36);
								v125 = orr_r(v32, v65);
								(v128, v129, v130, v131, v132) = (v125, v105, v113, v121, v124);
								break 'b18;
							} else {
								(v128, v129, v130, v131, v132) = (v32, v33, v34, v35, v36);
								break 'b18;
							}
						}
						v133 = bic_r(v46, v128);
						v134 = any(&v133);
						if v134 {
							v136 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
							(v29, v30, v31, v32, v33, v34, v35, v36) = (v133, v136, v59, v128, v129, v130, v131, v132);
							continue 'l1;
						} else {
							(v39, v40) = (v128, v132);
							break 'b6;
						}
					}
				} else {
					(v39, v40) = (v32, v36);
					break 'b6;
				}
			} else {
				(v39, v40) = (v32, v36);
				break 'b6;
			}
		}
		v41 = bic_r(v3, v39);
		return bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
	}
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib020ccc103560b20(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v119 = v67.wrapping_add(8u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v120);
				v123 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, ((v123 as u32)));
				ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v121, v125);
				v127 = (((v119 as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v127);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v58, v129);
				v132 = (((v130.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v128, v132);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

