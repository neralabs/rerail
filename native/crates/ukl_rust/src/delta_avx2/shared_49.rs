//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cb6e3b1d191f2df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v25: R<1>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v151: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v278: bool;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v280: R<1>;
	let mut v196: u32;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v197: bool;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v325: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 1]);
		v32 = 0u32;
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words1(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			{ let i = words1(v86); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v92 = v83;
			break 'b3;
		} else {
			v92 = v25;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = fla((cx.fp as u64).wrapping_add(10240), 64);
			v97 = fla((cx.fp as u64).wrapping_add(12288), 64);
			if2833326c810d58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, a3, a2, a5, v47);
			v99 = fla((cx.fp as u64).wrapping_add(31232), 64);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v93, 64);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12288), &v93, 64);
			v103 = ceq_r(v53, splat(4294967295u32 as u32));
			v104 = bic_r(v93, v103);
			v107 = bsl_w(v104, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v53, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v108 = add_r(v49, splat(420u32 as u32));
			v111 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v108), 1);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 1]));
			v114 = eq64(v112, splat64(0u64 as u64));
			v115 = and_r(v93, v114);
			v116 = bsl_w(v115, splat64(1u64 as u64), v112);
			v117 = fla((cx.fp as u64).wrapping_add(14848), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v119 = fla((cx.fp as u64).wrapping_add(15104), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v121 = fla((cx.fp as u64).wrapping_add(15360), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v123 = fla((cx.fp as u64).wrapping_add(15616), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v125 = fla((cx.fp as u64).wrapping_add(16128), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v127 = fla((cx.fp as u64).wrapping_add(16384), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v129 = fla((cx.fp as u64).wrapping_add(16640), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v131 = fla((cx.fp as u64).wrapping_add(16896), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v133 = fla((cx.fp as u64).wrapping_add(17152), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v135 = fla((cx.fp as u64).wrapping_add(17408), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v137 = fla((cx.fp as u64).wrapping_add(17664), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v139 = fla((cx.fp as u64).wrapping_add(17920), 4);
			{ let i = words1(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			if ((a6 != 0u64)) {
				i6ad465118a400340(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a2, v49, a6, a5);
				v151 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v146 = i5ceda94bcdb8740a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, splat64(a0 as u64), v96, v107, splat(0u32 as u32), v119, v133, splat64(a2 as u64), false, v127);
					v147 = v146;
					v148 = and_r(v93, v147);
					v149 = any(&v148);
					if v149 {
						v179 = i5ceda94bcdb8740a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v148, splat64(a0 as u64), v96, v107, splat(1u32 as u32), v121, v135, splat64(a2 as u64), false, v129);
						v180 = bsl_r(v148, v179, v146);
						v183 = v180;
						break 'b12;
					} else {
						v183 = v146;
						break 'b12;
					}
				}
				'b20: {
					v184 = ceq_r(v146, R([vdupq_n_u32(0); 1]));
					v187 = orr_r(v184, ceq_r(v183, R([vdupq_n_u32(0); 1])));
					v188 = and_r(v93, v187);
					v189 = bic_r(v93, v187);
					v190 = any(&v188);
					if v190 {
						i563c9b82344092db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, a2, v49);
						{ let i = words1(iota(0)); stj_u64(v188, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v196 = 3u32;
						break 'b20;
					} else {
						v196 = v32;
						break 'b20;
					}
				}
				v197 = any(&v189);
				if v197 {
					'b30: {
						v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(8 * r))));
						v200 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(8 * r))));
						v202 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v203 = clt_r(v199, v201);
						v204 = ceq_r(v199, v201);
						v208 = orr_r(v203, and_r(v204, lt64(v200, v202)));
						v209 = bic_r(v189, v208);
						v210 = bsl_r(v209, splat(0u32 as u32), splat(1u32 as u32));
						v211 = and_r(v189, v208);
						v212 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v213 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v214 = bsl_w(v209, v213, v212);
						v215 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(8 * r))));
						v216 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(8 * r))));
						v217 = bsl_r(v209, v216, v215);
						v219 = bsl_r(v189, bsl_r(v209, splat(1u32 as u32), splat(2u32 as u32)), splat(v196 as u32));
						v220 = ceq_r(v69, splat(2u32 as u32));
						v221 = v220;
						v222 = bic_r(v189, v221);
						v223 = any(&v222);
						if v223 {
							v226 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
							v228 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v222, shr64(v226, (16u64 as u32) % 64), v116);
							v230 = bsl_r(v222, ge64(v228, splat64(250u64 as u64)), v220);
							v233 = v230;
							break 'b30;
						} else {
							v233 = v220;
							break 'b30;
						}
					}
					'b33: {
						v234 = v233;
						v235 = and_r(v189, v234);
						v236 = any(&v235);
						if v236 {
							v240 = ia41dba3862ec4245(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, splat64(a0 as u64), v96, v107, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v241 = bsl_r(v235, v240, v233);
							v244 = v241;
							break 'b33;
						} else {
							v244 = v233;
							break 'b33;
						}
					}
					'b36: {
						v245 = v244;
						v246 = and_r(v189, v245);
						v247 = any(&v246);
						if v247 {
							v249 = i5ceda94bcdb8740a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, splat64(a0 as u64), v96, v107, splat(2u32 as u32), v123, v137, splat64(a2 as u64), false, v131);
							v250 = bsl_r(v246, v249, v244);
							v253 = v250;
							break 'b36;
						} else {
							v253 = v244;
							break 'b36;
						}
					}
					'b39: {
						v254 = v253;
						v255 = and_r(v189, v254);
						v256 = any(&v255);
						if v256 {
							v258 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17664)) as *const u32).add(8 * r))));
							v259 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
							v260 = clt_r(v258, v217);
							v261 = ceq_r(v258, v217);
							v265 = bsl_r(v255, orr_r(v260, and_r(v261, lt64(v259, v214))), v253);
							v268 = v265;
							break 'b39;
						} else {
							v268 = v253;
							break 'b39;
						}
					}
					v269 = v268;
					v270 = and_r(v189, v269);
					v271 = bsl_r(v270, splat(2u32 as u32), v210);
					v272 = bsl_r(v270, splat(5u32 as u32), v219);
					v273 = i5ceda94bcdb8740a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, splat64(a0 as u64), v96, v107, v271, v117, v139, splat64(a2 as u64), true, v125);
					v151 = v272;
					break 'b8;
				} else {
					v151 = splat(v196 as u32);
					break 'b8;
				}
			}
		}
		v152 = add_r(v49, splat(0u32 as u32));
		v154 = add64(splat64(a2 as u64), cat_w(v152, R([vdupq_n_u32(0); 1])));
		v155 = ld64n((cx.fp as u64).wrapping_add(14848) as u64);
		{ let i = words1(v152); stj_u64(v93, shr64(v155, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v158 = add_r(v49, splat(8u32 as u32));
		v160 = add64(splat64(a2 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
		v161 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
		{ let i = words1(v158); stj_u64(v93, shr64(v161, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v164 = add_r(v49, splat(16u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v164); stj_u32(v93, v151, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v168 = add_r(v49, splat(20u32 as u32));
		v170 = add64(splat64(a2 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
		v171 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(16128)) as *const u32).add(8 * r))));
		{ let i = words1(v168); stj_u32(v93, v171, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v173 = add_r(v47, splat(44u32 as u32));
		v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 1])));
		v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v173), 1);
		v177 = add_r(v47, splat(48u32 as u32));
		(v275, v276, v277) = (v93, splat(0u32 as u32), v177);
		'l11: loop {
			'b19: {
				v278 = any(&v275);
				if v278 {
					v293 = add_r(v47, splat(24u32 as u32));
					v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v275, v293), 1);
					v298 = clt_r(v276, v296);
					v299 = and_r(v275, v298);
					v300 = any(&v299);
					if v300 {
						v303 = add_r(v277, splat(8u32 as u32));
						v306 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v299, v303), 1);
						v311 = bsl_r(v299, add_r(v277, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v306)))), v277);
						v312 = bic_r(v299, v92);
						v313 = any(&v312);
						if v313 {
							v317 = bsl_r(v312, add_r(v276, splat(1u32 as u32)), v276);
							(v275, v276, v277) = (v312, v317, v311);
							continue 'l11;
						} else {
							v280 = v311;
							break 'b19;
						}
					} else {
						v280 = v277;
						break 'b19;
					}
				} else {
					v280 = v277;
					break 'b19;
				}
			}
			'b27: {
				v281 = add_r(v280, splat(12u32 as u32));
				v283 = add64(splat64(a1 as u64), cat_w(v281, R([vdupq_n_u32(0); 1])));
				v284 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
				v285 = and_r(v284, splat(16777216u32 as u32));
				v286 = add_r(v49, splat(24u32 as u32));
				v287 = i6ae7b4e6cdd740f7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, v61, v65, v47, a2, v286, true);
				v289 = cne_r(v287, splat(0u32 as u32));
				v290 = and_r(v93, v289);
				v291 = any(&v290);
				if v291 {
					v320 = i6ae7b4e6cdd740f7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v290, a0, a1, v61, v65, v47, a2, v286, false);
					{ let i = words1(v164); stj_u32(v290, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words1(v173); stj_u32(v93, v176, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v325 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
			{ let i = words1(v281); stj_u32(v93, orr_r(v325, v285), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cc68219bc37a44a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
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
		v15 = (l64(a0)[first(&v3) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v29 = i12db7c124e0f3a5f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v22, v28);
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
				v55 = i5ad7be2a598208ee(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla((cx.fp as u64).wrapping_add(10240), 368);
						v65 = fla((cx.fp as u64).wrapping_add(22016), 368);
						v66 = (l64(a0)[first(&v60) & 7] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							ibeba08aba06e23ae(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla((cx.fp as u64).wrapping_add(69632), 368);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(69632), &v60, 368);
							break 'b10;
						} else {
							ifd1affbf6739c015(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla((cx.fp as u64).wrapping_add(69632), 368);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(69632), &v60, 368);
							break 'b10;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v60, 368);
					v82 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ib5354c84961fa4f2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v106, v64);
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
			v36 = ia0fd9c104191269e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `consolidate_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cd277bc27028d9f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v142 = iffddccb4c0422a87(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `cache_index_room`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cf63458c37a4e4f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cfb18ac134a8664(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v5: R<1>;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v25: u64;
	let mut v26: u64;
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
	let mut v53: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v94: u64;
	'b3: {
		v5 = k;
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const i64).read_unaligned();
		v21 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(8192);
		v27 = (cx.fp as u64).wrapping_add(15872);
		(((v27 as u64)) as *mut u32).write_unaligned(0u32);
		v29 = (cx.fp as u64).wrapping_add(15876);
		(((v29 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = (cx.fp as u64).wrapping_add(15880);
		(((v31 as u64)) as *mut u32).write_unaligned(0u32);
		v33 = (cx.fp as u64).wrapping_add(15884);
		(((v33 as u64)) as *mut u32).write_unaligned(0u32);
		v35 = (cx.fp as u64).wrapping_add(15888);
		(((v35 as u64)) as *mut u32).write_unaligned(v18);
		v37 = (cx.fp as u64).wrapping_add(15896);
		(((v37 as u64)) as *mut i64).write_unaligned(v19);
		v39 = (cx.fp as u64).wrapping_add(15904);
		(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v41 = (cx.fp as u64).wrapping_add(15912);
		(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v43 = (cx.fp as u64).wrapping_add(15920);
		(((v43 as u64)) as *mut u64).write_unaligned(1u64);
		v45 = (cx.fp as u64).wrapping_add(15928);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		v47 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v27 as u64) as *const u8, (v47 as u64) as *mut u8, 64);
		v49 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 64);
		core::ptr::copy((v49 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		if v21 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v62 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v64 = 64u32.wrapping_sub(((v62 as u32)));
				v65 = (v18 as u64);
				v70 = v65.wrapping_mul(((v64 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v71 = (a1 as u64);
				v76 = v71.wrapping_mul(((v23 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v70.wrapping_add(v76) >= v25)) {
					v80 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v26 as u64) as *const u8, (v80 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v26 as u64)) as *mut u32).write_unaligned(5u32);
					v84 = (cx.fp as u64).wrapping_add(8196);
					(((v84 as u64)) as *mut u32).write_unaligned(v23);
					v86 = (cx.fp as u64).wrapping_add(8200);
					(((v86 as u64)) as *mut u32).write_unaligned(v64);
					v88 = (cx.fp as u64).wrapping_add(8204);
					(((v88 as u64)) as *mut u32).write_unaligned(a1);
					v90 = (cx.fp as u64).wrapping_add(8240);
					(((v90 as u64)) as *mut u64).write_unaligned(v70);
					v92 = (cx.fp as u64).wrapping_add(8248);
					(((v92 as u64)) as *mut u64).write_unaligned(v76);
					v94 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v26 as u64) as *const u8, (v94 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v53 = (cx.fp as u64).wrapping_add(13312);
	core::ptr::copy((v26 as u64) as *const u8, (v53 as u64) as *mut u8, 64);
	return ;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d17a6a717293598(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d5d73b4389ac7e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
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
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v150: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v156: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v123);
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = v124.wrapping_add(((((v126 as u32)) as u64)));
					if v101 {
						v150 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v150)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = v121.wrapping_add(v135);
								v138 = (((v129.wrapping_add(v135) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								if v101 {
									v156 = v132.wrapping_add(1u32);
									if v101 {
										if ((v156 < v150)) {
											v132 = v156;
											continue 'l18;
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
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v141);
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, v144);
				v147 = (((v145.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v142, v147);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d8bfc0d70f331c7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9db6c7090e1ba5a6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = i96b5e8d7b0c7938a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = i96b5e8d7b0c7938a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9db702c17d04c86a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e288604b9e80f48(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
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
				v23 = a0.wrapping_add(((2656u32.wrapping_add(16u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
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
							v46 = 2656u32.wrapping_add(16u32.wrapping_mul(v43));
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
														v97 = 2656u32.wrapping_add(16u32.wrapping_mul(v95));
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
															v109 = i6556c5378f99627d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v95, v92);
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
								v181 = 2656u32.wrapping_add(16u32.wrapping_mul(v178));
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

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e68ff79b1618492(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v22 = fla((cx.fp as u64).wrapping_add(3584), 480);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v3, 480);
	v24 = fla((cx.fp as u64).wrapping_add(3804), 480);
	v25 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v26 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v27 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v28 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v29 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v31 = cge_r(v26, v29);
	v32 = and_r(v3, v31);
	v33 = bic_r(v3, v32);
	v34 = any(&v33);
	if v34 {
		v36 = i6415297ba7adb90d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v33, a0, v22, v26);
		v37 = fla((cx.fp as u64).wrapping_add(22784), 480);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(3584), &v33, 480);
		v39 = i6415297ba7adb90d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v33, a0, v37, v26);
		v43 = lda_u32(add64(a0, cat_w(add_r(v39, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v33);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = and_r(v33, v45);
		v47 = orr_r(v32, v46);
		v48 = bic_r(v33, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u64(a1, v48);
			v57 = lda_u32(add64(v52, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v48);
			v58 = lda_u64(a1, v48);
			v59 = add64(a1, splat64(20u64 as u64));
			v60 = lda_u32(v59, v48);
			v65 = lda_u64(add64(v58, cat_w(add_r(v60, mul_r(splat(8u32 as u32), v57)), R([vdupq_n_u32(0); 1]))), v48);
			v66 = add_r(v36, splat(32u32 as u32));
			v67 = (!3u32);
			v69 = cat_w(and_r(v66, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
			v72 = lda_u32(add64(a0, cat_w(v66, R([vdupq_n_u32(0); 1]))), v48);
			v76 = lo::<1, 2>(add64(v69, mul64(sx64(v72), splat64((4i64 as i64) as u64))));
			v77 = lo::<1, 2>(v65);
			v78 = fla((cx.fp as u64).wrapping_add(3812), 480);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(3812)) as *const u8, iota(0), 480);
			v86 = lda_u32(add64(a0, cat_w(add_r(v76, mul_r(splat(4u32 as u32), and_r(v77, sub_r(v79, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v48);
			v88 = lo::<1, 2>(shr64(v65, (32u64 as u32) % 64));
			v89 = (!1u32);
			v90 = and_r(v88, splat(v89 as u32));
			(v93, v94, v95) = (v48, v28, v9);
			'l5: loop {
				v96 = any(&v93);
				if v96 {
					v98 = cgt_r(v94, v86);
					v102 = and_r(v98, cgt_r(add_r(v94, splat(8u32 as u32)), v28));
					v103 = and_r(v93, v102);
					v104 = any(&v103);
					if v104 {
						'b14: {
							v107 = lda_u64(a1, v103);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
							v116 = lda_u32(add64(v107, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v26, v108), v94), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v103);
							v117 = lda_u64(a1, v103);
							v118 = lda_u32(v59, v103);
							v123 = lda_u64(add64(v117, cat_w(add_r(v118, mul_r(splat(8u32 as u32), v116)), R([vdupq_n_u32(0); 1]))), v103);
							v128 = cne_r(and_r((lo::<1, 2>(shr64(v123, (32u64 as u32) % 64))), splat(v89 as u32)), v90);
							v129 = and_r(v103, v128);
							v130 = bic_r(v103, v95);
							v131 = bic_r(v130, v129);
							v132 = bic_r(v131, v47);
							v133 = any(&v132);
							if v133 {
								'b15: {
									v136 = add64(v22, splat64(232u64 as u64));
									v137 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v138 = bsl_r(v132, { let w0 = words1(v116); let w1 = words1(v137); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v139 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v140 = bsl_r(v132, { let w0 = words1(v57); let w1 = words1(v139); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v141 = add64(v22, splat64(56u64 as u64));
									v142 = cat_w(v26, R([vdupq_n_u32(0); 1]));
									v144 = add64(v141, mul64(v142, splat64(32u64 as u64)));
									v145 = add64(v22, splat64(16u64 as u64));
									v148 = lda_u32(add64(v145, mul64(v142, splat64(4u64 as u64))), v132);
									v149 = i9a85ec64510758da(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v132, v136, v138, v140, v144, v148);
									v150 = v149;
									v151 = and_r(v132, v150);
									v152 = any(&v151);
									if v152 {
										v160 = add_r(v36, splat(48u32 as u32));
										v162 = cat_w(and_r(v160, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
										v165 = lda_u32(add64(a0, cat_w(v160, R([vdupq_n_u32(0); 1]))), v151);
										v169 = lo::<1, 2>(add64(v162, mul64(sx64(v165), splat64((4i64 as i64) as u64))));
										v173 = add64(a0, cat_w(add_r(v169, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1])));
										v174 = lda_u32(v173, v151);
										sta_u32(v173, v151, orr_r(v174, splat(1u32 as u32)));
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v179 = orr_r(v95, v132);
								v155 = v179;
								break 'b14;
							} else {
								v155 = v95;
								break 'b14;
							}
						}
						v156 = bic_r(v103, v155);
						v157 = bic_r(v156, v47);
						v158 = any(&v157);
						if v158 {
							v182 = bsl_r(v157, sub_r(v94, splat(1u32 as u32)), v94);
							(v93, v94, v95) = (v157, v182, v155);
							continue 'l5;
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

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8955a00d9091ad(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e9dcfc9885bd09f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ea6820b1d748419(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v25: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i3c8ffae8525e7ed3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, splat(v15 as u32), splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i739ca91fcaa49d09(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ib912799e491ece91(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v43, a0, a1, v18);
						v48 = bsl_r(v43, v47, v18);
						(v17, v18, v19, v20) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `wave_semi_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ebfef761d39c420(cx: Cx) {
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
	i6284d5697e82e942(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ed30fc6ce807cb4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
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
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v170: u32;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v186: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
									cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla((cx.fp as u64).wrapping_add(27904), 216);
									v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
									i0b4d222b3317e6ed(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, true);
									v151 = fla((cx.fp as u64).wrapping_add(66560), 216);
									cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(66560), &v115, 216);
									cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(34816), &v115, 216);
									v154 = fla((cx.fp as u64).wrapping_add(41728), 64);
									v155 = v142.wrapping_add(4u64);
									v156 = (((v155 as u64)) as *const u32).read_unaligned();
									v157 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v156 as u32));
									v158 = fla((cx.fp as u64).wrapping_add(28116), 216);
									v159 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
									v160 = fla((cx.fp as u64).wrapping_add(43776), 64);
									v161 = (l64(v157)[first(&v115) & 7] as u64);
									v163 = eq64(v157, splat64(v161 as u64));
									v164 = bic_r(v115, v163);
									v165 = any(&v164);
									if v165 {
										i37bfe693f9481147(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v157, v159);
										v174 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									} else {
										i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v161, v159);
										v178 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v182 = (((v155 as u64)) as *const u32).read_unaligned();
								v183 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v182 as u32));
								v184 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
								v168 = v184;
								break 'b27;
							} else {
								v168 = splat(v44 as u32);
								break 'b27;
							}
						}
						v170 = (words1(bsl_r(v137, splat(0u32 as u32), v168))[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v170);
						if v62 {
							v186 = v85.wrapping_add(1u32);
							if v62 {
								if ((v186 < v47)) {
									v85 = v186;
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

/// `wv_hole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ee9526312443e6a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v47: R<1>;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 7] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, splat(0u32 as u32));
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(v26, v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					v38 = add64(a0, cat_w(add_r(v21, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 1])));
					v40 = ceq_r(v26, splat(0u32 as u32));
					v41 = bic_r(v31, v40);
					sta_u32(v38, v31, bsl_r(v41, splat(0u32 as u32), splat(4294967295u32 as u32)));
					if v32 {
						v47 = bsl_r(v31, add_r(v26, splat(1u32 as u32)), v26);
						(v25, v26) = (v31, v47);
						continue 'l3;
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
		ifa57f1583d458002(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
		return ;
	}
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f212e26ea30964d(cx: Cx) {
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
	ie1ea1a5cfee894fb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f328d4e35ca6712(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i65ccf7c4c739ed11(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v19, v20);
			v27 = fla((cx.fp as u64).wrapping_add(14592), 80);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v23, 80);
			v31 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, v27, v20, a4);
			v32 = bsl_w(v23, v31, splat64((0i64 as i64) as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v35;
}

/// `probe_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f8a4d65a89922e9(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v160: bool;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v115: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v132: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v193: bool;
	let mut v393: R<1>;
	let mut v147: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v223: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v236: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v278: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v247: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v328: R<1>;
	let mut v334: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v364: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v379: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			(v41, v42, v43) = (v2, v4, splat(v20 as u32));
			'l3: loop {
				(v45, v46, v47) = (v41, v42, v43);
				'l5: loop {
					'b10: {
						v48 = any(&v45);
						if v48 {
							v54 = lda_u32(add64(a0, splat64(320u64 as u64)), v45);
							v55 = ceq_r(v54, splat(3u32 as u32));
							v56 = v55;
							v57 = and_r(v45, v56);
							v58 = add64(a0, splat64(328u64 as u64));
							v59 = lda_u32(v58, v57);
							v62 = and_r(v55, cne_r(v59, splat(0u32 as u32)));
							v63 = and_r(v45, v62);
							v64 = any(&v63);
							if v64 {
								'b15: {
									v67 = lda_u32(v58, v63);
									v68 = sub_r(v67, splat(1u32 as u32));
									v69 = add64(a0, splat64(184u64 as u64));
									v71 = lda_u32(add64(v69, splat64(44u64 as u64)), v63);
									v72 = add_r(v71, v68);
									v73 = lda_u64(v69, v63);
									v75 = lda_u64(add64(a0, splat64(344u64 as u64)), v63);
									v81 = lda_u32(add64(v73, add64(v75, cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 1])))), v63);
									sta_u32(v58, v63, v81);
									v84 = lda_u32(add64(a0, splat64(304u64 as u64)), v63);
									v85 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v63, a0, v69, v72, v84);
									v86 = cne_r(v85, splat((0i64 as i32) as u32));
									v87 = v86;
									v88 = bic_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										v92 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v88, a0, v69, v72);
										v93 = bsl_r(v88, v92, v86);
										v96 = v93;
										break 'b15;
									} else {
										v96 = v86;
										break 'b15;
									}
								}
								'b26: {
									v97 = v96;
									v98 = and_r(v63, v97);
									v99 = bic_r(v63, v98);
									v100 = bic_r(v99, v46);
									v101 = any(&v100);
									if v101 {
										'b32: {
											v104 = lda_u32(add64(a0, splat64(308u64 as u64)), v100);
											v106 = lda_u32(add64(a0, splat64(312u64 as u64)), v100);
											v107 = ic60de60df8b1d3ea(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v100, a0, v104, v106, v69, v72);
											v108 = v107;
											v109 = and_r(v100, v108);
											v110 = any(&v109);
											if v110 {
												'b37: {
													v118 = lda_u64(add64(v69, splat64(72u64 as u64)), v109);
													v120 = ne64(v118, splat64(0u64 as u64));
													v121 = and_r(v109, v120);
													v122 = any(&v121);
													if v122 {
														{ let a = l64(add64(v118, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v121); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b37;
													} else {
														break 'b37;
													}
												}
												v135 = bsl_r(v109, v72, v47);
												v136 = orr_r(v46, v109);
												(v125, v126) = (v136, v135);
												break 'b32;
											} else {
												(v125, v126) = (v46, v47);
												break 'b32;
											}
										}
										v127 = bic_r(v100, v98);
										v128 = bic_r(v127, v125);
										v129 = any(&v128);
										if v129 {
											v139 = lda_u64(add64(v69, splat64(72u64 as u64)), v128);
											v141 = ne64(v139, splat64(0u64 as u64));
											v142 = and_r(v128, v141);
											v143 = any(&v142);
											if v143 {
												{ let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v142); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
												(v113, v114) = (v125, v126);
												break 'b26;
											} else {
												(v113, v114) = (v125, v126);
												break 'b26;
											}
										} else {
											(v113, v114) = (v125, v126);
											break 'b26;
										}
									} else {
										(v113, v114) = (v46, v47);
										break 'b26;
									}
								}
								v115 = bic_r(v63, v113);
								(v45, v46, v47) = (v115, v113, v114);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v50 = bic_r(v41, v46);
						v51 = any(&v50);
						if v51 {
							(v157, v158, v159) = (v50, v46, v47);
							'l16: loop {
								'b29: {
									v160 = any(&v157);
									if v160 {
										v165 = add64(a0, splat64(328u64 as u64));
										v166 = lda_u32(v165, v157);
										v167 = add64(a0, splat64(332u64 as u64));
										v168 = lda_u32(v167, v157);
										v170 = clt_r(v166, v168);
										v171 = and_r(v157, v170);
										v172 = any(&v171);
										if v172 {
											'b40: {
												v175 = add64(a0, splat64(320u64 as u64));
												v176 = lda_u32(v175, v171);
												v178 = ceq_r(v176, splat(1u32 as u32));
												v179 = and_r(v171, v178);
												v180 = bic_r(v171, v178);
												v181 = any(&v179);
												if v181 {
													v185 = lda_u64(add64(a0, splat64(184u64 as u64)), v179);
													v187 = lda_u32(add64(a0, splat64(324u64 as u64)), v179);
													v188 = lda_u32(v165, v179);
													v189 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v179, v185, 0u32, v187, v188);
													v192 = v189;
													break 'b40;
												} else {
													v192 = splat(v20 as u32);
													break 'b40;
												}
											}
											'b49: {
												v193 = any(&v180);
												if v193 {
													'b50: {
														v195 = lda_u32(v175, v180);
														v197 = ceq_r(v195, splat(4u32 as u32));
														v198 = and_r(v180, v197);
														v199 = bic_r(v180, v197);
														v200 = any(&v198);
														if v200 {
															v223 = lda_u32(v165, v198);
															v225 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
															v227 = lda_u32(add64(a0, splat64(340u64 as u64)), v198);
															v232 = lda_u32(add64(v225, cat_w(add_r(v227, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1]))), v198);
															v235 = v232;
															break 'b50;
														} else {
															v235 = splat(v20 as u32);
															break 'b50;
														}
													}
													'b60: {
														v236 = any(&v199);
														if v236 {
															'b62: {
																v238 = lda_u32(v175, v199);
																v240 = ceq_r(v238, splat(5u32 as u32));
																v241 = and_r(v199, v240);
																v242 = bic_r(v199, v240);
																v243 = any(&v241);
																if v243 {
																	v249 = add64(a0, splat64(184u64 as u64));
																	v251 = lda_u32(add64(v249, splat64(44u64 as u64)), v241);
																	v253 = lda_u64(add64(v249, splat64(32u64 as u64)), v241);
																	v255 = lda_u32(add64(a0, splat64(340u64 as u64)), v241);
																	v257 = add64(v253, cat_w(v255, R([vdupq_n_u32(0); 1])));
																	v258 = lda_u32(v165, v241);
																	v259 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v241, v257, v258);
																	v261 = add_r(v251, (lo::<1, 2>(v259)));
																	v264 = v261;
																	break 'b62;
																} else {
																	v264 = splat(v20 as u32);
																	break 'b62;
																}
															}
															v265 = lda_u32(v165, v242);
															v267 = bsl_r(v199, bsl_r(v242, v265, v264), v235);
															v246 = v267;
															break 'b60;
														} else {
															v246 = v235;
															break 'b60;
														}
													}
													v247 = bsl_r(v180, v246, v192);
													v203 = v247;
													break 'b49;
												} else {
													v203 = v192;
													break 'b49;
												}
											}
											'b57: {
												v204 = lda_u32(v165, v171);
												sta_u32(v165, v171, add_r(v204, splat(1u32 as u32)));
												v207 = add64(a0, splat64(184u64 as u64));
												v209 = lda_u32(add64(v207, splat64(44u64 as u64)), v171);
												v210 = clt_r(v203, v209);
												v211 = v210;
												v212 = bic_r(v171, v211);
												v214 = lda_u32(add64(v207, splat64(48u64 as u64)), v212);
												v217 = orr_r(v210, cge_r(v203, v214));
												v218 = and_r(v171, v217);
												v219 = bic_r(v171, v218);
												v220 = bic_r(v219, v158);
												v221 = any(&v220);
												if v221 {
													'b61: {
														v269 = lda_u32(v175, v220);
														v270 = ceq_r(v269, splat(0u32 as u32));
														v271 = v270;
														v272 = and_r(v220, v271);
														v273 = any(&v272);
														if v273 {
															v281 = lda_u32(add64(a0, splat64(336u64 as u64)), v272);
															v282 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v272, a0, v207, v203, v281);
															v284 = bsl_r(v272, cne_r(v282, splat((0i64 as i32) as u32)), v270);
															v287 = v284;
															break 'b61;
														} else {
															v287 = v270;
															break 'b61;
														}
													}
													'b65: {
														v288 = v287;
														v289 = and_r(v220, v288);
														v290 = any(&v289);
														if v290 {
															v292 = lda_u32(v167, v289);
															sta_u32(v165, v289, v292);
															v294 = orr_r(v218, v289);
															v297 = v294;
															break 'b65;
														} else {
															v297 = v218;
															break 'b65;
														}
													}
													v298 = bic_r(v220, v297);
													v299 = bic_r(v298, v158);
													v300 = any(&v299);
													if v300 {
														'b70: {
															v303 = lda_u32(add64(a0, splat64(304u64 as u64)), v299);
															v304 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v299, a0, v207, v203, v303);
															v305 = cne_r(v304, splat((0i64 as i32) as u32));
															v306 = v305;
															v307 = bic_r(v299, v306);
															v308 = any(&v307);
															if v308 {
																v311 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v307, a0, v207, v203);
																v312 = bsl_r(v307, v311, v305);
																v315 = v312;
																break 'b70;
															} else {
																v315 = v305;
																break 'b70;
															}
														}
														'b75: {
															v316 = v315;
															v317 = and_r(v299, v316);
															v318 = any(&v317);
															if v318 {
																'b76: {
																	v321 = lda_u64(add64(v207, splat64(72u64 as u64)), v317);
																	v323 = ne64(v321, splat64(0u64 as u64));
																	v324 = and_r(v317, v323);
																	v325 = any(&v324);
																	if v325 {
																		{ let a = l64(add64(v321, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v324); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																		break 'b76;
																	} else {
																		break 'b76;
																	}
																}
																v337 = orr_r(v297, v317);
																v328 = v337;
																break 'b75;
															} else {
																v328 = v297;
																break 'b75;
															}
														}
														v329 = bic_r(v299, v328);
														v330 = bic_r(v329, v158);
														v331 = any(&v330);
														if v331 {
															'b83: {
																v340 = lda_u32(add64(a0, splat64(308u64 as u64)), v330);
																v342 = lda_u32(add64(a0, splat64(312u64 as u64)), v330);
																v343 = ic60de60df8b1d3ea(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v330, a0, v340, v342, v207, v203);
																v344 = v343;
																v345 = and_r(v330, v344);
																v346 = any(&v345);
																if v346 {
																	'b84: {
																		v350 = lda_u64(add64(v207, splat64(72u64 as u64)), v345);
																		v352 = ne64(v350, splat64(0u64 as u64));
																		v353 = and_r(v345, v352);
																		v354 = any(&v353);
																		if v354 {
																			{ let a = l64(add64(v350, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v353); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b84;
																		} else {
																			break 'b84;
																		}
																	}
																	v367 = bsl_r(v345, v203, v159);
																	v368 = orr_r(v158, v345);
																	(v357, v358) = (v368, v367);
																	break 'b83;
																} else {
																	(v357, v358) = (v158, v159);
																	break 'b83;
																}
															}
															v359 = bic_r(v330, v328);
															v360 = bic_r(v359, v357);
															v361 = any(&v360);
															if v361 {
																v371 = lda_u64(add64(v207, splat64(72u64 as u64)), v360);
																v373 = ne64(v371, splat64(0u64 as u64));
																v374 = and_r(v360, v373);
																v375 = any(&v374);
																if v375 {
																	{ let a = l64(add64(v371, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v374); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																	(v276, v277) = (v357, v358);
																	break 'b57;
																} else {
																	(v276, v277) = (v357, v358);
																	break 'b57;
																}
															} else {
																(v276, v277) = (v357, v358);
																break 'b57;
															}
														} else {
															(v276, v277) = (v158, v159);
															break 'b57;
														}
													} else {
														(v276, v277) = (v158, v159);
														break 'b57;
													}
												} else {
													(v276, v277) = (v158, v159);
													break 'b57;
												}
											}
											v278 = bic_r(v171, v276);
											(v157, v158, v159) = (v278, v276, v277);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v162 = bic_r(v50, v158);
								v163 = any(&v162);
								if v163 {
									v382 = add64(a0, splat64(316u64 as u64));
									v383 = lda_u32(v382, v162);
									v385 = ceq_r(v383, splat(4294967295u32 as u32));
									v386 = and_r(v162, v385);
									v387 = bsl_r(v386, splat(4294967295u32 as u32), v159);
									v388 = orr_r(v158, v386);
									v389 = bic_r(v162, v388);
									v390 = any(&v389);
									if v390 {
										v393 = lda_u32(v382, v389);
										ibc5f519fc5b35faa(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v389, a0, v393);
										(v152, v153) = (v388, v387);
										break 'b17;
									} else {
										(v152, v153) = (v388, v387);
										break 'b17;
									}
								} else {
									(v152, v153) = (v158, v159);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v46, v47);
							break 'b17;
						}
					}
					v154 = bic_r(v41, v152);
					v155 = any(&v154);
					if v155 {
						(v41, v42, v43) = (v154, v152, v153);
						continue 'l3;
					} else {
						v39 = v153;
						break 'b4;
					}
				}
			}
		} else {
			v37 = i0433e5e7b29c5f04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

