//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_change_header_inner`, called.
pub(super) unsafe fn i221bdf27f371e2db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v158, v162);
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
				i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v301, v305);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn i222934d5d3b18839(cx: Cx) {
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
	i1a279ffbac1a31b1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_same`, called.
pub(super) unsafe fn i2229b10af2f896bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: u32;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v28, a11);
		v30 = ie85c5aab841888e6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, 0u32, v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, 0u32, v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(splat(v49 as u32), v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = ic079f5c52e6f9e8e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a7, a8, v49);
					v67 = ic079f5c52e6f9e8e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a10, v29, v49);
					v69 = bsl_r(v62, eq64(v66, v67), v50);
					if v63 {
						v72 = v49.wrapping_add(1u32);
						(v48, v49, v50) = (v62, v72, v69);
						continue 'l3;
					} else {
						v53 = v69;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn i2248bfc6df240be2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i3e3c5c81c077208c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_xemit`, called.
pub(super) unsafe fn i2289715f9a7a8642(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1) & 7] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					ief540ceddeb6e2bf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = i78d866f7e710e917(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `consolidate_ranks_items_n`, called.
pub(super) unsafe fn i22958dc917672392(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		iaa1062a0ffeed513(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (cx.fp as u64).wrapping_add(25600);
			i3b6ea57562626540(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			v55 = (cx.fp as u64).wrapping_add(55808);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (cx.fp as u64).wrapping_add(32512);
			i3b6ea57562626540(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe fn i2299c60aa562849e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v134: R<2>;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v223: u32;
	let mut v225: R<2>;
	let mut v227: u32;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v305: bool;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v454: u32;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v370: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v324: u32;
	let mut v327: R<4>;
	let mut v378: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v483: u32;
	let mut v484: u64;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v504: R<2>;
	let mut v510: R<2>;
	let mut v516: R<2>;
	let mut v522: R<2>;
	let mut v524: R<4>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v530: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v337: R<4>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v544: R<4>;
	let mut v546: R<4>;
	let mut v548: R<4>;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v380: R<2>;
	let mut v382: u32;
	let mut v384: R<4>;
	let mut v389: R<4>;
	let mut v390: i32;
	let mut v394: R<2>;
	let mut v417: bool;
	let mut v413: R<2>;
	let mut v557: R<2>;
	let mut v559: R<4>;
	let mut v564: R<2>;
	let mut v570: R<2>;
	let mut v587: R<2>;
	let mut v591: R<2>;
	let mut v592: R<4>;
	let mut v595: R<2>;
	let mut v596: u32;
	let mut v408: u32;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v575: u32;
	let mut v576: u64;
	let mut v577: R<4>;
	let mut v579: R<2>;
	let mut v597: bool;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v419: R<2>;
	let mut v422: R<4>;
	let mut v585: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v443: u32;
	let mut v609: R<4>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v615: u32;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v630: R<2>;
	let mut v632: R<4>;
	let mut v637: R<4>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v644: u32;
	let mut v645: u64;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v670: u32;
	let mut v671: u64;
	let mut v672: u32;
	let mut v673: u64;
	let mut v675: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (cx.fp as u64).wrapping_add(7936);
	v79 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v81 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v88 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v106 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v111 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v106, splat(v111 as u32));
			v113 = v112;
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b8: {
					v118 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v119 = (v118 != 0u32);
					if v119 {
						v134 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v130 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v132 = bsl_r(v114, splat(if ((v130 != 0u32)) { u32::MAX } else { 0 }), splat(if v119 { u32::MAX } else { 0 }));
						v134 = v132;
						break 'b8;
					}
				}
				v135 = bsl_r(v114, v134, v112);
				v122 = v135;
				break 'b7;
			} else {
				v122 = v112;
				break 'b7;
			}
		}
		v123 = v122;
		v124 = and_r(v14, v123);
		v125 = bic_r(v14, v124);
		v126 = any(&v125);
		if v126 {
			v138 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v138);
			v141 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v141);
			v144 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v144);
			v147 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v147);
			v150 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v150);
			v153 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v154 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v153);
			v155 = v151.wrapping_add(324u64);
			v156 = (((v155 as u64)) as *const u32).read_unaligned();
			v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v106), splat(3u32 as u32))));
			v163 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v125, v160), 1);
			v166 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v167 = and_r(v125, v166);
			v168 = orr_r(v124, v167);
			v169 = bic_r(v125, v168);
			v170 = any(&v169);
			if v170 {
				v173 = (((v95 as u64)) as *const u32).read_unaligned();
				v175 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = i5f7fbb290d92393d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v169, v139, v148, v151, v106, v173);
				v177 = i1fe7dfe3db8f3c4c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v169, v139, v148, v151, v106, v173, v175);
				v178 = cne_r(v177, splat(4294967295u32 as u32));
				v180 = and_r(v178, cne_r(v177, splat(4294967294u32 as u32)));
				v182 = and_r(v180, cne_r(v177, splat(4294967293u32 as u32)));
				v186 = ceq_r(and_r(v182, cne_r(v177, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v187 = and_r(v169, v186);
				v188 = orr_r(v168, v187);
				v189 = bic_r(v169, v188);
				v190 = any(&v189);
				if v190 {
					'b19: {
						v193 = (((v155 as u64)) as *const u32).read_unaligned();
						v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v193 as u32), v106), splat(0u32 as u32))));
						v200 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v189, v197), 1);
						v201 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v139, v200, v173);
						v202 = and_r(v163, splat(268435455u32 as u32));
						v203 = add_r(v201, splat(8u32 as u32));
						v206 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
						v207 = (cx.fp as u64).wrapping_add(23552);
						v208 = v92.wrapping_add(56u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v209);
						v211 = v92.wrapping_add(60u64);
						v212 = (((v211 as u64)) as *const u32).read_unaligned();
						v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v212);
						v215 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v216 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v215);
						v217 = (cx.fp as u64).wrapping_add(25344);
						i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v92, v210, v213, 5u32, v175, 2u32, v216);
						v219 = (cx.fp as u64).wrapping_add(36864);
						core::ptr::copy((v219 as u64) as *const u8, (v217 as u64) as *mut u8, 56);
						core::ptr::copy((v217 as u64) as *const u8, (v207 as u64) as *mut u8, 56);
						v223 = (((v217.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v225 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
						v227 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v230 = add_r(add_r(splat(v227 as u32), mul_r(splat(128u32 as u32), v225)), splat(8u32 as u32));
						v233 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v230), 1);
						v234 = cne_r(v233, splat(0u32 as u32));
						v235 = iac526fa6dc74a09a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v139, v148, v151, v106, v173);
						v237 = cne_r(v235, splat(4294967295u32 as u32));
						v238 = and_r(v189, v237);
						v239 = any(&v238);
						if v239 {
							v242 = ie5e9726feb56b982(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v238, splat64(v78 as u64), v139, v142, v145, v148, v207, v151, v154, v106, v173, v175);
							v244 = ceq_r(v242, splat(4294967295u32 as u32));
							v245 = and_r(v238, v244);
							v246 = orr_r(v188, v245);
							v247 = bic_r(v238, v246);
							v248 = any(&v247);
							if v248 {
								'b25: {
									v255 = mul_r(splat(4u32 as u32), v242);
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(2u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v258), 1);
									v262 = cat_w(v261, R([vdupq_n_u32(0); 2]));
									v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(1u32 as u32))));
									v268 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v265), 1);
									v271 = add64(v262, sx64(v268));
									v272 = cne_r(v202, splat(268435455u32 as u32));
									v275 = and_r(v272, cne_r(v202, splat(268435454u32 as u32)));
									v276 = and_r(v247, v275);
									v277 = any(&v276);
									if v277 {
										v280 = add_r(splat(5u32 as u32), v177);
										v284 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v276, v280), 4);
										v285 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v276, v78, v284);
										(v303, v304) = (v276, 0u32);
										'l24: loop {
											'b36: {
												v305 = any(&v303);
												if v305 {
													v313 = clt_r(splat(v304 as u32), v206);
													v314 = and_r(v303, v313);
													v315 = any(&v314);
													if v315 {
														v318 = ic079f5c52e6f9e8e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v314, v78, v139, v142, v145, v148, v207, v151, v106, v201, v304);
														i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v314, v285, v202, splat(v304 as u32), v318);
														v320 = bic_r(v314, v246);
														v321 = any(&v320);
														if v321 {
															v324 = v304.wrapping_add(1u32);
															(v303, v304) = (v320, v324);
															continue 'l24;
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
											'b48: {
												v307 = bic_r(v276, v246);
												v308 = v234;
												v309 = and_r(v307, v308);
												v310 = any(&v309);
												if v310 {
													v327 = i787b85a90554f9be(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v78, v139, v148, v207, v151, v106);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v285, v202, v206, v327);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v332 = eq64(v262, splat64((0i64 as i64) as u64));
											v333 = bic_r(v307, v332);
											v335 = bsl_r(v333, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v337 = lda_u64(add64(v285, splat64(600u64 as u64)), v307);
											v342 = add64(v285, add64(v337, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 2]))));
											v343 = v335;
											sta_u32(v342, v307, v343);
											ia1a4ba760df99771(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v307, v285, v202, v343);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v290 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(3u32 as u32))));
								v293 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v290), 1);
								v294 = eq64(v262, v271);
								v297 = orr_r(v294, ceq_r(v293, splat(268435455u32 as u32)));
								v298 = and_r(v247, v297);
								v299 = orr_r(v246, v298);
								v300 = bic_r(v247, v299);
								v301 = any(&v300);
								if v301 {
									'b45: {
										v347 = iac526fa6dc74a09a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v300, v139, v148, v151, v106, v173);
										v351 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v347), splat(4u32 as u32))));
										v354 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v300, v351), 1);
										v356 = add_r(splat(5u32 as u32), and_r(v354, splat(7)));
										v360 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v300, v356), 4);
										v361 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v300, v78, v360);
										v363 = lt64s(splat64((0i64 as i64) as u64), v262);
										v364 = and_r(v300, v363);
										v365 = any(&v364);
										if v365 {
											(v376, v377) = (v364, 0u32);
											'l44: loop {
												'b58: {
													v378 = any(&v376);
													if v378 {
														v397 = clt_r(splat(v377 as u32), v206);
														v398 = and_r(v376, v397);
														v399 = any(&v398);
														if v399 {
															v402 = ic079f5c52e6f9e8e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v398, v78, v139, v142, v145, v148, v207, v151, v106, v201, v377);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v398, v361, v293, splat(v377 as u32), v402);
															v404 = bic_r(v398, v299);
															v405 = any(&v404);
															if v405 {
																v408 = v377.wrapping_add(1u32);
																(v376, v377) = (v404, v408);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v380 = bic_r(v364, v299);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v380, v361, v293, v206, v262);
												v382 = ((-1i64 as i32) as u32);
												v384 = lda_u64(add64(v361, splat64(600u64 as u64)), v380);
												v389 = add64(v361, add64(v384, cat_w(mul_r(splat(4u32 as u32), v293), R([vdupq_n_u32(0); 2]))));
												v390 = (v382 as i32);
												sta_u32(v389, v380, splat(v390 as u32));
												ia1a4ba760df99771(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v380, v361, v293, splat(v390 as u32));
												v394 = bsl_r(v380, add_r(v293, splat(1u32 as u32)), v293);
												v370 = v394;
												break 'b45;
											}
										} else {
											v370 = v293;
											break 'b45;
										}
									}
									'b60: {
										v372 = lt64s(splat64((0i64 as i64) as u64), v271);
										v373 = and_r(v300, v372);
										v374 = any(&v373);
										if v374 {
											(v415, v416) = (v373, 0u32);
											'l59: loop {
												'b73: {
													v417 = any(&v415);
													if v417 {
														v432 = clt_r(splat(v416 as u32), v206);
														v433 = and_r(v415, v432);
														v434 = any(&v433);
														if v434 {
															v437 = ic079f5c52e6f9e8e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v433, v78, v139, v142, v145, v148, v207, v151, v106, v201, v416);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v433, v361, v370, splat(v416 as u32), v437);
															v439 = bic_r(v433, v299);
															v440 = any(&v439);
															if v440 {
																v443 = v416.wrapping_add(1u32);
																(v415, v416) = (v439, v443);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v419 = bic_r(v373, v299);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v419, v361, v370, v206, v271);
												v422 = lda_u64(add64(v361, splat64(600u64 as u64)), v419);
												sta_u32(add64(v361, add64(v422, cat_w(mul_r(splat(4u32 as u32), v370), R([vdupq_n_u32(0); 2])))), v419, splat((1i64 as i32) as u32));
												ia1a4ba760df99771(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v419, v361, v370, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v413 = orr_r(v299, v300);
									v251 = v413;
									break 'b19;
								} else {
									v251 = v299;
									break 'b19;
								}
							} else {
								v251 = v246;
								break 'b19;
							}
						} else {
							v251 = v188;
							break 'b19;
						}
					}
					v252 = bic_r(v189, v251);
					v253 = any(&v252);
					if v253 {
						v447 = ceq_r(v202, splat(268435455u32 as u32));
						v448 = and_r(v252, v447);
						v449 = orr_r(v251, v448);
						v450 = bic_r(v252, v449);
						v451 = any(&v450);
						if v451 {
							'b39: {
								v454 = (((v155 as u64)) as *const u32).read_unaligned();
								v458 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v454 as u32), v106), splat(2u32 as u32))));
								v461 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v450, v458), 1);
								v463 = v461;
								v464 = ie85c5aab841888e6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v450, v139, v148, v151, v106, v173, v175);
								v465 = i925c788a7f740349(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v450, v78, v139, v142, v145, v148, v207, v151, v154, v106, v201, v464, v173, v175);
								v467 = and_r(v234, splat(if ((v223 != 0u32)) { u32::MAX } else { 0 }));
								v468 = v467;
								v469 = and_r(v450, v468);
								v470 = any(&v469);
								if v470 {
									v473 = fla((cx.fp as u64).wrapping_add(28160), 128);
									v474 = ie42172e5e3f731c0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v469, splat64(v78 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v151 as u64), v106, v201, v473);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v477 = v463;
								v479 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v477.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v480 = and_r(v450, v479);
								v481 = any(&v480);
								if v481 {
									'b61: {
										v483 = (((v208 as u64)) as *const u32).read_unaligned();
										v484 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v480, v78, v483);
										v485 = fla((cx.fp as u64).wrapping_add(33280), 176);
										cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v78 as u64); 8], &v480, 176);
										v487 = mul_r(splat(8u32 as u32), v176);
										v490 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(2u32 as u32))));
										v492 = add64(splat64(v148 as u64), cat_w(v490, R([vdupq_n_u32(0); 2])));
										v493 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v480, v490), 1);
										v494 = ibbb50daabd9eb91b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v480, v485, splat64(v154 as u64), v465, v206, v493);
										v495 = mul_r(splat(8u32 as u32), v202);
										v498 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(0u32 as u32))));
										{ let i = words2(v498); stj_u32(v480, v176, |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v504 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(1u32 as u32))));
										{ let i = words2(v504); stj_u32(v480, v494, |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v510 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(2u32 as u32))));
										{ let i = words2(v510); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v516 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(3u32 as u32))));
										{ let i = words2(v516); stj_u32(v480, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v522 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(4u32 as u32))));
										v524 = add64(splat64(v484 as u64), cat_w(v522, R([vdupq_n_u32(0); 2])));
										v525 = and_r(v480, v468);
										v526 = bic_r(v480, v468);
										v527 = any(&v525);
										if v527 {
											v534 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v525, v490), 1);
											v537 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(1u32 as u32))));
											v540 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v525, v537), 1);
											v541 = sub_r(v540, splat(1u32 as u32));
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v78 as u64); 8], &v525, 176);
											v543 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v525, v485, v534, v494);
											v544 = fla((cx.fp as u64).wrapping_add(39680), 80);
											i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v525, v485, v543);
											v546 = fla((cx.fp as u64).wrapping_add(51712), 80);
											cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v525, 80);
											v548 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v525, v544, v494, v541);
											v549 = lo::<2, 4>(v548);
											v552 = v549;
											break 'b61;
										} else {
											v552 = splat(v57 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v522); stj_u32(v480, bsl_r(v526, splat(0u32 as u32), v552), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v557 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(5u32 as u32))));
										v559 = add64(splat64(v484 as u64), cat_w(v557, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v557); stj_u32(v480, bsl_r(v526, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v564 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(6u32 as u32))));
										{ let i = words2(v564); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v570 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(7u32 as u32))));
										{ let i = words2(v570); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v527 {
											v575 = (((v211 as u64)) as *const u32).read_unaligned();
											v576 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, v78, v575);
											v577 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v579 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											idacbd201a5d6efb9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, splat64(v78 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v576 as u64), v177, v577, v206, splat(if false { u32::MAX } else { 0 }), orr_r(v579, add_r(v202, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v585 = orr_r(v449, v480);
									v530 = v585;
									break 'b55;
								} else {
									v530 = v449;
									break 'b55;
								}
							}
							v531 = bic_r(v450, v530);
							v532 = any(&v531);
							if v532 {
								v587 = add_r(splat(5u32 as u32), v177);
								v591 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v531, v587), 4);
								v592 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v531, v78, v591);
								(v595, v596) = (v531, 0u32);
								'l70: loop {
									'b81: {
										v597 = any(&v595);
										if v597 {
											v604 = clt_r(splat(v596 as u32), v206);
											v605 = and_r(v595, v604);
											v606 = any(&v605);
											if v606 {
												v609 = ic079f5c52e6f9e8e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v605, v78, v139, v142, v145, v148, v207, v151, v106, v201, v596);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v605, v592, v202, splat(v596 as u32), v609);
												v611 = bic_r(v605, v530);
												v612 = any(&v611);
												if v612 {
													v615 = v596.wrapping_add(1u32);
													(v595, v596) = (v611, v615);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v599 = v234;
										v600 = and_r(v531, v599);
										v601 = any(&v600);
										if v601 {
											v621 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v465), splat(2u32 as u32))));
											v624 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v600, v621), 1);
											i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v600, v592, v202, v206, cat_w(sub_r(splat(4294967295u32 as u32), v624), R([vdupq_n_u32(0); 2])));
											break 'b86;
										} else {
											break 'b86;
										}
									}
									'b89: {
										v630 = v477;
										v632 = lda_u64(add64(v592, splat64(600u64 as u64)), v531);
										v637 = add64(v592, add64(v632, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 2]))));
										v638 = v630;
										sta_u32(v637, v531, v638);
										ia1a4ba760df99771(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v531, v592, v202, v638);
										v641 = and_r(v531, v468);
										v642 = any(&v641);
										if v642 {
											v644 = (((v211 as u64)) as *const u32).read_unaligned();
											v645 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v641, v78, v644);
											v646 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v647 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v78 as u64); 8], &v641, 176);
											v652 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v176), splat(2u32 as u32))));
											v655 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v641, v652), 1);
											v656 = ibbb50daabd9eb91b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v641, v647, splat64(v154 as u64), v465, v206, v655);
											v657 = cne_r(v656, splat(4294967295u32 as u32));
											v658 = R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											idacbd201a5d6efb9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v641, splat64(v78 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v645 as u64), v177, v646, v206, v657, orr_r(v658, add_r(v202, splat(1u32 as u32))));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									v666 = and_r(v467, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v477.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v667 = and_r(v531, v666);
									v668 = any(&v667);
									if v668 {
										v670 = (((v211 as u64)) as *const u32).read_unaligned();
										v671 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v667, v78, v670);
										v672 = (((v208 as u64)) as *const u32).read_unaligned();
										v673 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v667, v78, v672);
										v675 = (((v673.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i0caf69501e6a5a9c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v667, splat64(v671 as u64), splat(v675 as u32), v177, v592, v202);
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
	}
}

