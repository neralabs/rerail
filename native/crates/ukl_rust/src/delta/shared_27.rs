//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `delta_key_col`, called.
pub(super) unsafe fn i7264ee5ec439bb26(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<2>;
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
		v13 = false;
		v14 = R([vdupq_n_u32(0); 2]);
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
						(v36, v37, v38) = (0u32, v13, v14);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v38, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v38, v37);
										break 'b17;
									}
								} else {
									(v67, v68) = (v38, v37);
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
										(v36, v37, v38) = (v72, v68, v67);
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
						(v47, v48) = (v14, v13);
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

/// `semi_change_header_inner`, called.
pub(super) unsafe fn i7268c33231b50335(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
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
	let mut v111: R<2>;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v139: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v140: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v84 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v88 = (((v82.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v89 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v89 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v93 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v89);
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
					v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v150);
					v153 = (((v100.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, ((v153 as u32)));
					ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v151, v155);
					v157 = (((v149 as u64)) as *const u32).read_unaligned();
					v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v157);
					v159 = (((v149 as u64)) as *const u32).read_unaligned();
					v160 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v88, v159);
					v162 = (((v160.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v158, v162);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v166 = (((v142 as u64)) as *const u32).read_unaligned();
			if ((((v166.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v171 = v97.wrapping_add(16u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v172);
				(((v173.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v176 = (((v171 as u64)) as *const u32).read_unaligned();
				v177 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v176);
				(((v177.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v180 = (((v171 as u64)) as *const u32).read_unaligned();
				v181 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v180);
				(((v181.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v184 = (((v171 as u64)) as *const u32).read_unaligned();
				v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v184);
				(((v185.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v188 = (((v171 as u64)) as *const u32).read_unaligned();
				v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v188);
				(((v189.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v192 = (((v171 as u64)) as *const u32).read_unaligned();
				v193 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v192);
				(((v193.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v196 = (((v171 as u64)) as *const u32).read_unaligned();
				v197 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v196);
				(((v197.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v200 = (((v171 as u64)) as *const u32).read_unaligned();
				v201 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v200);
				(((v201.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v204 = (((v171 as u64)) as *const u32).read_unaligned();
				v205 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v204);
				(((v205.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v208 = (((v171 as u64)) as *const u32).read_unaligned();
				v209 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v208);
				(((v209.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v212 = (((v171 as u64)) as *const u32).read_unaligned();
				v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v212);
				(((v213.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v216 = (((v171 as u64)) as *const u32).read_unaligned();
				v217 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v216);
				(((v217.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v220 = (((v171 as u64)) as *const u32).read_unaligned();
				v221 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v220);
				(((v221.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v224 = (((v171 as u64)) as *const u32).read_unaligned();
				v225 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v224);
				(((v225.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v228 = (((v171 as u64)) as *const u32).read_unaligned();
				v229 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v228);
				(((v229.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v232 = (((v171 as u64)) as *const u32).read_unaligned();
				v233 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v232);
				(((v233.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v236 = (((v171 as u64)) as *const u32).read_unaligned();
				v237 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v236);
				(((v237.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v240 = (((v171 as u64)) as *const u32).read_unaligned();
				v241 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v240);
				(((v241.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v244 = (((v171 as u64)) as *const u32).read_unaligned();
				v245 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v244);
				(((v245.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v248 = (((v171 as u64)) as *const u32).read_unaligned();
				v249 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v248);
				(((v249.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v252 = (((v171 as u64)) as *const u32).read_unaligned();
				v253 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v252);
				(((v253.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v256 = (((v171 as u64)) as *const u32).read_unaligned();
				v257 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v256);
				(((v257.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v260 = (((v171 as u64)) as *const u32).read_unaligned();
				v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v260);
				(((v261.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v264 = (((v171 as u64)) as *const u32).read_unaligned();
				v265 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v264);
				(((v265.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v268 = (((v171 as u64)) as *const u32).read_unaligned();
				v269 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v268);
				(((v269.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v272 = (((v171 as u64)) as *const u32).read_unaligned();
				v273 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v272);
				(((v273.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v276 = (((v171 as u64)) as *const u32).read_unaligned();
				v277 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v276);
				(((v277.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v280 = (((v171 as u64)) as *const u32).read_unaligned();
				v281 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v280);
				(((v281.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v284 = (((v171 as u64)) as *const u32).read_unaligned();
				v285 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v284);
				(((v285.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v288 = (((v171 as u64)) as *const u32).read_unaligned();
				v289 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v288);
				(((v289.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v292 = (((v171 as u64)) as *const u32).read_unaligned();
				v293 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v292);
				(((v293.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v296 = (((v171 as u64)) as *const u32).read_unaligned();
				v297 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v296);
				(((v297.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v300 = (((v171 as u64)) as *const u32).read_unaligned();
				v301 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v300);
				v302 = (((v171 as u64)) as *const u32).read_unaligned();
				v303 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v88, v302);
				v305 = (((v303.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v301, v305);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i7277ad11ecad6da1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ida08f98a584afc66(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `chains_count_inner`, called.
pub(super) unsafe fn i72891f2c0e3a4b31(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: u64;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v98, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 2]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (cx.fp as u64).wrapping_add(19968);
				ia7541537e6d8d2b8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v68);
				v125 = (cx.fp as u64).wrapping_add(41472);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
				v128 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v128);
				i7129424436ab84b1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v123, v129, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_pstarts`, called.
pub(super) unsafe fn i72ae94fdf4d36312(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = lda_u64(a1, v0);
		v10 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
		v14 = add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i3950367229032421(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = i3950367229032421(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	sta_u32(v14, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn i72c25113140062af(cx: Cx) {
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
	i4964d73ed2533c2e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
pub(super) unsafe fn i72eb74a75d520862(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v0)] as u32));
	return ;
}

/// `consolidate_pscan_items_inner`, called.
pub(super) unsafe fn i732a5e6b3b4b034b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i18f2b44d0e4b5596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `consolidate_places`'s chunk of every lane.
pub(super) unsafe fn i736a9afb5a35b52c(cx: Cx) {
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
	ided333fb6034dbad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_single`, called.
pub(super) unsafe fn i7427325ef4610986(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v10: i64;
	let mut v11: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: u32;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v40: R<2>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v137: R<2>;
	v4 = k;
	v9 = false;
	v10 = 0i64;
	v11 = R([vdupq_n_u32(0); 2]);
	v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v20 = i1568ec7f5b35fa14(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v4, v20, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v10 as u64), splat64(v10 as u64), v11, splat64(v10 as u64), splat(if v9 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v22);
			if v35 {
				v44 = cne_r(v23, splat(4294967295u32 as u32));
				v45 = and_r(v22, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = if304dee3fe4410f9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v50 = bsl_w(v45, v49, v24);
						v51 = i86379f085b75d47f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v52 = bsl_w(v45, v51, v25);
						v53 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
						v54 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, splat64(a0 as u64), splat(v19 as u32), v23);
						v55 = fla((cx.fp as u64).wrapping_add(16640), 80);
						ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, splat64(a0 as u64), v54);
						v57 = fla((cx.fp as u64).wrapping_add(28672), 80);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v45, 80);
						v59 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, v55, v23, splat(4u32 as u32));
						v60 = bsl_w(v45, v59, v27);
						v62 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
						v64 = bsl_w(v45, splat64(((v62 as i64)) as u64), v28);
						v66 = eq64(v60, v64);
						v67 = and_r(v45, v66);
						v68 = bic_r(v45, v67);
						v69 = bic_r(v68, v29);
						v70 = any(&v69);
						if v70 {
							v73 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, splat64(a0 as u64), splat(v19 as u32), v23);
							ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, splat64(a0 as u64), v73);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v69, 80);
							v76 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, v55, v23, splat(5u32 as u32));
							v77 = bsl_w(v69, v76, v30);
							v78 = if935fbde441366af(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a0, a2, a3, v50, v52);
							v79 = ic9c83bfe0ee36761(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a1, v77, v78);
							v81 = ceq_r(v79, splat(4294967295u32 as u32));
							v82 = and_r(v69, v81);
							v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v31);
							v84 = orr_r(v29, v82);
							v85 = bic_r(v69, v67);
							v86 = bic_r(v85, v84);
							v87 = any(&v86);
							if v87 {
								v99 = i0054cd73d48637f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v86, a0, a2, a3, v50, v52, 0u32);
								v101 = ceq_r(v99, splat(4294967295u32 as u32));
								v102 = and_r(v86, v101);
								v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v83);
								v104 = orr_r(v84, v102);
								v105 = bic_r(v86, v67);
								v106 = bic_r(v105, v104);
								v107 = any(&v106);
								if v107 {
									v110 = cat_w(v99, R([vdupq_n_u32(0); 2]));
									v111 = fla((cx.fp as u64).wrapping_add(9472), 8);
									v112 = i7b812bc38ea75614(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v106, a0, a2, v110, v111);
									v114 = cne_r(v112, splat(1u32 as u32));
									v115 = and_r(v106, v114);
									v116 = bsl_r(v115, splat(if false { u32::MAX } else { 0 }), v103);
									v117 = orr_r(v104, v115);
									v118 = bic_r(v106, v67);
									v119 = bic_r(v118, v117);
									v120 = v32;
									v121 = and_r(v119, v120);
									v122 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v125 = and_r(v32, ne64(v33, v122));
									v126 = and_r(v119, v125);
									v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v116);
									v128 = orr_r(v117, v126);
									v129 = bic_r(v119, v67);
									v130 = bic_r(v129, v128);
									v131 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v34);
									v132 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v32);
									v133 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v134 = bsl_w(v130, v133, v33);
									(v90, v91, v92, v93, v94, v95) = (v128, v77, v127, v132, v134, v131);
									break 'b11;
								} else {
									(v90, v91, v92, v93, v94, v95) = (v104, v77, v103, v32, v33, v34);
									break 'b11;
								}
							} else {
								(v90, v91, v92, v93, v94, v95) = (v84, v77, v83, v32, v33, v34);
								break 'b11;
							}
						} else {
							(v90, v91, v92, v93, v94, v95) = (v29, v30, v31, v32, v33, v34);
							break 'b11;
						}
					}
					v96 = bic_r(v45, v90);
					v97 = any(&v96);
					if v97 {
						v137 = ia057a8047c8470b2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, a3, v53, v50, v52);
						(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v96, v137, v50, v52, v53, v60, v64, v90, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v37, v38, v39) = (v90, v95, v92);
						break 'b6;
					}
				} else {
					(v37, v38, v39) = (v29, v34, v31);
					break 'b6;
				}
			} else {
				(v37, v38, v39) = (v29, v34, v31);
				break 'b6;
			}
		}
		v40 = bic_r(v4, v37);
		return bsl_r(v40, v38, v39);
	}
}

/// `sk_end_few`, called.
pub(super) unsafe fn i74316acb98caeefb(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v8: R<2>;
	let mut v14: u32;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: i64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: i64;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v77: bool;
	let mut v99: u32;
	let mut v97: bool;
	let mut v85: R<2>;
	let mut v87: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v115: u32;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v133: R<2>;
	let mut v188: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v190: u32;
	let mut v202: R<2>;
	let mut v216: i64;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v144: R<2>;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: i64;
	let mut v198: i64;
	let mut v219: u32;
	let mut v147: R<4>;
	let mut v148: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v159: i64;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: i64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v171: u32;
	let mut v230: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u64;
	let mut v244: i64;
	let mut v246: i64;
	let mut v264: u32;
	let mut v256: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u8;
	let mut v272: u64;
	let mut v280: u32;
	'b4: {
		v8 = k;
		v14 = 0u32;
		v30 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v31 = a0.wrapping_add(16u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v33 = (v32 as u32);
		v34 = ge64s(a1, splat64((0i64 as i64) as u64));
		v37 = and_r(v34, lt64(a1, splat64(4294967296u64 as u64)));
		v38 = (0u32 < v33);
		if v38 {
			(v40, v41, v42) = (v37, 0u32, v37);
			'l3: loop {
				'b11: {
					v43 = v40;
					v44 = and_r(v8, v43);
					v45 = a0.wrapping_add(1360u64);
					v49 = v45.wrapping_add((((v41 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v50 = (((base_on(&v44, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v52 = and_r(v40, ge64s(splat64(v50 as u64), v30));
					v53 = v52;
					v54 = and_r(v8, v53);
					v55 = (((base_on(&v54, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v58 = and_r(v52, lt64s(sub64(splat64(v55 as u64), v30), splat64((4096i64 as i64) as u64)));
					v59 = v42;
					v60 = and_r(v8, v59);
					v61 = any(&v60);
					if v61 {
						'b15: {
							v72 = (((v49 as u64)) as *const i64).read_unaligned();
							v73 = (v72 >= (0i64 as i64));
							if v73 {
								v81 = bsl_r(v60, splat(if ((((v72 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v73 { u32::MAX } else { 0 }));
								v84 = v81;
								break 'b15;
							} else {
								v84 = splat(if v73 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v85 = bsl_r(v60, v84, v42);
						v76 = v85;
						break 'b11;
					} else {
						v76 = v42;
						break 'b11;
					}
				}
				v77 = any(&v8);
				if v77 {
					v87 = v41.wrapping_add(1u32);
					if v77 {
						if ((v87 < v33)) {
							(v40, v41, v42) = (v58, v87, v76);
							continue 'l3;
						} else {
							(v63, v64) = (v58, v76);
							break 'b4;
						}
					} else {
						(v63, v64) = (v58, v76);
						break 'b4;
					}
				} else {
					(v63, v64) = (v58, v76);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v37, v37);
			break 'b4;
		}
	}
	'b14: {
		v65 = v63;
		v66 = and_r(v8, v65);
		v67 = bic_r(v8, v65);
		v68 = any(&v66);
		if v68 {
			'b19: {
				if v68 {
					v99 = 0u32;
					'l18: loop {
						v100 = a0.wrapping_add(2384u64);
						(((v100.wrapping_add((((v99 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v68 {
							v115 = v99.wrapping_add(1u32);
							if v68 {
								if ((v115 < 4096u32)) {
									v99 = v115;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v30)[last(&v66)] as i64));
				v108 = a0.wrapping_add(32u64);
				(((v108 as u64)) as *mut u64).write_unaligned(0u64);
				v110 = a0.wrapping_add(40u64);
				(((v110 as u64)) as *mut u64).write_unaligned(0u64);
				if v68 {
					if v38 {
						(v123, v124) = (0u32, splat(v14 as u32));
						'l42: loop {
							'b53: {
								v125 = a0.wrapping_add(1360u64);
								v128 = v125.wrapping_add((((v123 as u64)).wrapping_mul(16u64)));
								v129 = v128.wrapping_add(8u64);
								v130 = (((v129 as u64)) as *const i64).read_unaligned();
								if ((v130 > (0i64 as i64))) {
									v142 = bsl_r(v66, splat(1u32 as u32), v124);
									v146 = v142;
									break 'b53;
								} else {
									v144 = bsl_r(v66, splat(0u32 as u32), v124);
									v146 = v144;
									break 'b53;
								}
							}
							v147 = cat_w(v146, R([vdupq_n_u32(0); 2]));
							v148 = (((v108 as u64)) as *const u64).read_unaligned();
							(((v108 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v148 as u64), v147))[last(&v66)] as u64));
							v151 = a0.wrapping_add(2384u64);
							v153 = (((v128.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v155 = lo::<2, 4>(sub64(splat64(v153 as u64), v30));
							v158 = add64(splat64(v151 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v159 = (((v129 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v155); stj_u32(v66, splat(((v159 as u32)) as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v162 = (((v129 as u64)) as *const i64).read_unaligned();
							v163 = (v162 as u64);
							v164 = (((v129 as u64)) as *const i64).read_unaligned();
							v166 = v163.wrapping_mul(((v164 as u64)));
							v167 = (((v110 as u64)) as *const u64).read_unaligned();
							(((v110 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							if v68 {
								v171 = v123.wrapping_add(1u32);
								if v68 {
									if ((v171 < v33)) {
										(v123, v124) = (v171, v146);
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v133 = i9a29af91e538d2d5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v31 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v97 = any(&v67);
	if v97 {
		'b39: {
			v179 = v64;
			v180 = and_r(v67, v179);
			v181 = bic_r(v67, v179);
			v182 = any(&v180);
			if v182 {
				'b45: {
					i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0);
					if v182 {
						if v38 {
							v190 = 0u32;
							'l50: loop {
								v191 = a0.wrapping_add(1360u64);
								v194 = v191.wrapping_add((((v190 as u64)).wrapping_mul(16u64)));
								v196 = (((v194.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v198 = (((v194.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i3a6b406ea5d10aa7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, v196, ((v198 as u64)));
								if v182 {
									v208 = v190.wrapping_add(1u32);
									if v182 {
										if ((v208 < v33)) {
											v190 = v208;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v202 = i6ad758dfc7c9f730(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v188 = any(&v181);
		if v188 {
			'b57: {
				v216 = (a0 as i64);
				if v188 {
					v219 = 0u32;
					'l56: loop {
						v221 = ((v216 as u64)).wrapping_add(51536u64);
						(((v221.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v188 {
							v230 = v219.wrapping_add(1u32);
							if v188 {
								if ((v230 < 8192u32)) {
									v219 = v230;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v188 {
					if v38 {
						v238 = 0u32;
						'l79: loop {
							v239 = a0.wrapping_add(1360u64);
							v242 = v239.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
							v244 = (((v242.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v246 = (((v242.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, v244, ((v246 as u64)));
							if v188 {
								v256 = v238.wrapping_add(1u32);
								if v188 {
									if ((v256 < v33)) {
										v238 = v256;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, a1, a2);
				if v188 {
					v264 = 0u32;
					'l84: loop {
						v265 = (v216 as u64);
						v266 = v265.wrapping_add(80u64);
						v268 = v266.wrapping_add(((v264 as u64)));
						v269 = i529cd7ddc7183324(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v181, v265, v264);
						(((v268 as u64)) as *mut u8).write_unaligned(v269);
						if v188 {
							v280 = v264.wrapping_add(1u32);
							if v188 {
								if ((v280 < 256u32)) {
									v264 = v280;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v272 = (v216 as u64);
			(((v272.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v272.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i7438aefdbd1dc525(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v97: u64;
	let mut v106: u64;
	let mut v98: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v120: u64;
	let mut v115: u32;
	let mut v118: u32;
	let mut v123: u32;
	let mut v124: u32;
	let mut v121: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v142: i32;
	let mut v143: u32;
	let mut v144: bool;
	let mut v129: u32;
	let mut v149: u32;
	let mut v130: bool;
	let mut v163: u32;
	let mut v166: u64;
	let mut v153: u32;
	let mut v154: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = if69a13a611a44b51(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			'b11: {
				v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v74 = ic289ab779ac8d4e9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
				if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
						v84 = (v83 as u64);
						v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
							v106 = v84;
							break 'b12;
						} else {
							'b15: {
								if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v110 = (((v83 as i32)) as u64);
									v120 = v110;
									break 'b15;
								} else {
									v115 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v118 = (((a0.wrapping_add(((v115 as u64))) as u64)) as *const u32).read_unaligned();
									(v123, v124) = (0u32, v118);
									'l16: loop {
										'b21: {
											if ((((((v123 < v124)) as i32)) != (0i64 as i32))) {
												'b22: {
													v134 = v123.wrapping_add(v124.wrapping_sub(v123).wrapping_shr(1u32 as u32));
													v140 = (((a0.wrapping_add(((v115.wrapping_add(v134.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v142 = (((v140 <= a3)) as i32);
													v143 = v134.wrapping_add(1u32);
													v144 = (v142 != (0i64 as i32));
													if v144 {
														v149 = v143;
														break 'b22;
													} else {
														v149 = v123;
														break 'b22;
													}
												}
												'b27: {
													if v144 {
														v153 = v124;
														break 'b27;
													} else {
														v153 = v134;
														break 'b27;
													}
												}
												v154 = any(&v4);
												if v154 {
													(v123, v124) = (v149, v153);
													continue 'l16;
												} else {
													v129 = 0u32;
													break 'b21;
												}
											} else {
												v129 = v123;
												break 'b21;
											}
										}
										v130 = any(&v4);
										if v130 {
											v163 = (((a0.wrapping_add(((v115.wrapping_add(v129.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v166 = ((((v163 as u64)).wrapping_shl(32u64 as u32)) | v84);
											v120 = v166;
											break 'b15;
										} else {
											v120 = 0u64;
											break 'b15;
										}
									}
								}
							}
							v121 = if any(&v4) { v120 } else { 0u64 };
							v106 = v121;
							break 'b12;
						}
					}
					v107 = if any(&v4) { v106 } else { 0u64 };
					v97 = v107;
					break 'b11;
				} else {
					v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
					v97 = v95;
					break 'b11;
				}
			}
			v98 = if any(&v4) { v97 } else { 0u64 };
			v79 = v98;
			break 'b6;
		}
	}
	return v79;
}

/// `span_set`, called.
pub(super) unsafe fn i747e6068344055c3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	{ let i = words2(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words2(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `atoms_place`, called.
pub(super) unsafe fn i74ce8092a08f4584(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `consolidate_passes`'s chunk of every lane.
pub(super) unsafe fn i74f511249589d4b5(cx: Cx) {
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
	if859e6f7a8204667(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cand_id`, called.
pub(super) unsafe fn i7500f7a3a1ed66ae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v12: bool;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	'b3: {
		v0 = k;
		v5 = 0u32;
		v12 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1 as u64)) as *const u32).read_unaligned();
		if v12 {
			v30 = a2;
			break 'b3;
		} else {
			v22 = v14.wrapping_sub(v16);
			v24 = clt_r(a2, splat(v22 as u32));
			v25 = and_r(v0, v24);
			v26 = add_r(splat(v16 as u32), a2);
			v27 = bic_r(v0, v25);
			v28 = any(&v27);
			if v28 {
				v32 = sub_r(a2, splat(v22 as u32));
				(v35, v36, v37, v38, v39, v40, v41) = (v27, splat(v18 as u32), splat(v5 as u32), v32, splat(v5 as u32), v26, v25);
				'l6: loop {
					'b11: {
						v42 = any(&v35);
						if v42 {
							v47 = cne_r(v36, splat(v19 as u32));
							v50 = and_r(v47, cne_r(v36, splat(4294967295u32 as u32)));
							v51 = and_r(v35, v50);
							v52 = any(&v51);
							if v52 {
								'b14: {
									v55 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v56 = fla((cx.fp as u64).wrapping_add(9472), 80);
									ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v51, splat64(a0 as u64), v36);
									v58 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v51, 80);
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v51, 80);
									v62 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v63 = bsl_r(v51, v62, v37);
									v64 = i656a630378dcdbc5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v51, v55);
									v66 = clt_r(v38, v64);
									v67 = and_r(v51, v66);
									v68 = any(&v67);
									if v68 {
										v71 = i761d42dbbeed9da4(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v67, a0, v55, v38);
										v73 = clt_r(v71, splat(v16 as u32));
										v74 = and_r(v67, v73);
										v75 = bic_r(v67, v73);
										v77 = bsl_r(v75, splat(4294967295u32 as u32), bsl_r(v74, v71, v39));
										v78 = bsl_r(v67, v77, v40);
										v79 = orr_r(v41, v67);
										(v82, v83, v84) = (v79, v77, v78);
										break 'b14;
									} else {
										(v82, v83, v84) = (v41, v39, v40);
										break 'b14;
									}
								}
								v85 = bic_r(v51, v82);
								v87 = bsl_r(v85, sub_r(v38, v64), v38);
								v88 = bsl_r(v85, v63, v36);
								(v35, v36, v37, v38, v39, v40, v41) = (v85, v88, v63, v87, v83, v84, v82);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v44 = bic_r(v27, v41);
					v45 = bsl_r(v44, splat(4294967295u32 as u32), v40);
					v30 = v45;
					break 'b3;
				}
			} else {
				v30 = v26;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `layer_get`, called.
pub(super) unsafe fn i7549bb68e94fe7bf(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i0b6ce800d827f14b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i57772d340dd21f77(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = icd286f9918ca7be6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `k0_pass_keep_inner`, called.
pub(super) unsafe fn i760a9e4cee79a3d3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v17: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v66: i64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<2>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v141: R<2>;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v172: i64;
	let mut v173: R<4>;
	let mut v175: u32;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v233: R<2>;
	let mut v241: R<2>;
	let mut v238: u32;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v262: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v274: u32;
	let mut v216: u32;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v288: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v254: u32;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v301: R<2>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v338: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v341: u32;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v326: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v365: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u64;
	let mut v375: u64;
	let mut v377: u64;
	let mut v378: u32;
	let mut v382: bool;
	let mut v386: u32;
	let mut v387: u32;
	let mut v393: u32;
	let mut v398: bool;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<2>;
	let mut v411: u32;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v652: u64;
	let mut v653: u64;
	let mut v438: R<2>;
	let mut v441: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v470: R<4>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v501: R<2>;
	let mut v502: u32;
	let mut v503: bool;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v511: u64;
	let mut v512: u64;
	let mut v513: u32;
	let mut v522: u32;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v576: R<2>;
	let mut v577: u32;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v568: R<4>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v529: u32;
	let mut v580: R<4>;
	let mut v582: u64;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v593: R<2>;
	let mut v597: bool;
	let mut v644: u32;
	let mut v601: u32;
	let mut v609: R<2>;
	let mut v610: u32;
	let mut v611: R<2>;
	let mut v612: u32;
	let mut v613: R<2>;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v624: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v633: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 2]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words2(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						if v106 {
							v191 = v158.wrapping_add(328u64);
							v192 = (((v191 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v192 as u32)))) {
								(v164, v165, v166, v167) = (0u32, splat64(v66 as u64), splat(v50 as u32), splat(v50 as u32));
								'l25: loop {
									'b32: {
										v172 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v173 = bsl_w(v105, splat64(v172 as u64), v165);
										v175 = (words2((lo::<2, 4>(v173)))[first(&v105) & 7] as u32);
										v176 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v105, 16);
										{ let i = words2(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v179 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words2(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v181 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words2(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v183 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words2(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v185 = (l64(v176)[first(&v105) & 7] as u64);
										v186 = i144a8abbda96afef(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v105, v155, v175, 0u32, v185);
										v187 = bsl_r(v105, splat(v186 as u32), v166);
										v188 = v186;
										if ((v188 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v188 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v207 = v155.wrapping_add(((v188.wrapping_add(8u32) as u64)));
												v208 = v155.wrapping_add(376u64);
												v209 = (((v208 as u64)) as *const u64).read_unaligned();
												(((v207 as u64)) as *mut u32).write_unaligned(((v209 as u32)));
												(((v208 as u64)) as *mut u64).write_unaligned(((v188 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v216 = v164.wrapping_add(1u32);
										if v106 {
											v219 = (((v191 as u64)) as *const u64).read_unaligned();
											v220 = (v219 as u32);
											v221 = bsl_r(v105, splat(v220 as u32), v167);
											v222 = v220;
											if ((v216 < v222)) {
												(v164, v165, v166, v167) = (v216, v173, v187, v221);
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v162 = any(&v17);
				if v162 {
					'b31: {
						if v162 {
							(v231, v232, v233) = (v17, 0u32, v52);
							'l30: loop {
								'b41: {
									v238 = (((base_on(&v231, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v232)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v238 == 4294967295u32)) {
										v247 = orr_r(v233, v231);
										v250 = v247;
										break 'b41;
									} else {
										v250 = v233;
										break 'b41;
									}
								}
								v251 = bic_r(v231, v250);
								v252 = any(&v251);
								if v252 {
									v254 = v232.wrapping_add(1u32);
									if v252 {
										if ((v254 < 8u32)) {
											(v231, v232, v233) = (v251, v254, v250);
											continue 'l30;
										} else {
											v241 = v250;
											break 'b31;
										}
									} else {
										v241 = v250;
										break 'b31;
									}
								} else {
									v241 = v250;
									break 'b31;
								}
							}
						} else {
							v241 = v52;
							break 'b31;
						}
					}
					v242 = bic_r(v17, v241);
					v243 = any(&v242);
					if v243 {
						'b50: {
							v262 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v262 as u64) as *mut u8, 176);
							v264 = (((v93 as u64)) as *const u64).read_unaligned();
							v266 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v242, v262, ((v264 as u32)));
							v268 = (((v266.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v269 = (v268 as u32);
							v274 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v269)) as u64))) as u64)) as *const u32).read_unaligned();
							if v243 {
								if ((0u32 < v269)) {
									(v277, v278, v279, v280, v281) = (v242, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
									'l55: loop {
										'b63: {
											v282 = add_r(splat(v278 as u32), a30);
											v283 = clt_r(v282, splat(v269 as u32));
											v284 = v283;
											v285 = and_r(v277, v284);
											v286 = any(&v285);
											if v286 {
												v301 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v282), splat(0u32 as u32))));
												v304 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v285, v301), 1);
												v306 = bsl_w(v285, v304, v279);
												v308 = i1bcda1f9ac48728d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v285, v155, (lo::<2, 4>(v306)));
												v310 = bsl_r(v285, ceq_r(v308, splat(4294967295u32 as u32)), v283);
												(v313, v314) = (v310, v306);
												break 'b63;
											} else {
												(v313, v314) = (v283, v279);
												break 'b63;
											}
										}
										v315 = v313;
										v316 = and_r(v277, v315);
										v317 = bic_r(v277, v315);
										v319 = bsl_r(v317, splat(0u32 as u32), bsl_r(v316, splat(1u32 as u32), v280));
										v320 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v277, v319, a30, a31, a27);
										v322 = if any(&v277) { v281.wrapping_add(v320) } else { v281 };
										v323 = bic_r(v277, v241);
										v324 = any(&v323);
										if v324 {
											v326 = v278.wrapping_add(a31);
											if v324 {
												if ((v326 < v269)) {
													(v277, v278, v279, v280, v281) = (v323, v326, v314, v319, v322);
													continue 'l55;
												} else {
													v288 = v322;
													break 'b50;
												}
											} else {
												v288 = v322;
												break 'b50;
											}
										} else {
											v288 = v322;
											break 'b50;
										}
									}
								} else {
									v288 = 0u32;
									break 'b50;
								}
							} else {
								v288 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v289 = bic_r(v242, v241);
							v290 = and_r(v289, v104);
							v291 = any(&v290);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v288);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v338 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							if v291 {
								v341 = i172eeef90af05400(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v290, v155, v338);
								v342 = bsl_r(v290, splat(v341 as u32), splat(0u32 as u32));
								v345 = v342;
								break 'b68;
							} else {
								v345 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned((words2(v345)[last(&v290)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v351 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							v353 = i05663a14b073f05b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v338);
							v355 = (((base_on(&v289, (v155.wrapping_add(360u64) as u64)) as u64)) as *const u64).read_unaligned();
							v356 = (v355 as u32);
							if ((v356 == 0u32)) {
								v365 = 0u32;
								break 'b78;
							} else {
								v363 = (((base_on(&v289, (v155.wrapping_add(((v356.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v365 = v363;
								break 'b78;
							}
						}
						'b81: {
							if ((v353 != v365)) {
								v369 = 32u32.wrapping_add(4u32.wrapping_mul(v353));
								v372 = v369;
								break 'b81;
							} else {
								v372 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v373 = v155.wrapping_add(352u64);
							v374 = (((base_on(&v289, (v373 as u64)) as u64)) as *const u64).read_unaligned();
							v375 = 384u64.wrapping_add(v374);
							v377 = v375.wrapping_add(((v372 as u64)));
							v378 = v338.wrapping_sub(v351);
							v382 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v101, 12u32, v377.wrapping_add((((v378 as u64)).wrapping_mul(64u64))));
							if v382 {
								v386 = 1u32;
								break 'b84;
							} else {
								v386 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v387 = ib8e61431b4bd90b9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v386, a30, a31, a27);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v387);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v393 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
						if ((v393 == 0u32)) {
							return ;
						} else {
							v398 = any(&v289);
							if v398 {
								'b94: {
									if ((v372 != 0u32)) {
										i4e2109f8e258b9de(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v353, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v406 = (((v373 as u64)) as *const u64).read_unaligned();
									v408 = 384u32.wrapping_add(((v406 as u32)));
									if v398 {
										if ((0u32 < v269)) {
											(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v289, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v420 = add_r(splat(v411 as u32), a30);
													v421 = clt_r(v420, splat(v269 as u32));
													v422 = v421;
													v423 = and_r(v410, v422);
													v424 = any(&v423);
													if v424 {
														v438 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v420), splat(0u32 as u32))));
														v441 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v423, v438), 1);
														v443 = bsl_w(v423, v441, v412);
														v445 = bsl_r(v423, (lo::<2, 4>(v443)), splat(0u32 as u32));
														v446 = i1bcda1f9ac48728d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v423, v155, v445);
														v447 = bsl_r(v423, v446, splat(4294967295u32 as u32));
														v449 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v420));
														v452 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v423, v449), 1);
														v453 = bsl_r(v423, v452, splat(0u32 as u32));
														(v456, v457, v458, v459) = (v447, v453, v445, v443);
														break 'b107;
													} else {
														(v456, v457, v458, v459) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v412);
														break 'b107;
													}
												}
												'b111: {
													v461 = and_r(v421, ceq_r(v456, splat(4294967295u32 as u32)));
													v462 = fla((cx.fp as u64).wrapping_add(26624), 8);
													v463 = v461;
													v464 = and_r(v410, v463);
													v465 = bic_r(v410, v463);
													v467 = bsl_r(v465, splat(0u32 as u32), bsl_r(v464, splat(1u32 as u32), v413));
													v468 = fla((cx.fp as u64).wrapping_add(26880), 8);
													i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v467, a30, a31, a27);
													v470 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v410, 8);
													v473 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v474 = fla((cx.fp as u64).wrapping_add(27392), 8);
													i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v457, a30, a31, a27);
													cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v410, 8);
													v479 = clt_r(v414, splat(v351 as u32));
													v480 = and_r(v410, v479);
													v481 = bic_r(v410, v479);
													v482 = sub_r(splat(v351 as u32), v414);
													v483 = fla((cx.fp as u64).wrapping_add(26628), 8);
													v484 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v486 = clt_r(v482, v484);
													v487 = and_r(v480, v486);
													v488 = bic_r(v480, v486);
													v489 = bsl_r(v487, v482, v415);
													v490 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v491 = bsl_r(v488, v490, v489);
													v493 = bsl_r(v481, splat(0u32 as u32), bsl_r(v480, v491, v416));
													v494 = and_r(v410, v104);
													v495 = any(&v494);
													if v495 {
														(v501, v502) = (v494, 0u32);
														'l110: loop {
															v503 = any(&v501);
															if v503 {
																v506 = clt_r(splat(v502 as u32), v493);
																v507 = and_r(v501, v506);
																v508 = any(&v507);
																if v508 {
																	v511 = v155.wrapping_add(376u64);
																	v512 = (((v511 as u64)) as *const u64).read_unaligned();
																	v513 = (v512 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v502) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v513);
																	v522 = (((v155.wrapping_add(((v513.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v511 as u64)) as *mut u64).write_unaligned(((v522 as u64)));
																	v525 = bic_r(v507, v241);
																	v526 = any(&v525);
																	if v526 {
																		v529 = v502.wrapping_add(1u32);
																		(v501, v502) = (v525, v529);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v424 {
														'b124: {
															v532 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v533 = add_r(v414, v532);
															v535 = cne_r(v456, splat(4294967295u32 as u32));
															v536 = and_r(v423, v535);
															v537 = bic_r(v423, v535);
															v538 = bsl_r(v536, v456, v417);
															v540 = clt_r(v533, splat(v351 as u32));
															v541 = and_r(v537, v540);
															v542 = bic_r(v537, v540);
															v543 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v544 = add_r(splat(1u32 as u32), v543);
															v548 = ld_u32(base_on(&v541, 0u64.wrapping_add((a28 as u64))), ix_on(v541, v544), 4);
															v549 = bsl_r(v541, v548, v418);
															v553 = bsl_r(v542, add_r(splat(v408 as u32), mul_r(sub_r(v533, splat(v351 as u32)), splat(64u32 as u32))), v549);
															v554 = bsl_r(v537, v553, v538);
															v555 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v556 = add_r(v419, v555);
															v557 = add_r(v554, splat(4u32 as u32));
															{ let i = words2(v557); stj_u32(v423, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v424 {
																(v576, v577) = (v423, 0u32);
																'l123: loop {
																	v580 = add64(add64(splat64(v155 as u64), cat_w(v554, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																	v582 = (2u32.wrapping_mul(v577) as u64);
																	{ let i = words2(v554); stj_u16(v576, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v582 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v585 = bic_r(v576, v241);
																	v586 = any(&v585);
																	if v586 {
																		v601 = v577.wrapping_add(1u32);
																		if v586 {
																			if ((v601 < 4u32)) {
																				(v576, v577) = (v585, v601);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v588 = bic_r(v423, v241);
															v589 = add_r(v554, splat(24u32 as u32));
															{ let i = words2(v589); stj_u32(v588, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v593 = add_r(v554, splat(28u32 as u32));
															{ let i = words2(v593); stj_u32(v588, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v597 = any(&v588);
															if v597 {
																(v609, v610) = (v588, 0u32);
																'l135: loop {
																	v611 = add_r(v554, splat(32u32 as u32));
																	v612 = 4u32.wrapping_mul(v610);
																	v613 = add_r(v611, splat(v612 as u32));
																	v615 = add64(splat64(v155 as u64), cat_w(v613, R([vdupq_n_u32(0); 2])));
																	v617 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, add_r(v556, v457), v610);
																	v618 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, v556, v610);
																	{ let i = words2(v613); stj_u32(v609, sub_r(v617, v618), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v621 = bic_r(v609, v241);
																	v622 = any(&v621);
																	if v622 {
																		v633 = v610.wrapping_add(1u32);
																		if v622 {
																			if ((v633 < 8u32)) {
																				(v609, v610) = (v621, v633);
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														v624 = bic_r(v588, v241);
														{ let i = words2(v554); stj_u32(v624, v458, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v628 = and_r(v624, v463);
														v629 = any(&v628);
														if v629 {
															iede23c0717c8ff1e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v628, v155, v554);
															(v563, v564) = (v554, v553);
															break 'b120;
														} else {
															(v563, v564) = (v554, v553);
															break 'b120;
														}
													} else {
														(v563, v564) = (v417, v418);
														break 'b120;
													}
												}
												v565 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v567 = bsl_r(v410, add_r(v414, v565), v414);
												v568 = fla((cx.fp as u64).wrapping_add(27140), 8);
												v569 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v571 = bsl_r(v410, add_r(v419, v569), v419);
												v573 = bic_r(v410, v241);
												v574 = any(&v573);
												if v574 {
													v644 = v411.wrapping_add(a31);
													if v574 {
														if ((v644 < v269)) {
															(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v573, v644, v459, v467, v567, v491, v493, v563, v564, v571);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								v426 = bic_r(v289, v241);
								v427 = and_r(v426, v104);
								v428 = any(&v427);
								if v428 {
									v652 = v155.wrapping_add(368u64);
									v653 = (((v652 as u64)) as *const u64).read_unaligned();
									(((v652 as u64)) as *mut u64).write_unaligned(v653.wrapping_add(((v338 as u64))));
									if ((v338 > v351)) {
										(((v373 as u64)) as *mut u64).write_unaligned(((v408.wrapping_add(v378.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
						}
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `member_kill`, called.
pub(super) unsafe fn i761d42dbbeed9da4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v112: bool;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v114: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v141: u32;
	let mut v144: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v19 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 2]));
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
		v22 = and_r(v3, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add64(a1, splat64(16u64 as u64));
			v26 = lda_u64(v25, v22);
			v27 = lda_u64(v25, v22);
			v29 = lda_u32(add64(v27, splat64(8u64 as u64)), v22);
			v31 = i6f1b0e5abe37342c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v22, v26, 0u32, add_r(v29, a2), splat(1u32 as u32), 0u64);
			v33 = lo::<2, 4>(v31);
			(v36, v37) = (v22, v33);
			break 'b3;
		} else {
			(v36, v37) = (v8, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v3, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u64(a1, v38);
				v42 = i4aaca7a011ea7b06(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v38, v41, a2);
				v43 = ceq_r(v42, R([vdupq_n_u32(0); 2]));
				v44 = v43;
				v45 = bic_r(v38, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u64(a1, v45);
					v52 = ic8c40edbe40d4550(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v45, v51, a2);
					v54 = bsl_r(v45, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v43);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v43;
					break 'b9;
				}
			}
			v58 = v57;
			v59 = and_r(v38, v58);
			v60 = bsl_r(v59, splat(4294967295u32 as u32), v37);
			v61 = orr_r(v36, v59);
			v62 = bic_r(v38, v61);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = fla((cx.fp as u64).wrapping_add(8448), 352);
					v67 = lda_u32(add64(a1, splat64(52u64 as u64)), v62);
					v68 = lda_u64(a1, v62);
					v69 = add64(a1, splat64(56u64 as u64));
					v70 = lda_u32(v69, v62);
					v71 = fla((cx.fp as u64).wrapping_add(19712), 352);
					v72 = (l64(v68)[first(&v62) & 7] as u64);
					v74 = eq64(v68, splat64(v72 as u64));
					v75 = bic_r(v62, v74);
					v76 = any(&v75);
					if v76 {
						i07af175a0d92c2ee(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, splat64(a0 as u64), v67, v68, a2, v70);
						v80 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					} else {
						i078433e1d314cf6f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, a0, v67, v72, a2, v70);
						v84 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(19712), &v62, 352);
				v88 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v65);
				(v90, v91, v92, v93) = (v62, v88, v61, v60);
				'l15: loop {
					'b20: {
						v94 = any(&v90);
						if v94 {
							v102 = cne_r(v91, splat(4294967295u32 as u32));
							v103 = and_r(v90, v102);
							v104 = any(&v103);
							if v104 {
								(v109, v110, v111) = (v103, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v112 = any(&v109);
										if v112 {
											v123 = lda_u32(v69, v109);
											v126 = and_r(clt_r(splat(v110 as u32), v123), v111);
											v127 = and_r(v109, v126);
											v128 = any(&v127);
											if v128 {
												v132 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v127, add64(v65, splat64(184u64 as u64)), v91, splat(v110 as u32));
												v133 = lda_u64(a1, v127);
												v134 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v127, v133, a2, splat(v110 as u32));
												v136 = bsl_r(v127, eq64(v132, v134), v111);
												v137 = bic_r(v127, v92);
												v138 = any(&v137);
												if v138 {
													v141 = v110.wrapping_add(1u32);
													(v109, v110, v111) = (v137, v141, v136);
													continue 'l21;
												} else {
													v114 = v136;
													break 'b26;
												}
											} else {
												v114 = v111;
												break 'b26;
											}
										} else {
											v114 = v111;
											break 'b26;
										}
									}
									v115 = bic_r(v103, v92);
									v116 = v114;
									v117 = and_r(v115, v116);
									v118 = bsl_r(v117, v91, v93);
									v119 = orr_r(v92, v117);
									v120 = bic_r(v103, v119);
									v121 = any(&v120);
									if v121 {
										v144 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v120, v65);
										(v90, v91, v92, v93) = (v120, v144, v119, v118);
										continue 'l15;
									} else {
										(v96, v97) = (v119, v118);
										break 'b20;
									}
								}
							} else {
								(v96, v97) = (v92, v93);
								break 'b20;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b20;
						}
					}
					v98 = bic_r(v62, v96);
					v99 = bsl_r(v98, splat(4294967295u32 as u32), v97);
					v49 = v99;
					break 'b8;
				}
			} else {
				v49 = v60;
				break 'b8;
			}
		} else {
			v49 = v37;
			break 'b8;
		}
	}
	return v49;
}

/// `wv_put`, called.
pub(super) unsafe fn i7653ed4e58f93274(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v80: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v99: u32;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2) & 7] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2) & 7] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, 0u32, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(splat(v41 as u32), v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, splat(4u32.wrapping_mul(v41) as u32)), R([vdupq_n_u32(0); 2])));
							if ((v41 == 3u32)) {
								v80 = bsl_r(v69, splat(0u32 as u32), v42);
								(v94, v95, v96) = (v80, v43, v44);
								break 'b13;
							} else {
								v82 = lda_u32(v29, v69);
								v83 = bsl_r(v69, v82, v43);
								v88 = bsl_r(v69, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v83, a1), splat(v41 as u32)))), v44);
								v91 = lda_u32(add64(a0, cat_w(v88, R([vdupq_n_u32(0); 2]))), v69);
								v92 = bsl_r(v69, v91, v42);
								(v94, v95, v96) = (v92, v83, v88);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v94);
						if v70 {
							v99 = v41.wrapping_add(1u32);
							(v40, v41, v42, v43, v44) = (v69, v99, v94, v95, v96);
							continue 'l3;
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
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 2]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

