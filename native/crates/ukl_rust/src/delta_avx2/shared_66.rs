//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7ecf08911b76eb4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v111: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v139: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v140: R<1>;
	let mut v142: u64;
	let mut v143: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v166: u32;
	let mut v171: u64;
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
	let mut v292: u32;
	let mut v293: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v305: u64;
	v36 = k;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (cx.fp as u64).wrapping_add(7936);
	v82 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v84 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v88 = (((v82.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v89 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v89 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v93 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v89);
			v97 = a1.wrapping_add((((v89.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v100 = a2.wrapping_add(((v89.wrapping_mul(v79) as u64)));
			v106 = ((v89.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = a4.wrapping_add(v106);
			v108 = a5.wrapping_add(v106);
			v111 = add_r(splat(a27.wrapping_sub(v93).wrapping_mul(8u32) as u32), a28);
			v116 = (((v107.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v111, splat(v116 as u32));
			v118 = v117;
			v119 = bic_r(v36, v118);
			v120 = any(&v119);
			if v120 {
				'b8: {
					v123 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v124 = (v123 != 0u32);
					if v124 {
						v139 = splat(if v124 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v135 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v137 = bsl_r(v119, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
						v139 = v137;
						break 'b8;
					}
				}
				v140 = bsl_r(v119, v139, v117);
				v127 = v140;
				break 'b7;
			} else {
				v127 = v117;
				break 'b7;
			}
		}
		v128 = v127;
		v129 = and_r(v36, v128);
		v130 = bic_r(v36, v129);
		v131 = any(&v130);
		if v131 {
			'b13: {
				v142 = v100.wrapping_add(56u64);
				v143 = (((v142 as u64)) as *const u32).read_unaligned();
				if ((((v143.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v149 = v97.wrapping_add(8u64);
					v150 = (((v149 as u64)) as *const u32).read_unaligned();
					v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v150);
					v153 = (((v100.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, ((v153 as u32)));
					ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v151, v155);
					v157 = (((v149 as u64)) as *const u32).read_unaligned();
					v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v157);
					v159 = (((v149 as u64)) as *const u32).read_unaligned();
					v160 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v88, v159);
					v162 = (((v160.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v158, v162);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v166 = (((v142 as u64)) as *const u32).read_unaligned();
			if ((((v166.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v171 = v97.wrapping_add(16u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v172);
				(((v173.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v176 = (((v171 as u64)) as *const u32).read_unaligned();
				v177 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v176);
				(((v177.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v180 = (((v171 as u64)) as *const u32).read_unaligned();
				v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v180);
				(((v181.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v184 = (((v171 as u64)) as *const u32).read_unaligned();
				v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v184);
				(((v185.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v188 = (((v171 as u64)) as *const u32).read_unaligned();
				v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v188);
				(((v189.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v192 = (((v171 as u64)) as *const u32).read_unaligned();
				v193 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v192);
				(((v193.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v196 = (((v171 as u64)) as *const u32).read_unaligned();
				v197 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v196);
				(((v197.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v200 = (((v171 as u64)) as *const u32).read_unaligned();
				v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v200);
				(((v201.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v204 = (((v171 as u64)) as *const u32).read_unaligned();
				v205 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v204);
				(((v205.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v208 = (((v171 as u64)) as *const u32).read_unaligned();
				v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v208);
				(((v209.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v212 = (((v171 as u64)) as *const u32).read_unaligned();
				v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v212);
				(((v213.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v216 = (((v171 as u64)) as *const u32).read_unaligned();
				v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v216);
				(((v217.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v220 = (((v171 as u64)) as *const u32).read_unaligned();
				v221 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v220);
				(((v221.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v224 = (((v171 as u64)) as *const u32).read_unaligned();
				v225 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v224);
				(((v225.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v228 = (((v171 as u64)) as *const u32).read_unaligned();
				v229 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v228);
				(((v229.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v232 = (((v171 as u64)) as *const u32).read_unaligned();
				v233 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v232);
				(((v233.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v236 = (((v171 as u64)) as *const u32).read_unaligned();
				v237 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v236);
				(((v237.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v240 = (((v171 as u64)) as *const u32).read_unaligned();
				v241 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v240);
				(((v241.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v244 = (((v171 as u64)) as *const u32).read_unaligned();
				v245 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v244);
				(((v245.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v248 = (((v171 as u64)) as *const u32).read_unaligned();
				v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v248);
				(((v249.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v252 = (((v171 as u64)) as *const u32).read_unaligned();
				v253 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v252);
				(((v253.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v256 = (((v171 as u64)) as *const u32).read_unaligned();
				v257 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v256);
				(((v257.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v260 = (((v171 as u64)) as *const u32).read_unaligned();
				v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v260);
				(((v261.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v264 = (((v171 as u64)) as *const u32).read_unaligned();
				v265 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v264);
				(((v265.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v268 = (((v171 as u64)) as *const u32).read_unaligned();
				v269 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v268);
				(((v269.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v272 = (((v171 as u64)) as *const u32).read_unaligned();
				v273 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v272);
				(((v273.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v276 = (((v171 as u64)) as *const u32).read_unaligned();
				v277 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v276);
				(((v277.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v280 = (((v171 as u64)) as *const u32).read_unaligned();
				v281 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v280);
				(((v281.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v284 = (((v171 as u64)) as *const u32).read_unaligned();
				v285 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v284);
				(((v285.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v288 = (((v171 as u64)) as *const u32).read_unaligned();
				v289 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v288);
				(((v289.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v292 = (((v171 as u64)) as *const u32).read_unaligned();
				v293 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v292);
				(((v293.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v296 = (((v171 as u64)) as *const u32).read_unaligned();
				v297 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v296);
				(((v297.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v300 = (((v171 as u64)) as *const u32).read_unaligned();
				v301 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v300);
				v302 = (((v171 as u64)) as *const u32).read_unaligned();
				v303 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v88, v302);
				v305 = (((v303.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v301, v305);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7ff883d5140cf7b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v58: u32;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v94: R<1>;
	let mut v98: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words1(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words1(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words1(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words1(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 1])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words1(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i4c72cdd3d56186bc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i618fc63274832862(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i618fc63274832862(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8216860ca43c4a0(cx: Cx) {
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
	i27dedf80224d329d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8cd27a67552f95b(cx: Cx) {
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
	if6074629b98817c7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_args`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie944d5f6ef812292(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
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
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i41de265baa496b53(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ic33c0990f38c0725(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i8b0a9eb02717ac3f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, v51, v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = if3f4261777e04bb3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = lda_u64(v17, v71);
						v75 = lda_u64(v17, v71);
						v76 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v74, v19, v75, v24);
						v77 = lda_u64(v17, v71);
						v78 = lda_u64(v17, v71);
						v79 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v77, v19, v78, a4);
						v81 = clt_r(v76, v79);
						v82 = bic_r(v71, v81);
						v83 = bsl_r(v82, splat(4294967295u32 as u32), v76);
						(v23, v24, v25, v26, v27) = (v71, v83, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie980564791373f69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9d31bc8925894b5(cx: Cx) {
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
	i6b9bf8ea6e5285ea(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e5f289b24fbfae(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v35: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: bool;
	let mut v76: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v163: bool;
	let mut v117: u64;
	let mut v125: u64;
	let mut v128: u64;
	let mut v167: u32;
	let mut v171: bool;
	let mut v174: u32;
	let mut v133: u32;
	let mut v135: u64;
	let mut v137: u64;
	let mut v146: i64;
	let mut v159: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v189: bool;
	let mut v192: bool;
	let mut v195: u8;
	let mut v196: u32;
	let mut v198: u64;
	let mut v202: bool;
	let mut v205: bool;
	let mut v181: u32;
	let mut v185: u32;
	let mut v182: u32;
	let mut v183: bool;
	let mut v186: u32;
	let mut v209: u32;
	let mut v210: bool;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v213: bool;
	let mut v216: bool;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: u32;
	let mut v220: u8;
	let mut v221: u32;
	let mut v223: u64;
	let mut v229: bool;
	let mut v232: bool;
	let mut v265: u64;
	let mut v267: u64;
	let mut v268: bool;
	let mut v303: u32;
	let mut v299: u64;
	let mut v301: u32;
	let mut v257: u64;
	let mut v261: u64;
	let mut v470: u32;
	let mut v270: u64;
	let mut v271: i64;
	let mut v272: u64;
	let mut v274: u64;
	let mut v278: u64;
	let mut v280: i64;
	let mut v286: u32;
	let mut v288: u64;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v306: u32;
	let mut v307: R<1>;
	let mut v463: u32;
	let mut v464: u32;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: u32;
	let mut v313: bool;
	let mut v466: u32;
	let mut v467: i32;
	let mut v441: u32;
	let mut v317: bool;
	let mut v319: bool;
	let mut v481: u32;
	let mut v484: u32;
	let mut v485: u32;
	let mut v444: bool;
	let mut v326: u32;
	let mut v327: bool;
	let mut v330: bool;
	let mut v333: u32;
	let mut v334: bool;
	let mut v337: bool;
	let mut v447: u32;
	let mut v449: bool;
	let mut v452: bool;
	let mut v331: i32;
	let mut v321: i32;
	let mut v338: i32;
	let mut v322: bool;
	let mut v323: u32;
	let mut v324: bool;
	let mut v364: bool;
	let mut v340: u32;
	let mut v358: bool;
	let mut v341: u64;
	let mut v345: u16;
	let mut v346: u32;
	let mut v348: u64;
	let mut v354: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<1>;
	let mut v368: u32;
	let mut v385: R<1>;
	let mut v383: bool;
	let mut v371: u32;
	let mut v372: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v375: bool;
	let mut v378: bool;
	let mut v433: u32;
	let mut v393: R<1>;
	let mut v418: u32;
	let mut v404: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v405: u64;
	let mut v412: u32;
	let mut v416: R<1>;
	let mut v400: i64;
	let mut v402: u64;
	let mut v424: u32;
	let mut v427: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v52 = (cx.fp as u64).wrapping_add(512);
	v53 = (cx.fp as u64).wrapping_add(3072);
	iafc944be096e2c34(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
	v55 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 80);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 80);
	v59 = (((v53.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v61 = (((v53.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v63 = (((v53.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v65 = (((v53.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v67 = (((v53.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v69 = (((v53.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v71 = (((v53.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v73 = (((v53.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v75 = ((((v53.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v76 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v76 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v71);
	v82 = a0.wrapping_add(328u64);
	(((v82 as u64)) as *mut u32).write_unaligned(v67);
	v84 = a0.wrapping_add(332u64);
	(((v84 as u64)) as *mut u32).write_unaligned(v69);
	v86 = a0.wrapping_add(320u64);
	(((v86 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v69 == v67)) {
		return ;
	} else {
		'b7: {
			v91 = a0.wrapping_add(304u64);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v92 == 0u32)) {
				v96 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
				if ((v96 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v75 {
			v103 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v103 == 0u32)) {
				return ;
			} else {
				'b19: {
					v110 = a0.wrapping_add(280u64);
					v111 = (((v110 as u64)) as *const u64).read_unaligned();
					if ((((((v111.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v117 = (((v110 as u64)) as *const u64).read_unaligned();
						v125 = (((v59.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v117.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v128 = v125;
						break 'b19;
					} else {
						v128 = 0u64;
						break 'b19;
					}
				}
				if ((v128 == 0u64)) {
					return ;
				} else {
					v133 = (((v59.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v86 as u64)) as *mut u32).write_unaligned(3u32);
					v135 = a0.wrapping_add(344u64);
					v137 = (((v128 as u64)) as u64);
					(((v135 as u64)) as *mut u64).write_unaligned(v137.wrapping_add(4u64.wrapping_mul((((v133 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v146 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, 0u32);
					v159 = (((v59.wrapping_add(((v128.wrapping_add(((4u32.wrapping_mul(((((((((((((v146 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v133))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v159);
					(((v84 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			}
		} else {
			'b18: {
				v106 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v106 != 0u32)) {
					v163 = ifea84c891e28e901(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
					if ((!v163)) {
						v167 = (((v82 as u64)) as *const u32).read_unaligned();
						(((v84 as u64)) as *mut u32).write_unaligned(v167);
						return ;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v171 = i7db28ec1e76b30d4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, v52);
			if v171 {
				return ;
			} else {
				v174 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v174 == 0u32)) {
					return ;
				} else {
					'b28: {
						v178 = (((v91 as u64)) as *const u32).read_unaligned();
						v179 = (0u32 < v178);
						if v179 {
							v189 = (0u32 < v73);
							v192 = v189;
							break 'b28;
						} else {
							v192 = v179;
							break 'b28;
						}
					}
					'b31: {
						if v192 {
							v195 = (((v61.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v196 = (v195 as u32);
							v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v202 = (v196 == ((((v198.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v205 = v202;
							break 'b31;
						} else {
							v205 = v192;
							break 'b31;
						}
					}
					'b35: {
						if v205 {
							v181 = 0u32;
							'l34: loop {
								v182 = v181.wrapping_add(1u32);
								v183 = any(&v12);
								if v183 {
									'b44: {
										v209 = (((v91 as u64)) as *const u32).read_unaligned();
										v210 = (v182 < v209);
										if v210 {
											v213 = (v182 < v73);
											v216 = v213;
											break 'b44;
										} else {
											v216 = v210;
											break 'b44;
										}
									}
									'b56: {
										if v216 {
											v220 = (((v61.wrapping_add(((v182 as u64))) as u64)) as *const u8).read_unaligned();
											v221 = (v220 as u32);
											v223 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v229 = (v221 == ((((v223.wrapping_shr(((4u32.wrapping_mul(v182) as u64)) as u32) as u32)) & 15u32)));
											v232 = v229;
											break 'b56;
										} else {
											v232 = v216;
											break 'b56;
										}
									}
									if v232 {
										v181 = v182;
										continue 'l34;
									} else {
										v185 = v182;
										break 'b35;
									}
								} else {
									v185 = v182;
									break 'b35;
								}
							}
						} else {
							v185 = 0u32;
							break 'b35;
						}
					}
					'b43: {
						v186 = (((v91 as u64)) as *const u32).read_unaligned();
						if ((v185 < v186)) {
							(v236, v237) = (0u32, v35);
							'l42: loop {
								'b77: {
									'b53: {
										if ((v236 == 1u32)) {
											v246 = (((v91 as u64)) as *const u32).read_unaligned();
											if ((v246 == 1u32)) {
												if ((v63 != 0u64)) {
													if ((v65 != 2u32)) {
														v257 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v261 = ic5f9183dacf738e1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v63, ((((v257.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v261 != 0u64)) {
															v270 = (cx.fp as u64).wrapping_add(6400);
															v271 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, 0u32);
															v272 = (cx.fp as u64).wrapping_add(6656);
															iba63e8c9c87b4a6e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v261, v271);
															v274 = (cx.fp as u64).wrapping_add(10240);
															core::ptr::copy((v274 as u64) as *const u8, (v272 as u64) as *mut u8, 8);
															core::ptr::copy((v272 as u64) as *const u8, (v270 as u64) as *mut u8, 8);
															(((v86 as u64)) as *mut u32).write_unaligned(5u32);
															v278 = a0.wrapping_add(340u64);
															v280 = (v261.wrapping_add(136u64) as i64);
															(((v278 as u64)) as *mut u32).write_unaligned(((v280.wrapping_sub(((v63 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v286 = (((v270 as u64)) as *const u32).read_unaligned();
															(((v82 as u64)) as *mut u32).write_unaligned(v286);
															v288 = (cx.fp as u64).wrapping_add(6404);
															v289 = (((v288 as u64)) as *const u32).read_unaligned();
															(((v84 as u64)) as *mut u32).write_unaligned(v289);
															v291 = orr_r(v237, v12);
															v294 = v291;
															break 'b77;
														} else {
															break 'b53;
														}
													} else {
														break 'b53;
													}
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									'b67: {
										v265 = (cx.fp as u64).wrapping_add(8704);
										core::ptr::copy((v52 as u64) as *const u8, (v265 as u64) as *mut u8, 80);
										v267 = (cx.fp as u64).wrapping_add(8768);
										v268 = ((((v267 as u64)) as *const u8).read_unaligned() != 0);
										if v268 {
											v303 = 0u32;
											break 'b67;
										} else {
											v299 = (((v265 as u64)) as *const u64).read_unaligned();
											v301 = (((v299.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v303 = v301;
											break 'b67;
										}
									}
									if ((0u32 < v303)) {
										(v306, v307) = (0u32, v237);
										'l78: loop {
											'b100: {
												v308 = ic1941d70578c9e0d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v52, v306);
												v310 = (((v308.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v312 = (((v308.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v313 = (v236 == 0u32);
												if v313 {
													'b95: {
														v317 = (v312 == 2u32);
														if v317 {
															v326 = (((v91 as u64)) as *const u32).read_unaligned();
															v327 = (v310 >= v326);
															v330 = v327;
															break 'b95;
														} else {
															v330 = v317;
															break 'b95;
														}
													}
													v331 = (v330 as i32);
													v321 = v331;
													break 'b100;
												} else {
													'b96: {
														v319 = (v312 == 0u32);
														if v319 {
															v333 = (((v91 as u64)) as *const u32).read_unaligned();
															v334 = (v310 == v333);
															v337 = v334;
															break 'b96;
														} else {
															v337 = v319;
															break 'b96;
														}
													}
													v338 = (v337 as i32);
													v321 = v338;
													break 'b100;
												}
											}
											'b107: {
												v322 = (v321 != 0);
												v323 = (((v91 as u64)) as *const u32).read_unaligned();
												v324 = (0u32 < v323);
												if v324 {
													v364 = v322;
													break 'b107;
												} else {
													v364 = v324;
													break 'b107;
												}
											}
											'b111: {
												if v364 {
													v340 = 0u32;
													'l110: loop {
														v341 = v308.wrapping_add(8u64);
														v345 = (((v341.wrapping_add(((2u32.wrapping_mul(v340) as u64))) as u64)) as *const u16).read_unaligned();
														v346 = (v345 as u32);
														v348 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v354 = (v346 == ((((v348.wrapping_shr(((4u32.wrapping_mul(v340) as u64)) as u32) as u32)) & 15u32)));
														v355 = bic_r(v12, v307);
														v356 = any(&v355);
														if v356 {
															v368 = v340.wrapping_add(1u32);
															if v356 {
																'b127: {
																	v371 = (((v91 as u64)) as *const u32).read_unaligned();
																	v372 = (v368 < v371);
																	if v372 {
																		v375 = if any(&v355) { v354 } else { v372 };
																		v378 = v375;
																		break 'b127;
																	} else {
																		v378 = v372;
																		break 'b127;
																	}
																}
																if v378 {
																	v340 = v368;
																	continue 'l110;
																} else {
																	v358 = v354;
																	break 'b111;
																}
															} else {
																v358 = v354;
																break 'b111;
															}
														} else {
															v358 = v354;
															break 'b111;
														}
													}
												} else {
													v358 = v322;
													break 'b111;
												}
											}
											'b118: {
												v359 = bic_r(v12, v307);
												if ((!v358)) {
													v385 = v307;
													break 'b118;
												} else {
													v383 = any(&v359);
													if v383 {
														if v313 {
															(((v86 as u64)) as *mut u32).write_unaligned(4u32);
															i900ebd2b889fef66(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, a0, v308);
															v393 = orr_r(v307, v359);
															v385 = v393;
															break 'b118;
														} else {
															if v383 {
																'b140: {
																	if v383 {
																		v418 = (((v91 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v418)) {
																			(v398, v399) = (2611923443488327891u64, 0u32);
																			'l141: loop {
																				v400 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, a0, v399);
																				v402 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, v59, 0u32, v398, ((v400 as u64)));
																				if v383 {
																					v424 = v399.wrapping_add(1u32);
																					if v383 {
																						v427 = (((v91 as u64)) as *const u32).read_unaligned();
																						if ((v424 < v427)) {
																							(v398, v399) = (v402, v424);
																							continue 'l141;
																						} else {
																							v404 = v402;
																							break 'b140;
																						}
																					} else {
																						v404 = v402;
																						break 'b140;
																					}
																				} else {
																					v404 = v402;
																					break 'b140;
																				}
																			}
																		} else {
																			v404 = 2611923443488327891u64;
																			break 'b140;
																		}
																	} else {
																		v404 = 2611923443488327891u64;
																		break 'b140;
																	}
																}
																v405 = i9965902650e343fa(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, v59, 0u32, v306, v404);
																(((v86 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v306);
																(((v82 as u64)) as *mut u32).write_unaligned(((v405.wrapping_shr(32u64 as u32) as u32)));
																v412 = (((v82 as u64)) as *const u32).read_unaligned();
																(((v84 as u64)) as *mut u32).write_unaligned(v412.wrapping_add(((v405 as u32))));
																v416 = orr_r(v307, v359);
																v385 = v416;
																break 'b118;
															} else {
																v385 = v307;
																break 'b118;
															}
														}
													} else {
														v385 = v307;
														break 'b118;
													}
												}
											}
											v386 = bic_r(v12, v385);
											v387 = any(&v386);
											if v387 {
												v433 = v306.wrapping_add(1u32);
												if v387 {
													if ((v433 < v303)) {
														(v306, v307) = (v433, v385);
														continue 'l78;
													} else {
														v294 = v385;
														break 'b77;
													}
												} else {
													v294 = v385;
													break 'b77;
												}
											} else {
												v294 = v385;
												break 'b77;
											}
										}
									} else {
										v294 = v237;
										break 'b77;
									}
								}
								v295 = bic_r(v12, v294);
								v296 = any(&v295);
								if v296 {
									v441 = v236.wrapping_add(1u32);
									if v296 {
										'b99: {
											v444 = (v441 < 2u32);
											if v444 {
												v447 = (((v91 as u64)) as *const u32).read_unaligned();
												v449 = if any(&v295) { ((v185 < v447)) } else { v444 };
												v452 = v449;
												break 'b99;
											} else {
												v452 = v444;
												break 'b99;
											}
										}
										if v452 {
											(v236, v237) = (v441, v294);
											continue 'l42;
										} else {
											v240 = v294;
											break 'b43;
										}
									} else {
										v240 = v294;
										break 'b43;
									}
								} else {
									v240 = v294;
									break 'b43;
								}
							}
						} else {
							v240 = v35;
							break 'b43;
						}
					}
					v241 = bic_r(v12, v240);
					v242 = any(&v241);
					if v242 {
						if ((v185 == 0u32)) {
							return ;
						} else {
							if v242 {
								'b76: {
									if v242 {
										if ((v67 < v69)) {
											(v463, v464) = (v67, v69);
											'l79: loop {
												'b92: {
													v466 = v463.wrapping_add(v464).checked_div(2u32).unwrap_or(0);
													v467 = iff3577c804cb50b5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v241, a0, v52, v466, v185);
													if ((v467 < (0i64 as i32))) {
														v481 = v466.wrapping_add(1u32);
														(v484, v485) = (v481, v464);
														break 'b92;
													} else {
														(v484, v485) = (v463, v466);
														break 'b92;
													}
												}
												if v242 {
													if ((v484 < v485)) {
														(v463, v464) = (v484, v485);
														continue 'l79;
													} else {
														v470 = v484;
														break 'b76;
													}
												} else {
													v470 = v484;
													break 'b76;
												}
											}
										} else {
											v470 = v67;
											break 'b76;
										}
									} else {
										v470 = v67;
										break 'b76;
									}
								}
								(((v86 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v185);
								(((v82 as u64)) as *mut u32).write_unaligned(v470);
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
		}
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9f8904ca8fe419c(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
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
			v33 = i932933706886ed91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea442454eaee5492(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `ch_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea862422837b04ec(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v43: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v62: bool;
	let mut v79: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v119: u32;
	let mut v111: R<1>;
	let mut v113: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v18 = 2784u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43) = (0u32, v7, false, v16);
					'l9: loop {
						'b13: {
							v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v40));
							v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = (v49 == 0u32);
							if v50 {
								v69 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b13;
							} else {
								v73 = v50;
								break 'b13;
							}
						}
						'b16: {
							if ((!v73)) {
								(v60, v61, v62) = (v41, v42, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v41, v42, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v41, v2);
										(v60, v61, v62) = (v111, v42, false);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v41, true, v43);
											break 'b16;
										} else {
											(v60, v61, v62) = (v41, v42, v43);
											break 'b16;
										}
									}
								}
							}
						}
						v63 = bic_r(v2, v60);
						v64 = any(&v63);
						if v64 {
							v119 = v40.wrapping_add(1u32);
							if v64 {
								if ((v119 < a1)) {
									(v40, v41, v42, v43) = (v119, v60, v61, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v61, v62);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v61, v62);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v61, v62);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v16);
					break 'b10;
				}
			}
			v55 = bic_r(v2, v52);
			v56 = if any(&v55) { v53 } else { v54 };
			v38 = v56;
			break 'b6;
		}
	}
	return v38;
}

/// `wv_below`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea935e9e94cf5ffc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	'b3: {
		v1 = k;
		v16 = cne_r(a3, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = and_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(208u64 as u64));
			v22 = fla((cx.fp as u64).wrapping_add(10752), 56);
			cpy(at((cx.fp as u64).wrapping_add(10752), iota(0), 56), l64(v21), &v18, 56);
			v24 = fla((cx.fp as u64).wrapping_add(10804), 56);
			v25 = ld_u32(((cx.fp as u64).wrapping_add(10804)) as *const u8, iota(0), 56);
			v26 = ceq_r(v25, splat(4u32 as u32));
			v27 = v26;
			v28 = and_r(v18, v27);
			v29 = fla((cx.fp as u64).wrapping_add(10796), 56);
			v30 = ld_u32(((cx.fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
			v33 = bsl_r(v18, and_r(v26, ceq_r(v30, splat(1u32 as u32))), v16);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v16;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = and_r(v1, v37);
	v39 = any(&v38);
	if v39 {
		v42 = lda_u64(add64(a0, splat64(184u64 as u64)), v38);
		v49 = lda_u32(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
		v50 = sub_r(v49, splat(1u32 as u32));
		v52 = lda_u32(add64(a0, splat64(256u64 as u64)), v38);
		v54 = add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64((1i64 as i64) as u64));
		sta_u32(add64(a1, splat64(352u64 as u64)), v38, v50);
		sta_u64(add64(a1, splat64(360u64 as u64)), v38, v54);
		return ;
	} else {
		return ;
	}
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb7658983f9f7cf4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb78f6b7f600eddc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: u32, a11: R<2>, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u64;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: u64;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u64;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: u64;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v212: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v213: R<1>;
	let mut v267: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v269: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v316: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v40 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 1]))), v6);
		v41 = ceq_r(v40, splat(6u32 as u32));
		v44 = orr_r(v41, ceq_r(v40, splat(8u32 as u32)));
		v45 = and_r(v6, v44);
		v46 = any(&v45);
		if v46 {
			v49 = ne64(a11, splat64(0u64 as u64));
			v50 = and_r(v45, v49);
			v51 = any(&v50);
			if v51 {
				ia573876c3073438f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
				(v54, v55) = (v45, 1u32);
				break 'b5;
			} else {
				(v54, v55) = (v45, 1u32);
				break 'b5;
			}
		} else {
			(v54, v55) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			'b13: {
				v62 = add64(a7, splat64(324u64 as u64));
				v63 = lda_u32(v62, v56);
				v70 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
				v72 = lda_u32(add64(a1, splat64(488u64 as u64)), v56);
				v77 = lda_u32(add64(a1, cat_w(add_r(v72, mul_r(splat(4u32 as u32), v70)), R([vdupq_n_u32(0); 1]))), v56);
				v81 = lda_u32(add64(a1, cat_w(add_r(v77, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
				v83 = cne_r(v81, splat(0u32 as u32));
				v84 = and_r(v56, v83);
				v85 = any(&v84);
				if v85 {
					'b14: {
						v90 = fla((cx.fp as u64).wrapping_add(41728), 288);
						v91 = (l64(a0)[first(&v84) & 7] as u64);
						v93 = eq64(a0, splat64(v91 as u64));
						v94 = bic_r(v84, v93);
						v95 = (l64(a1)[first(&v84) & 7] as u64);
						v97 = eq64(a1, splat64(v95 as u64));
						v98 = bic_r(v84, v97);
						v99 = orr_r(v94, v98);
						v100 = (l64(a4)[first(&v84) & 7] as u64);
						v102 = eq64(a4, splat64(v100 as u64));
						v103 = bic_r(v84, v102);
						v104 = orr_r(v99, v103);
						v105 = (l64(a7)[first(&v84) & 7] as u64);
						v107 = eq64(a7, splat64(v105 as u64));
						v108 = bic_r(v84, v107);
						v109 = orr_r(v104, v108);
						v110 = (l64(a6)[first(&v84) & 7] as u64);
						v112 = eq64(a6, splat64(v110 as u64));
						v113 = bic_r(v84, v112);
						v114 = orr_r(v109, v113);
						v115 = any(&v114);
						if v115 {
							i94da69377466ab79(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v84, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v124 = fla((cx.fp as u64).wrapping_add(79872), 288);
							cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(79872), &v84, 288);
							break 'b14;
						} else {
							i9de53bf5a374eb70(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v84, v91, v95, v100, v105, a8, v110, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v128 = fla((cx.fp as u64).wrapping_add(79872), 288);
							cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(79872), &v84, 288);
							break 'b14;
						}
					}
					v131 = fla((cx.fp as u64).wrapping_add(51200), 288);
					cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(41728), &v84, 288);
					v133 = fla((cx.fp as u64).wrapping_add(10240), 288);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v84, 288);
					v135 = ib8063b2254298362(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v84, v133, a5, a9, a11, a12);
					v136 = bsl_r(v84, v135, splat(v55 as u32));
					v137 = orr_r(v54, v84);
					(v118, v119) = (v137, v136);
					break 'b13;
				} else {
					(v118, v119) = (v54, splat(v55 as u32));
					break 'b13;
				}
			}
			v120 = bic_r(v56, v118);
			v121 = any(&v120);
			if v121 {
				'b19: {
					v139 = lda_u32(v62, v120);
					v146 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v139, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
					v147 = fla((cx.fp as u64).wrapping_add(19712), 176);
					v149 = lda_u64(add64(a6, splat64(24u64 as u64)), v120);
					v150 = fla((cx.fp as u64).wrapping_add(25344), 176);
					v151 = (l64(a0)[first(&v120) & 7] as u64);
					v153 = eq64(a0, splat64(v151 as u64));
					v154 = bic_r(v120, v153);
					v155 = (l64(a2)[first(&v120) & 7] as u64);
					v157 = eq64(a2, splat64(v155 as u64));
					v158 = bic_r(v120, v157);
					v159 = orr_r(v154, v158);
					v160 = (l64(a3)[first(&v120) & 7] as u64);
					v162 = eq64(a3, splat64(v160 as u64));
					v163 = bic_r(v120, v162);
					v164 = orr_r(v159, v163);
					v165 = (l64(v149)[first(&v120) & 7] as u64);
					v167 = eq64(v149, splat64(v165 as u64));
					v168 = bic_r(v120, v167);
					v169 = orr_r(v164, v168);
					v170 = any(&v169);
					if v170 {
						i2c44a73ba86dcd86(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a0, a2, v146, a3, v149);
						v174 = fla((cx.fp as u64).wrapping_add(51200), 176);
						cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v120, 176);
						break 'b19;
					} else {
						i7ca5d5eb101e769f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, splat64(v151 as u64), v155, v146, v160, v165);
						v178 = fla((cx.fp as u64).wrapping_add(51200), 176);
						cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v120, 176);
						break 'b19;
					}
				}
				'b22: {
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v120, 176);
					v188 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v146), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
					v189 = v188;
					if ((a10 == 1u32)) {
						break 'b22;
					} else {
						if ((a10 == 2u32)) {
							break 'b22;
						} else {
							if v121 {
								'b36: {
									if ((a10 == 3u32)) {
										v250 = ibed0e0234b2da9e8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
										v251 = lo::<1, 2>(v250);
										v253 = lo::<1, 2>(shr64(v250, (32u64 as u32) % 64));
										v254 = i88ffb1684254c1b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, v147, v253, v251);
										(v263, v264, v265, v266) = (v120, v254, splat(if false { u32::MAX } else { 0 }), v20);
										'l35: loop {
											'b48: {
												v267 = any(&v263);
												if v267 {
													v272 = cne_r(v264, splat(4294967295u32 as u32));
													v273 = and_r(v263, v272);
													v274 = any(&v273);
													if v274 {
														v277 = idba36655d9c3e350(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v273, a1, v147, v189, a7, a8, a9, v264);
														v278 = v277;
														v279 = and_r(v273, v278);
														v280 = bsl_r(v279, splat(if true { u32::MAX } else { 0 }), v265);
														v281 = orr_r(v266, v279);
														v282 = bic_r(v273, v281);
														v283 = bic_r(v282, v118);
														v284 = any(&v283);
														if v284 {
															v287 = idfc5a24f48327b01(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v283, v147, v253, v251, v264);
															(v263, v264, v265, v266) = (v283, v287, v280, v281);
															continue 'l35;
														} else {
															v269 = v280;
															break 'b48;
														}
													} else {
														v269 = v265;
														break 'b48;
													}
												} else {
													v269 = v265;
													break 'b48;
												}
											}
											if v121 {
												v290 = and_r(v269, splat(1));
												v294 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v120);
												v300 = cne_r(v290, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v301 = bic_r(v120, v300);
												v302 = bsl_r(v301, splat(0u32 as u32), splat(1u32 as u32));
												v261 = v302;
												break 'b36;
											} else {
												v261 = splat(0u32 as u32);
												break 'b36;
											}
										}
									} else {
										v256 = i0de512291dc8f33b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
										v257 = v256;
										v258 = bic_r(v120, v257);
										v259 = bsl_r(v258, splat(0u32 as u32), splat(1u32 as u32));
										v261 = v259;
										break 'b36;
									}
								}
								if v121 {
									'b58: {
										v305 = ceq_r(v261, splat(1u32 as u32));
										v308 = and_r(v305, ne64(a11, splat64(0u64 as u64)));
										v309 = and_r(v120, v308);
										v310 = any(&v309);
										if v310 {
											ia573876c3073438f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
											break 'b58;
										} else {
											break 'b58;
										}
									}
									v316 = bsl_r(v120, v261, v119);
									v88 = v316;
									break 'b10;
								} else {
									v88 = v119;
									break 'b10;
								}
							} else {
								v88 = v119;
								break 'b10;
							}
						}
					}
				}
				v195 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v120);
				v196 = ibed0e0234b2da9e8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
				v197 = lo::<1, 2>(v196);
				v199 = lo::<1, 2>(shr64(v196, (32u64 as u32) % 64));
				v200 = i88ffb1684254c1b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, v147, v199, v197);
				(v207, v208, v209) = (v120, v200, splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v210 = any(&v207);
						if v210 {
							v216 = cne_r(v208, splat(4294967295u32 as u32));
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b45: {
									v221 = idba36655d9c3e350(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v217, a1, v147, v189, a7, a8, a9, v208);
									v222 = v221;
									v223 = and_r(v217, v222);
									v224 = any(&v223);
									if v224 {
										'b51: {
											v228 = ne64(a11, splat64(0u64 as u64));
											v229 = and_r(v223, v228);
											v230 = any(&v229);
											if v230 {
												ia573876c3073438f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v229, a7, a8, a11, add_r(a12, v209), splat((1i64 as i32) as u32), v195, v208);
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v242 = bsl_r(v223, add_r(v209, splat(1u32 as u32)), v209);
										v233 = v242;
										break 'b45;
									} else {
										v233 = v209;
										break 'b45;
									}
								}
								v234 = bic_r(v217, v118);
								v235 = any(&v234);
								if v235 {
									v244 = idfc5a24f48327b01(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v234, v147, v199, v197, v208);
									(v207, v208, v209) = (v234, v244, v233);
									continue 'l25;
								} else {
									v212 = v233;
									break 'b34;
								}
							} else {
								v212 = v209;
								break 'b34;
							}
						} else {
							v212 = v209;
							break 'b34;
						}
					}
					v213 = bsl_r(v120, v212, v119);
					v88 = v213;
					break 'b10;
				}
			} else {
				v88 = v119;
				break 'b10;
			}
		} else {
			v88 = splat(v55 as u32);
			break 'b10;
		}
	}
	return v88;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb96187148694f99(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb98795f5b4ad633(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: bool;
	let mut v30: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v26: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	'b3: {
		v2 = k;
		v11 = (a1 != 4294967295u32);
		if v11 {
			v30 = true;
			break 'b3;
		} else {
			v30 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v30 {
			(v13, v14) = (0u32, a1);
			'l6: loop {
				v15 = v13.wrapping_add(1u32);
				v18 = a2.wrapping_add((((v13 as u64)).wrapping_mul(80u64)));
				v19 = fla((cx.fp as u64).wrapping_add(6656), 80);
				i6fcab9406a65a1f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v2, a0, v14);
				v21 = fla((cx.fp as u64).wrapping_add(18432), 80);
				cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v2, 80);
				{ let f = at((cx.fp as u64).wrapping_add(6656), iota(0), 80); core::ptr::copy(f[first(&v2) & 7] as *const u8, (v18 as u64) as *mut u8, 80); }
				v24 = any(&v2);
				if v24 {
					v39 = (((a2.wrapping_add((((v15.wrapping_sub(1u32) as u64)).wrapping_mul(80u64))).wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v42 = (v39 != 4294967295u32);
							if v42 {
								v45 = (v15 < 65u32);
								v48 = v45;
								break 'b14;
							} else {
								v48 = v42;
								break 'b14;
							}
						}
						if v48 {
							(v13, v14) = (v15, v39);
							continue 'l6;
						} else {
							v26 = v15;
							break 'b7;
						}
					} else {
						v26 = v15;
						break 'b7;
					}
				} else {
					v26 = v15;
					break 'b7;
				}
			}
		} else {
			v26 = 0u32;
			break 'b7;
		}
	}
	return v26;
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb9909de902c2ca6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v116: R<1>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v110 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i4a385651ab7ef82e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v64, v67, true);
			v112 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v97, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v97, 216);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v117 = v64.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v119, v116);
			v122 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v97, 64);
			v125 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
			v128 = (((v117 as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v128);
			v130 = i28d6f7a5642fbbc6(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v109, v116, v78);
			sta_u32(add64(v125, cat_w(add_r(v127, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v97, v78);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieba403e58c0661ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i354ba39d1cf4f087(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