/// `k0_item`, called.
pub(super) unsafe fn i22bc7e5a420030ad(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v15: R<2>;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v97: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v164: u32;
	v15 = k;
	v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v46);
	v48 = (((a2 as u64)) as *const u64).read_unaligned();
	v50 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v15, a0, ((v48 as u32)));
	v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v53 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v52);
	v55 = (((v50.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v56 = (v55 as u32);
	v59 = 436u32.wrapping_add(4u32.wrapping_mul(v56.wrapping_add(1u32)));
	v63 = v47.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v56)) as u64)));
	v64 = (((v63 as u64)) as *const u32).read_unaligned();
	v66 = v59.wrapping_add(36u32.wrapping_mul(v64));
	v67 = 2u32.wrapping_mul(a3);
	v73 = (((v47.wrapping_add(((v66.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v73);
	v75 = (((a5 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	i48507d5fb7a39355(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v50, v53, v75);
	v78 = (cx.fp as u64).wrapping_add(26624);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (a4 as u64) as *mut u8, 176);
	v81 = a4.wrapping_add(176u64);
	v82 = (((a5 as u64)) as *const u32).read_unaligned();
	v89 = (((v50.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v82).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v81 as u64)) as *mut i64).write_unaligned(((v89 as i64)));
	v92 = a4.wrapping_add(184u64);
	v94 = (((v47.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v92 as u64)) as *mut i64).write_unaligned(((v94 as i64)));
	v97 = a4.wrapping_add(192u64);
	v99 = (((v47.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v97 as u64)) as *mut i64).write_unaligned(((v99 as i64)));
	v102 = a4.wrapping_add(200u64);
	v104 = (((v47.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v102 as u64)) as *mut i64).write_unaligned(((v104 as i64)));
	v107 = a4.wrapping_add(208u64);
	v109 = (((v47.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
	(((v107 as u64)) as *mut i64).write_unaligned(((v109 as i64)));
	v112 = a4.wrapping_add(216u64);
	v114 = (((v47.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
	(((v112 as u64)) as *mut i64).write_unaligned(((v114 as i64)));
	v117 = a4.wrapping_add(224u64);
	v119 = (((v47.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v117 as u64)) as *mut i64).write_unaligned(((v119 as i64)));
	v122 = a4.wrapping_add(232u64);
	v124 = (((v47.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v122 as u64)) as *mut i64).write_unaligned(((v124 as i64)));
	v127 = a4.wrapping_add(240u64);
	v129 = (((v47.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v127 as u64)) as *mut i64).write_unaligned(((v129 as i64)));
	v132 = a4.wrapping_add(248u64);
	v134 = (((v47.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut i64).write_unaligned(((v134 as i64)));
	v137 = a4.wrapping_add(256u64);
	v139 = (((v47.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
	(((v137 as u64)) as *mut i64).write_unaligned(((v139 as i64)));
	v142 = a4.wrapping_add(264u64);
	v144 = (((v47.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
	(((v142 as u64)) as *mut i64).write_unaligned(((v144 as i64)));
	(((a4.wrapping_add(272u64) as u64)) as *mut u64).write_unaligned(v47);
	(((a4.wrapping_add(280u64) as u64)) as *mut u32).write_unaligned(v56);
	(((a4.wrapping_add(284u64) as u64)) as *mut u32).write_unaligned(a3);
	v153 = a4.wrapping_add(288u64);
	v154 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v153 as u64)) as *mut u32).write_unaligned(v154);
	v156 = (((v63 as u64)) as *const u32).read_unaligned();
	v158 = v59.wrapping_add(36u32.wrapping_mul(v156));
	v164 = (((v47.wrapping_add(((v158.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v164;
}

/// `i128_line`, called.
pub(super) unsafe fn i22be0ea47e9b7493(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) {
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	v5 = k;
	v10 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v11 = a1;
	v12 = mul64(v10, v11);
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((cx.fp as u64).wrapping_add(1536), 16);
	{ let i = words2(iota(0)); stj_u64(v5, v21, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v5, v23, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	return ;
}

/// `delta_start`, called.
pub(super) unsafe fn i22e8c0acf30eba55(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = ifbd28d874d0349d0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i6520cbf02770c0e5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `phase_bloom_set`, called.
pub(super) unsafe fn i2317292b74b96d04(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(220u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i8e6a559207f60924(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(232u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i3ef154ba7e330d8a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v32, v33, v22, bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v34); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
			v37 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = if605652097b714e1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46); let ys = [0; 8]; let b = bits(&v49); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68); let ys = [0; 8]; let b = bits(&v71); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		} else {
			return ;
		}
	}
}

/// `unheld_one`, called.
pub(super) unsafe fn i23554d6faee4fc65(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v130: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v137: R<4>;
	let mut v138: i32;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v147: u32;
	'b3: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v21 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v4, a0, a1, a2);
		v22 = cne_r(v21, splat(4294967295u32 as u32));
		v23 = v22;
		v24 = and_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, a0, v21);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v24, 80);
			v31 = i931f5fd36f603f78(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, splat64(a0 as u64), splat(a1 as u32), v21, v27, a2);
			v32 = bsl_r(v24, v31, v22);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v22;
			break 'b3;
		}
	}
	'b8: {
		v37 = ceq_r(v35, R([vdupq_n_u32(0); 2]));
		v38 = and_r(v4, v37);
		v39 = bic_r(v4, v38);
		v40 = any(&v39);
		if v40 {
			'b9: {
				v42 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, a0, a1, a2);
				v43 = fla((cx.fp as u64).wrapping_add(15616), 80);
				i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, a0, v42);
				v45 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v39, 80);
				v47 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, v43, a2, splat(a5 as u32));
				v49 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v51 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v49 < v51)) {
					(v59, v60, v61, v62, v63, v64) = (v39, splat(0u32 as u32), splat(v49 as u32), splat(0u32 as u32), v38, v13);
					break 'b9;
				} else {
					(v59, v60, v61, v62, v63, v64) = (v39, splat(0u32 as u32), splat(v51 as u32), splat(0u32 as u32), v38, v13);
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v65 = any(&v59);
					if v65 {
						v71 = clt_r(v60, v61);
						v72 = and_r(v59, v71);
						v73 = any(&v72);
						if v73 {
							'b19: {
								v77 = R(core::array::from_fn(|r| vshlq_u32(add_r(v60, v61).0[r], vdupq_n_s32(-1))));
								v78 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v72, a3, v77, 0u32);
								v80 = eq64(v78, v47);
								v81 = and_r(v72, v80);
								v82 = any(&v81);
								if v82 {
									v86 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v77);
									v92 = ld_u32((0u64.wrapping_add((v86 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v81, v87), 1);
									v94 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v95 = and_r(v81, v94);
									v96 = bsl_r(v95, splat(0u32 as u32), v62);
									v97 = orr_r(v63, v95);
									v98 = bic_r(v81, v64);
									v99 = bic_r(v98, v97);
									v100 = orr_r(v64, v99);
									(v103, v104, v105) = (v100, v97, v96);
									break 'b19;
								} else {
									(v103, v104, v105) = (v64, v63, v62);
									break 'b19;
								}
							}
							v106 = bic_r(v72, v103);
							v107 = bic_r(v106, v104);
							v109 = lt64s(v78, v47);
							v110 = and_r(v107, v109);
							v111 = bic_r(v107, v109);
							v113 = bsl_r(v110, add_r(v77, splat(1u32 as u32)), v60);
							v114 = bsl_r(v111, v77, v61);
							(v59, v60, v61, v62, v63, v64) = (v107, v113, v114, v105, v104, v103);
							continue 'l9;
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				v67 = bic_r(v39, v63);
				v68 = any(&v67);
				if v68 {
					'b24: {
						if ((a6 != 0u64)) {
							'b27: {
								if v68 {
									if ((0u32 < a4)) {
										v123 = 0u32;
										'l28: loop {
											v124 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v67, a0, a1, a2);
											i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v67, a0, v124);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v67, 80);
											v127 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v67, v43, a2, splat(v123 as u32));
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, a6, a7, v123, v127);
											if v68 {
												v147 = v123.wrapping_add(1u32);
												if v68 {
													if ((v147 < a4)) {
														v123 = v147;
														continue 'l28;
													} else {
														break 'b27;
													}
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v130 = ((-1i64 as i32) as u32);
							v132 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v133 = mul_r(splat(4u32 as u32), a7);
							v137 = add64(splat64(a6 as u64), add64(splat64(v132 as u64), cat_w(v133, R([vdupq_n_u32(0); 2]))));
							v138 = (v130 as i32);
							{ let i = words2(v133); stj_u32(v67, splat(v138 as u32), |j| ((0u64.wrapping_add((v132 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i1f15a5c79e97ee4e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v67, a6, a7, v138);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v121 = bsl_r(v67, splat(1u32 as u32), v62);
					v55 = v121;
					break 'b8;
				} else {
					v55 = v62;
					break 'b8;
				}
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v55;
}

/// `rr_number`, called.
pub(super) unsafe fn i2391d32759959358(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: u32;
	let mut v70: bool;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u64;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v74: u8;
	let mut v76: bool;
	let mut v79: bool;
	let mut v84: u64;
	let mut v85: u8;
	let mut v97: u32;
	let mut v91: u8;
	let mut v81: u32;
	let mut v104: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: bool;
	let mut v113: u8;
	let mut v115: u32;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v129: u64;
	let mut v126: R<2>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: bool;
	let mut v136: u64;
	let mut v156: i64;
	let mut v160: i64;
	let mut v158: i64;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v162: bool;
	let mut v145: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v25 = false;
		v27 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v28 = a0.wrapping_add(8u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = i76b59c340849040b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v5, v29, v30, v31, a1);
		v37 = (((v27.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((v37 & 65535u32)) != 44u32)) {
			v70 = false;
			break 'b3;
		} else {
			'b6: {
				v42 = (cx.fp as u64).wrapping_add(4608);
				core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
				v44 = (((a0 as u64)) as *const u64).read_unaligned();
				(((v42 as u64)) as *mut u64).write_unaligned(v44);
				v46 = (cx.fp as u64).wrapping_add(4616);
				v47 = (((v28 as u64)) as *const u64).read_unaligned();
				v48 = (((v28 as u64)) as *const u64).read_unaligned();
				v49 = i88c7ba86d6b18d70(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v5, v47, v30, v48, a1);
				(((v46 as u64)) as *mut u32).write_unaligned(v49);
				v51 = (cx.fp as u64).wrapping_add(4620);
				v52 = (((v28 as u64)) as *const u64).read_unaligned();
				v53 = (((v28 as u64)) as *const u64).read_unaligned();
				v54 = i13be4bd3ac5277f7(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v5, v52, v30, v53, a1);
				(((v51 as u64)) as *mut u32).write_unaligned(v54);
				v56 = (cx.fp as u64).wrapping_add(4624);
				(((v56 as u64)) as *mut u8).write_unaligned((false as u8));
				v58 = (cx.fp as u64).wrapping_add(5632);
				core::ptr::copy((v42 as u64) as *const u8, (v58 as u64) as *mut u8, 24);
				v60 = (cx.fp as u64).wrapping_add(1536);
				core::ptr::copy((v58 as u64) as *const u8, (v60 as u64) as *mut u8, 24);
				v63 = (((v60.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v65 = (((v60.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = (((v60.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = (v65 < v67);
				if v68 {
					v74 = (((v63.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v76 = (((v74 as i32)) == (45i64 as i32));
					v79 = v76;
					break 'b6;
				} else {
					v79 = v68;
					break 'b6;
				}
			}
			'b11: {
				if v68 {
					'b12: {
						v84 = v63.wrapping_add(((v65 as u64)));
						v85 = (((v84 as u64)) as *const u8).read_unaligned();
						if ((((v85 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v91 = (((v84 as u64)) as *const u8).read_unaligned();
							if ((((v91 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v97 = v65;
								break 'b11;
							}
						}
					}
					v81 = v65.wrapping_add(1u32);
					v97 = v81;
					break 'b11;
				} else {
					v97 = v65;
					break 'b11;
				}
			}
			if ((v97 == v67)) {
				v70 = false;
				break 'b3;
			} else {
				'b19: {
					if v79 {
						v104 = 9223372036854775808u64;
						break 'b19;
					} else {
						v104 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v97 < v67)) {
						(v107, v108, v109, v110) = (v97, 0u64, v9, v25);
						'l22: loop {
							'b33: {
								'b28: {
									v113 = (((v63.wrapping_add(((v107 as u64))) as u64)) as *const u8).read_unaligned();
									v115 = ((v113 as u32)).wrapping_sub(48u32);
									if ((v115 > 9u32)) {
										break 'b28;
									} else {
										v129 = (v115 as u64);
										if ((v108 > v104.wrapping_sub(v129).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v136 = v108.wrapping_mul(10u64).wrapping_add(v129);
											(v138, v139, v140) = (v109, v136, v110);
											break 'b33;
										}
									}
								}
								v126 = orr_r(v109, v5);
								(v138, v139, v140) = (v126, v108, false);
								break 'b33;
							}
							v141 = bic_r(v5, v138);
							v142 = any(&v141);
							if v142 {
								v145 = if any(&v141) { v107.wrapping_add(1u32) } else { v107 };
								if v142 {
									if ((v145 < v67)) {
										(v107, v108, v109, v110) = (v145, v139, v138, v140);
										continue 'l22;
									} else {
										(v118, v119, v120) = (v138, v139, v140);
										break 'b23;
									}
								} else {
									(v118, v119, v120) = (v138, v139, v140);
									break 'b23;
								}
							} else {
								(v118, v119, v120) = (v138, v139, v140);
								break 'b23;
							}
						}
					} else {
						(v118, v119, v120) = (v9, 0u64, v25);
						break 'b23;
					}
				}
				v121 = bic_r(v5, v118);
				v122 = any(&v121);
				if v122 {
					'b34: {
						if v79 {
							v156 = (0u64.wrapping_sub(v119) as i64);
							v160 = v156;
							break 'b34;
						} else {
							v158 = (v119 as i64);
							v160 = v158;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v160);
					v162 = if any(&v121) { true } else { v120 };
					v70 = v162;
					break 'b3;
				} else {
					v70 = v120;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `wv_find`, called.
pub(super) unsafe fn i23c1464f122de704(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	v1 = k;
	v17 = R([vdupq_n_u32(0); 2]);
	v21 = 0u32;
	v23 = lda_u32(add64(a7, splat64(320u64 as u64)), v1);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = ie343f281269f2d21(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31, v32) = (v1, 0u32, v26, splat(v21 as u32), v17);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(splat(v29 as u32), v24);
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v52 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v42);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = iafe81fc4c706492c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v80 = v29.wrapping_add(1u32);
						(v28, v29, v30, v31, v32) = (v77, v80, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `sk_varint`, called.
pub(super) unsafe fn i23e3d90355e449da(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v19: u64;
	let mut v21: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<4>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = idb86a387a8ee254a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v23, a0);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
								continue 'l3;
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
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = i54c1057523e0ba85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `seq_line`, called.
pub(super) unsafe fn i24327641c089232b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<2>;
	let mut v77: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v77 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words2(iota(0)); stj_u32(v2, v48, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, splat(v63 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `own_alive`, called.
pub(super) unsafe fn i243469d0ca89aa6d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `clif_col_at`, called.
pub(super) unsafe fn i2438a872eb476190(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn i244e1bf3d155e5be(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i24f60bba89daf850(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ord_place`, called.
pub(super) unsafe fn i2451e15604ed7946(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v11 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(splat(a3 as u32), v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), splat(a3 as u32));
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i1a9c3c7cdc0f4224(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, splat(a4 as u32));
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `anti_rows_clear_items_n`, called.
pub(super) unsafe fn i2497cebae41db9e4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe fn i24ca26025a4d5650(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v8: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u32;
	let mut v33: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v71: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v83: u32;
	let mut v68: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v92: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: bool;
	let mut v93: u32;
	let mut v97: u32;
	'b3: {
		v8 = k;
		v27 = a3.wrapping_shr(3u32 as u32);
		v28 = i0600c3fb2a821e29(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v27);
		v29 = v27.wrapping_mul(8u32);
		v30 = a3.wrapping_sub(v29);
		if ((v30 == 0u32)) {
			v33 = (v28 as u32);
			v44 = v33;
			break 'b3;
		} else {
			'b8: {
				v39 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((((v39.wrapping_shr(4u32 as u32) & 15u32)) == 1u32)) {
					v47 = i466888467f4c0d90(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, 2u32, v29.wrapping_shr(10u32 as u32));
					v49 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, a0, v47, ((v29 & 1023u32)), 8u32);
					v50 = (!0u64);
					v54 = v50.wrapping_shr(((7u32.wrapping_sub(v30).wrapping_mul(8u32) as u64)) as u32);
					v56 = (v54 & ((!255u64)));
					v57 = (v49 & v56);
					v58 = (!v57);
					if ((((((((!(((((v58 & 9187201950435737471u64)).wrapping_add(9187201950435737471u64)) | v58)))) & 9259542123273814144u64)) & v56)) == 0u64)) {
						v71 = (v57 & 71777214294589695u64);
						v74 = v71.wrapping_add(((v57.wrapping_shr(8u64 as u32) & 71777214294589695u64)));
						v75 = (v74 & 281470681808895u64);
						v78 = v75.wrapping_add(((v74.wrapping_shr(16u64 as u32) & 281470681808895u64)));
						v79 = (v78 & 4294967295u64);
						v83 = (v28.wrapping_add(v79.wrapping_add(v78.wrapping_shr(32u64 as u32))) as u32);
						v44 = v83;
						break 'b3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b12: {
				v68 = v29.wrapping_add(1u32);
				if ((v68 <= a3)) {
					(v86, v87) = (v68, v28);
					'l11: loop {
						v88 = i7578ca042beff589(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, 1u32, v86);
						v89 = v87.wrapping_add(v88);
						v90 = any(&v8);
						if v90 {
							v97 = v86.wrapping_add(1u32);
							if v90 {
								if ((v97 <= a3)) {
									(v86, v87) = (v97, v89);
									continue 'l11;
								} else {
									v92 = v89;
									break 'b12;
								}
							} else {
								v92 = v89;
								break 'b12;
							}
						} else {
							v92 = v89;
							break 'b12;
						}
					}
				} else {
					v92 = v28;
					break 'b12;
				}
			}
			v93 = (v92 as u32);
			v44 = v93;
			break 'b3;
		}
	}
	return v44;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe fn i24d849eb74a6d362(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i2d9f23d9decfe8ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `member_serves`, called.
pub(super) unsafe fn i24ee2e8525aba3ea(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 2]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = ifda050184cd098bf(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

