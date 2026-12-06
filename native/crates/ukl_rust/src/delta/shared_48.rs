//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_source_write_inner`, called.
pub(super) unsafe extern "C" fn i9b856de155b85825(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v13: R<2>;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v103: u64;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v120: R<4>;
	let mut v121: u64;
	let mut v125: R<2>;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<2>;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v266: R<2>;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u64;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: u32;
	let mut v295: u64;
	let mut v296: u64;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v306: R<2>;
	v13 = k;
	v55 = 0u32;
	v57 = 0u64;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(44032);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(27136), v13[0], v13[1], v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v13) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = i21caf6f2fed31640(cx, fp.wrapping_add(27136), v13[0], v13[1], a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27136), v13[0], v13[1], v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v103 = v79.wrapping_add(24u64);
			v104 = (((v103 as u64)) as *const u32).read_unaligned();
			v105 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v104);
			v107 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v108 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v107);
			v110 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v112 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v114 = (((v79.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v115 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v114);
			v116 = (fp as u64).wrapping_add(19712);
			v117 = (fp as u64).wrapping_add(30720);
			i03e130c56ffe4eeb(cx, fp.wrapping_add(27136), v13[0], v13[1], v79, v105, v108, 8u32, v110, v112, v115, v116.wrapping_sub(v117));
			v120 = fla((fp as u64).wrapping_add(19712), 56);
			v121 = (l64(v120)[first(&v13) & 7] as u64);
			core::ptr::copy((v121 as u64) as *const u8, (v116 as u64) as *mut u8, 56);
			v125 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v130 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v132 = cge_r(v125, splat(v130 as u32));
			v133 = and_r(v13, v132);
			v134 = bic_r(v13, v133);
			v135 = any(&v134);
			if v135 {
				v138 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v134[0], v134[1], v64, v138);
				v141 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v134[0], v134[1], v64, v141);
				v144 = (((v142.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v148 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v144 as u32), v125), splat(3u32 as u32))));
				v151 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v134, v148), 1);
				v152 = (((v82 as u64)) as *const u32).read_unaligned();
				v155 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
				v156 = and_r(v134, v155);
				v157 = orr_r(v133, v156);
				v158 = bic_r(v134, v157);
				v159 = any(&v158);
				if v159 {
					v162 = v79.wrapping_add(20u64);
					v163 = (((v162 as u64)) as *const u32).read_unaligned();
					v164 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v158[0], v158[1], v64, v163);
					v165 = { let c0: R<4> = splat64(v139 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(27136), v158[0], v158[1], c0[0], c0[1], c0[2], c0[3], v164, v142, v125[0], v125[1], v152, 1u32) };
					v167 = ceq_r(v165, splat(4294967295u32 as u32));
					v168 = and_r(v158, v167);
					v169 = orr_r(v157, v168);
					v170 = bic_r(v158, v169);
					v171 = any(&v170);
					if v171 {
						'b16: {
							v174 = { let c0: R<4> = splat64(v139 as u64); i854c4450b3257660(cx, fp.wrapping_add(27136), v170[0], v170[1], c0[0], c0[1], c0[2], c0[3], v142, v125[0], v125[1], v152) };
							v175 = v174;
							v176 = and_r(v170, v175);
							v177 = bic_r(v170, v175);
							v178 = any(&v176);
							if v178 {
								v182 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v176[0], v176[1], v64, v182);
								v186 = v183;
								break 'b16;
							} else {
								v186 = v57;
								break 'b16;
							}
						}
						'b19: {
							v187 = any(&v177);
							if v187 {
								v190 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v191 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v177[0], v177[1], v64, v190);
								v192 = bsl_w(v177, splat64(v191 as u64), splat64(v186 as u64));
								v195 = v192;
								break 'b19;
							} else {
								v195 = splat64(v186 as u64);
								break 'b19;
							}
						}
						'b22: {
							v196 = and_r(v151, splat(268435455u32 as u32));
							v197 = v79.wrapping_add(8u64);
							v198 = (((v197 as u64)) as *const u32).read_unaligned();
							v199 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v170[0], v170[1], v64, v198);
							v200 = v79.wrapping_add(12u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v202 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v170[0], v170[1], v64, v201);
							v203 = (((v162 as u64)) as *const u32).read_unaligned();
							v204 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v170[0], v170[1], v64, v203);
							v205 = (((v103 as u64)) as *const u32).read_unaligned();
							v206 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v170[0], v170[1], v64, v205);
							v207 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v199 as u64); icad7572b57580b15(cx, fp.wrapping_add(27136), v170[0], v170[1], c0[0], c0[1], c0[2], c0[3], v139, c1[0], c1[1], c1[2], c1[3], v202, v204, v206, v116, v142, v125[0], v125[1], v165[0], v165[1], 1u32) };
							if v178 {
								v209 = (((v197 as u64)) as *const u32).read_unaligned();
								v210 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v176[0], v176[1], v64, v209);
								v211 = (((v200 as u64)) as *const u32).read_unaligned();
								v212 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v176[0], v176[1], v64, v211);
								v213 = (((v162 as u64)) as *const u32).read_unaligned();
								v214 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v176[0], v176[1], v64, v213);
								v215 = (((v103 as u64)) as *const u32).read_unaligned();
								v216 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v176[0], v176[1], v64, v215);
								v218 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v219 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v176[0], v176[1], v64, v218);
								v220 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v210 as u64); ia54dfeeeb514789d(cx, fp.wrapping_add(27136), v176[0], v176[1], c0[0], c0[1], c0[2], c0[3], v139, c1[0], c1[1], c1[2], c1[3], v212, v214, v216, v116, v142, v125[0], v125[1], v165[0], v165[1], 1u32, v219, v196[0], v196[1]) };
								v223 = v220;
								break 'b22;
							} else {
								v223 = splat(v55 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v187 {
								v225 = (((v197 as u64)) as *const u32).read_unaligned();
								v226 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v177[0], v177[1], v64, v225);
								v227 = (((v200 as u64)) as *const u32).read_unaligned();
								v228 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v177[0], v177[1], v64, v227);
								v229 = (((v162 as u64)) as *const u32).read_unaligned();
								v230 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v177[0], v177[1], v64, v229);
								v231 = (((v103 as u64)) as *const u32).read_unaligned();
								v232 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v177[0], v177[1], v64, v231);
								v234 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v177[0], v177[1], v64, v234);
								v236 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v226 as u64); ia54dfeeeb514789d(cx, fp.wrapping_add(27136), v177[0], v177[1], c0[0], c0[1], c0[2], c0[3], v139, c1[0], c1[1], c1[2], c1[3], v228, v230, v232, v116, v142, v125[0], v125[1], v165[0], v165[1], 1u32, v235, v196[0], v196[1]) };
								v237 = bsl_r(v177, v236, v223);
								v240 = v237;
								break 'b25;
							} else {
								v240 = v223;
								break 'b25;
							}
						}
						v241 = add_r(v196, v240);
						(v243, v244) = (v170, v241);
						'l26: loop {
							'b31: {
								v245 = any(&v243);
								if v245 {
									v256 = clt_r(v244, add_r(v196, v207));
									v257 = and_r(v243, v256);
									v258 = any(&v257);
									if v258 {
										ic540c2343c6ee2da(cx, fp.wrapping_add(27136), v257[0], v257[1], v195[0], v195[1], v195[2], v195[3], v244[0], v244[1]);
										v262 = bic_r(v257, v169);
										v263 = any(&v262);
										if v263 {
											v266 = add_r(v244, splat(1u32 as u32));
											(v243, v244) = (v262, v266);
											continue 'l26;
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
							'b38: {
								v247 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
								v249 = and_r(v247, cne_r(v240, splat(0u32 as u32)));
								v250 = v249;
								v251 = and_r(v170, v250);
								v252 = any(&v251);
								if v252 {
									v269 = (((v103 as u64)) as *const u32).read_unaligned();
									v270 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v251[0], v251[1], v64, v269);
									v271 = v270.wrapping_add(328u64);
									v272 = { let a = [(v271 as u64); 8]; let xs = words2(v240); let ys = [0; 8]; let b = bits(&v251); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v275 = clt_r(add_r(v272, v240), v272);
									v276 = and_r(v251, v275);
									v277 = any(&v276);
									if v277 {
										{ let b = bits(&v276); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v271.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v252 {
									v285 = i17ba2953362a7626(cx, fp.wrapping_add(27136), v251[0], v251[1], v139, v165[0], v165[1]);
									v286 = bsl_r(v251, v285, v249);
									v289 = v286;
									break 'b41;
								} else {
									v289 = v249;
									break 'b41;
								}
							}
							v290 = v289;
							v291 = and_r(v170, v290);
							v292 = any(&v291);
							if v292 {
								v294 = (((v103 as u64)) as *const u32).read_unaligned();
								v295 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v291[0], v291[1], v64, v294);
								v296 = v295.wrapping_add(376u64);
								v297 = { let a = [(v296 as u64); 8]; let xs = words2(v240); let ys = [0; 8]; let b = bits(&v291); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v300 = clt_r(add_r(v297, v240), v297);
								v301 = and_r(v291, v300);
								v302 = any(&v301);
								if v302 {
									{ let b = bits(&v301); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v296.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
		}
	}
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe extern "C" fn i9baa5aaeece00500(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(52736);
		i0cabbe0a0052c585(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true, v14.wrapping_sub(v15));
		v19 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v21);
		v23 = (fp as u64).wrapping_add(21248);
		v24 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v3[0], v3[1], v22, v19, v23.wrapping_sub(v24));
		v27 = (((v20 as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v27);
		v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v31 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v30);
		v32 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (fp as u64).wrapping_add(28928);
		v38 = (fp as u64).wrapping_add(58880);
		i31c641512b205662(cx, fp.wrapping_add(32768), v3[0], v3[1], v31, v14, v36, v37.wrapping_sub(v38));
		v42 = (((v37.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v44 = (((v37.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v37.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v48 = (((v32 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			if ((v46 != 0u32)) {
				v61 = (((v42.wrapping_add(((v44.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v56 = v61;
				break 'b3;
			} else {
				v56 = 0u32;
				break 'b3;
			}
		}
	}
	return v56;
}

/// `rl_cell`, called.
pub(super) unsafe extern "C" fn i9bc3a50ea0d4a5a7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: bool;
	let mut v51: u32;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	'b3: {
		v1 = k;
		v18 = ieedcf983b93db33c(cx, fp.wrapping_add(9216), v1[0], v1[1], a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = i031dc5d566106251(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = fla((fp as u64).wrapping_add(7168), 32);
					v29 = ((v26 as u64)).wrapping_mul(8u64);
					v30 = add64(v27, splat64(v29 as u64));
					v32 = i031dc5d566106251(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, a3, a4, 11u32.wrapping_add(v26));
					stj_u64(v1, v32, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v29 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
					v34 = any(&v1);
					if v34 {
						v51 = v26.wrapping_add(1u32);
						if v34 {
							if ((v51 < 4u32)) {
								v26 = v51;
								continue 'l4;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = fla((fp as u64).wrapping_add(8192), 12);
				v44 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v42 as u32); i5748a5dd16a6d23e(cx, fp.wrapping_add(9216), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v27[0], v27[1], v27[2], v27[3], v43[0], v43[1], v43[2], v43[3]) };
				v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
				v47 = and_r(v1, v46);
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v59 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v60 = i6da35f13e2c95b6a(cx, fp.wrapping_add(9216), v48[0], v48[1], a0, v59[0], v59[1]);
					v61 = fla((fp as u64).wrapping_add(8196), 12);
					v62 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v66 = lda_u32_o(add64(v60, cat_w(add_r(v62, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v48);
					v68 = bsl_w(v48, cat_w(v66, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
					v24 = v68;
					break 'b3;
				} else {
					v24 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `house_adds`, called.
pub(super) unsafe extern "C" fn i9be8864b6bc9b875(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v103: u64;
	let mut v109: i32;
	let mut v110: bool;
	let mut v111: bool;
	let mut v83: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v178: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: u64;
	let mut v190: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v141: i64;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v167: u32;
	let mut v212: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v159: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v234: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v245: R<4>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v269: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b23: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b23;
									} else {
										v78 = v42;
										break 'b23;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b15: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				'b22: {
					if v31 {
						if ((0u32 < a3)) {
							(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
							'l24: loop {
								'b36: {
									v103 = (((base_on(&v98, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v109 = (((base_on(&v98, (a2.wrapping_add(((v103.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v110 = (v109 > (0i64 as i32));
									v111 = any(&v98);
									if v111 {
										(v123, v124, v125) = (v98, splat(if v110 { u32::MAX } else { 0 }), 0u32);
										'l35: loop {
											'b46: {
												v126 = v124;
												v127 = and_r(v123, v126);
												v128 = any(&v127);
												if v128 {
													v141 = i02046eb0ff24ad87(cx, fp.wrapping_add(31744), v127[0], v127[1], a2, v99, v125);
													v143 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v144 = 8u32.wrapping_mul(v125);
													v145 = add_r(v143, splat(v144 as u32));
													v148 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v127, v145), 1);
													v151 = bsl_r(v127, eq64(splat64(v141 as u64), v148), v124);
													v154 = v151;
													break 'b46;
												} else {
													v154 = v124;
													break 'b46;
												}
											}
											v155 = bsl_r(v123, v154, v124);
											v156 = bic_r(v123, v100);
											v157 = any(&v156);
											if v157 {
												v159 = v125.wrapping_add(1u32);
												if v157 {
													if ((v159 < 4u32)) {
														(v123, v124, v125) = (v156, v155, v159);
														continue 'l35;
													} else {
														v130 = v155;
														break 'b36;
													}
												} else {
													v130 = v155;
													break 'b36;
												}
											} else {
												v130 = v155;
												break 'b36;
											}
										}
									} else {
										v130 = splat(if v110 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								v131 = bic_r(v98, v100);
								v132 = v130;
								v133 = and_r(v131, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v101);
								v135 = orr_r(v100, v133);
								v136 = bic_r(v98, v135);
								v137 = any(&v136);
								if v137 {
									v167 = v99.wrapping_add(1u32);
									if v137 {
										if ((v167 < a3)) {
											(v98, v99, v100, v101) = (v136, v167, v135, v134);
											continue 'l24;
										} else {
											(v113, v114) = (v135, v134);
											break 'b22;
										}
									} else {
										(v113, v114) = (v135, v134);
										break 'b22;
									}
								} else {
									(v113, v114) = (v135, v134);
									break 'b22;
								}
							}
						} else {
							(v113, v114) = (v28, v29);
							break 'b22;
						}
					} else {
						(v113, v114) = (v28, v29);
						break 'b22;
					}
				}
				v115 = bic_r(v30, v113);
				v116 = any(&v115);
				if v116 {
					if ((a4 == 4294967295u32)) {
						v178 = bsl_r(v115, splat(if true { u32::MAX } else { 0 }), v114);
						v96 = v178;
						break 'b15;
					} else {
						if v116 {
							v181 = fla((fp as u64).wrapping_add(6912), 368);
							v183 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v184 = add_r(v183, splat(0u32 as u32));
							v187 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v184), 1);
							v188 = v187;
							v189 = (fp as u64).wrapping_add(38144);
							v190 = (fp as u64).wrapping_add(91648);
							i8635b5492e585e0f(cx, fp.wrapping_add(73728), v115[0], v115[1], a0, a4, v189.wrapping_sub(v190));
							v193 = fla((fp as u64).wrapping_add(38448), 368);
							stj_u32(v115, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
							v195 = fla((fp as u64).wrapping_add(38424), 368);
							stj_u64(v115, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
							v197 = fla((fp as u64).wrapping_add(38408), 368);
							stj_u64(v115, v188, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
							v199 = fla((fp as u64).wrapping_add(38144), 368);
							v200 = fla((fp as u64).wrapping_add(61952), 4);
							v202 = fla((fp as u64).wrapping_add(18688), 4);
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(38144), &v115, 368);
							v205 = i691e8341fed40b62(cx, fp.wrapping_add(31744), v115[0], v115[1], v181[0], v181[1], v181[2], v181[3]);
							(v208, v209, v210, v211) = (v115, v205, v113, v114);
							'l45: loop {
								'b57: {
									v212 = any(&v208);
									if v212 {
										v220 = cne_r(v209, splat(4294967295u32 as u32));
										v221 = and_r(v208, v220);
										v222 = any(&v221);
										if v222 {
											'b65: {
												if v222 {
													(v227, v228, v229) = (v221, splat(if true { u32::MAX } else { 0 }), 1u32);
													'l64: loop {
														'b70: {
															v230 = v228;
															v231 = and_r(v227, v230);
															v232 = any(&v231);
															if v232 {
																v245 = ia3bb94f268af5fdf(cx, fp.wrapping_add(31744), v231[0], v231[1], a0, a4, v209[0], v209[1], v229);
																v246 = 8u32.wrapping_mul(v229);
																v247 = add_r(v183, splat(v246 as u32));
																v250 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v231, v247), 1);
																v253 = bsl_r(v231, eq64(v245, v250), v228);
																v256 = v253;
																break 'b70;
															} else {
																v256 = v228;
																break 'b70;
															}
														}
														v257 = bsl_r(v227, v256, v228);
														v258 = bic_r(v227, v210);
														v259 = any(&v258);
														if v259 {
															v261 = v229.wrapping_add(1u32);
															if v259 {
																if ((v261 < 4u32)) {
																	(v227, v228, v229) = (v258, v257, v261);
																	continue 'l64;
																} else {
																	v234 = v257;
																	break 'b65;
																}
															} else {
																v234 = v257;
																break 'b65;
															}
														} else {
															v234 = v257;
															break 'b65;
														}
													}
												} else {
													v234 = splat(if true { u32::MAX } else { 0 });
													break 'b65;
												}
											}
											v235 = bic_r(v221, v210);
											v236 = v234;
											v237 = and_r(v235, v236);
											v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v211);
											v239 = orr_r(v210, v237);
											v240 = bic_r(v221, v239);
											v241 = any(&v240);
											if v241 {
												v269 = i691e8341fed40b62(cx, fp.wrapping_add(31744), v240[0], v240[1], v181[0], v181[1], v181[2], v181[3]);
												(v208, v209, v210, v211) = (v240, v269, v239, v238);
												continue 'l45;
											} else {
												(v214, v215) = (v239, v238);
												break 'b57;
											}
										} else {
											(v214, v215) = (v210, v211);
											break 'b57;
										}
									} else {
										(v214, v215) = (v210, v211);
										break 'b57;
									}
								}
								v216 = bic_r(v115, v214);
								v217 = bsl_r(v216, splat(if true { u32::MAX } else { 0 }), v215);
								v96 = v217;
								break 'b15;
							}
						} else {
							v96 = v114;
							break 'b15;
						}
					}
				} else {
					v96 = v114;
					break 'b15;
				}
			} else {
				v96 = v29;
				break 'b15;
			}
		}
		return v96;
	}
}

/// `merge_xpasses_inner`, called.
pub(super) unsafe extern "C" fn i9c50b6cbf234049d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v180: R<4>;
	let mut v227: u64;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: u32;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v202: R<4>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(101376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(84480), v5[0], v5[1], v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(84480), v5[0], v5[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(84480), v5[0], v5[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v5, v103);
			v105 = bic_r(v5, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(104448);
					i16f2f9b1bb968194(cx, fp.wrapping_add(84480), v105[0], v105[1], v55, v70, v73, false, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(84480), v105[0], v105[1], v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(87552);
					iee0448bf5190c878(cx, fp.wrapping_add(84480), v105[0], v105[1], v117, v114[0], v114[1], v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(84480), v105[0], v105[1], v55, v129);
					v132 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v133 = ifb64803d849ff25c(cx, fp.wrapping_add(84480), v105[0], v105[1], v55, v132);
					v134 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(110592);
					{ let c0: R<4> = splat64(v133 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(84480), v105[0], v105[1], c0[0], c0[1], c0[2], c0[3], v108[0], v108[1], v108[2], v108[3], v138[0], v138[1], v140.wrapping_sub(v141)) };
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v153 = lda_u32_o(add64(v151, splat64(0u64 as u64)), v105);
					v155 = lda_u32_o(add64(v124, splat64(24u64 as u64)), v105);
					v157 = clt_r(v155, v153);
					v158 = bic_r(v105, v157);
					v159 = bsl_r(v158, splat(0u32 as u32), v153);
					v161 = clt_r(v96, v159);
					v162 = and_r(v105, v161);
					v163 = bic_r(v105, v161);
					v164 = any(&v162);
					if v164 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(84504), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84524), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<4> = v168; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v162, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v162, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v170; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v162, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v162, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v180 = fla((fp as u64).wrapping_add(45056), 4);
						v227 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v162, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						ie225826a054aad6c(cx, fp.wrapping_add(84480), v162[0], v162[1], v227, v124[0], v124[1], v124[2], v124[3], 24u32, v124[0], v124[1], v124[2], v124[3], v186, v128[0], v128[1], v185[0], v185[1], v96[0], v96[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 480);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(121856);
					{ let c0: R<4> = splat64(v130 as u64); i92bbccf4e2a84c79(cx, fp.wrapping_add(84480), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v193.wrapping_sub(v194)) };
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(112640);
					{ let c0: R<4> = splat64(v130 as u64); ibe12fce3ee64990f(cx, fp.wrapping_add(84480), v163[0], v163[1], v139[0], v139[1], v139[2], v139[3], v192[0], v192[1], v192[2], v192[3], c0[0], c0[1], c0[2], c0[3], v198.wrapping_sub(v199)) };
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					v203 = (fp as u64).wrapping_add(70144);
					v204 = (fp as u64).wrapping_add(100352);
					iddc1612ed35ae6de(cx, fp.wrapping_add(84480), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v208 = fla((fp as u64).wrapping_add(77056), 216);
					v209 = (fp as u64).wrapping_add(77056);
					iddc1612ed35ae6de(cx, fp.wrapping_add(84480), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					{ let c0: R<2> = sub_r(v96, v159); if37d947591ced19f(cx, fp.wrapping_add(84480), v163[0], v163[1], v197[0], v197[1], v197[2], v197[3], v124[0], v124[1], v124[2], v124[3], 32u32, v145[0], v145[1], v145[2], v145[3], v147[0], v147[1], v149[0], v149[1], v219[0], v219[1], c0[0], c0[1]) };
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_ranks_inner`, called.
pub(super) unsafe extern "C" fn i9c602d225ded23a1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v252: u64;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(115200);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(98304), v6[0], v6[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(98304), v6[0], v6[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(98304), v6[0], v6[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(118272);
					i16f2f9b1bb968194(cx, fp.wrapping_add(98304), v103[0], v103[1], v53, v68, v71, false, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v103[0], v103[1], v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(101376);
					iee0448bf5190c878(cx, fp.wrapping_add(98304), v103[0], v103[1], v115, v112[0], v112[1], v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v125 = (((v113 as u64)) as *const u32).read_unaligned();
					v126 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v103[0], v103[1], v53, v125);
					v128 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v103[0], v103[1], v53, v128);
					v130 = fla((fp as u64).wrapping_add(98304), 64);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v103, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v103);
					v135 = fla((fp as u64).wrapping_add(38144), 104);
					v136 = (fp as u64).wrapping_add(38144);
					v137 = (fp as u64).wrapping_add(124416);
					{ let c0: R<4> = splat64(v129 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(98304), v103[0], v103[1], c0[0], c0[1], c0[2], c0[3], v106[0], v106[1], v106[2], v106[3], v134[0], v134[1], v136.wrapping_sub(v137)) };
					v141 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v145 = lda_u32_o(add64(v122, splat64(20u64 as u64)), v103);
					v147 = clt_r(v94, v145);
					v148 = and_r(v103, v147);
					v149 = any(&v148);
					if v149 {
						{ let c0: R<4> = splat64(v126 as u64); ic0d398c79b7822da(cx, fp.wrapping_add(98304), v148[0], v148[1], v106[0], v106[1], v106[2], v106[3], v116[0], v116[1], v116[2], v116[3], v135[0], v135[1], v135[2], v135[3], c0[0], c0[1], c0[2], c0[3], v94[0], v94[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v103, 64);
					v156 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v158 = lda_u32_o(add64(v156, splat64(0u64 as u64)), v103);
					v160 = clt_r(v94, v158);
					v161 = and_r(v103, v160);
					v162 = any(&v161);
					if v162 {
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v161, 64);
						v165 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v166 = fla((fp as u64).wrapping_add(98328), 64);
						v167 = ld_u32(((fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(98348), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(100864), 4);
						{ let v: R<4> = v165; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v161, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v161, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v167; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v161, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v169; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v161, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v177 = fla((fp as u64).wrapping_add(44800), 4);
						v252 = (fp as u64).wrapping_add(44800);
						cpyw((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(100864), &v161, 16);
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v161, 64);
						v180 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v182 = lda_u32_o(add64(v180, splat64(0u64 as u64)), v161);
						v183 = id1062abffa704353(cx, fp.wrapping_add(98304), v161[0], v161[1], v252, v182[0], v182[1], v94[0], v94[1]);
						sta_u32_o(add64(v122, cat_w(add_r(v124, mul_r(splat(4u32 as u32), v183)), R([vdupq_n_u32(0); 2]))), v161, v94);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v191 = fla((fp as u64).wrapping_add(45312), 216);
				v192 = (fp as u64).wrapping_add(45312);
				v193 = (fp as u64).wrapping_add(114176);
				iddc1612ed35ae6de(cx, fp.wrapping_add(98304), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v192.wrapping_sub(v193));
				v196 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
				v197 = fla((fp as u64).wrapping_add(52224), 216);
				v198 = (fp as u64).wrapping_add(52224);
				iddc1612ed35ae6de(cx, fp.wrapping_add(98304), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v198.wrapping_sub(v193));
				v202 = ld_u32(((fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v196, v202);
				cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v94, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(68352), 480);
					v215 = (fp as u64).wrapping_add(68352);
					v216 = (fp as u64).wrapping_add(135680);
					{ let c0: R<4> = splat64(v126 as u64); i92bbccf4e2a84c79(cx, fp.wrapping_add(98304), v211[0], v211[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v215.wrapping_sub(v216)) };
					v219 = fla((fp as u64).wrapping_add(59136), 288);
					v220 = (fp as u64).wrapping_add(59136);
					v221 = (fp as u64).wrapping_add(126464);
					{ let c0: R<4> = splat64(v126 as u64); ibe12fce3ee64990f(cx, fp.wrapping_add(98304), v211[0], v211[1], v135[0], v135[1], v135[2], v135[3], v214[0], v214[1], v214[2], v214[3], c0[0], c0[1], c0[2], c0[3], v220.wrapping_sub(v221)) };
					v224 = fla((fp as u64).wrapping_add(83712), 216);
					v225 = (fp as u64).wrapping_add(83712);
					iddc1612ed35ae6de(cx, fp.wrapping_add(98304), v211[0], v211[1], v106[0], v106[1], v106[2], v106[3], v225.wrapping_sub(v193));
					v228 = ld_u32(((fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
					v229 = fla((fp as u64).wrapping_add(90624), 216);
					v230 = (fp as u64).wrapping_add(90624);
					iddc1612ed35ae6de(cx, fp.wrapping_add(98304), v211[0], v211[1], v106[0], v106[1], v106[2], v106[3], v230.wrapping_sub(v193));
					v234 = ld_u32(((fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v235 = add_r(v228, v234);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v211, 64);
					v237 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v239 = lda_u32_o(add64(v237, splat64(4u64 as u64)), v211);
					v241 = { let c0: R<2> = mul_r(v235, v239); iea06ed3bcac9777f(cx, fp.wrapping_add(98304), v211[0], v211[1], v219[0], v219[1], v219[2], v219[3], c0[0], c0[1], v94[0], v94[1]) };
					sta_u32_o(add64(v141, cat_w(add_r(v143, mul_r(splat(4u32 as u32), v241)), R([vdupq_n_u32(0); 2]))), v211, v94);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wv_val`, called.
pub(super) unsafe extern "C" fn i9c77b2dd1d30108d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v65: R<4>;
	'b5: {
		v1 = k;
		v10 = 0i64;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a3)[first(&v1) & 7] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v31 = lda_u32_o(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
				v33 = ceq_r(v31, splat(2u32 as u32));
				v34 = and_r(v1, v33);
				v35 = bic_r(v1, v33);
				v36 = any(&v34);
				if v36 {
					v45 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
					v46 = i2c354f7940140978(cx, fp.wrapping_add(2048), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v45[0], v45[1]);
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat64(v10 as u64);
					break 'b6;
				}
			}
			v50 = any(&v35);
			if v50 {
				v55 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
				v56 = cat_w(v55, R([vdupq_n_u32(0); 2]));
				v60 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
				v65 = bsl_w(v35, orr_r(v56, shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v49);
				v40 = v65;
				break 'b5;
			} else {
				v40 = v49;
				break 'b5;
			}
		} else {
			v38 = i7bc5deadb1315938(cx, fp.wrapping_add(0), v1[0], v1[1], v13, v17, a2[0], a2[1], a2[2], a2[3], v22, a4[0], a4[1], a5[0], a5[1]);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `k0_pass_clear_items_inner`, called.
pub(super) unsafe extern "C" fn i9cf29587df30eba3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = idb737ac1018ae124(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe extern "C" fn i9d08a2749b2550ec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `wave_seed_seed_inner`, called.
pub(super) unsafe extern "C" fn i9d5363b134ec2b51(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v15: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v168: u32;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: u32;
	let mut v177: R<2>;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: u32;
	let mut v210: u32;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v199: R<2>;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v244: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v236: u32;
	v15 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(39936);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(23040), v15[0], v15[1], v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v15) & 7] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = i21caf6f2fed31640(cx, fp.wrapping_add(23040), v15[0], v15[1], a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23040), v15[0], v15[1], v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v15, v111);
			v113 = bic_r(v15, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v118 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v113[0], v113[1], v63, v117);
					v120 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v121 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v113[0], v113[1], v63, v120);
					v123 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v124 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v113[0], v113[1], v63, v123);
					v126 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = v124.wrapping_add(324u64);
					v128 = (((v127 as u64)) as *const u32).read_unaligned();
					v129 = (((v127 as u64)) as *const u32).read_unaligned();
					v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v104), splat(0u32 as u32))));
					if ((v126 == 0u32)) {
						v138 = (((v118.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v138 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
						v141 = (((v118.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v143 = add_r(splat(v141 as u32), mul_r(splat(4u32 as u32), v139));
						v146 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v143), 1);
						v147 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v138 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
						(v151, v152, v153) = (v146, v147, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v126 == 1u32)) {
							v156 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v158 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v104));
							v161 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v158), 1);
							(v151, v152, v153) = (v161, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v126 == 2u32)) {
								v165 = i6e79e3c2ef9106a0(cx, fp.wrapping_add(23040), v113[0], v113[1], v118, v121);
								v166 = add_r(splat(v165 as u32), v104);
								v168 = (((v118.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v170 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v166));
								v173 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v170), 1);
								(v151, v152, v153) = (v173, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b27: {
									v176 = (((v118.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v177 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v176 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v179 = (((v118.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v181 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v177));
									v184 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v181), 1);
									v186 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v186 != 0u32)) {
										v190 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v191 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v113[0], v113[1], v63, v190);
										v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v176 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
										v197 = ldg_u32_o((0u64.wrapping_add((v191 as u64))) as *const u8, ix_on(v113, v194), 1);
										v201 = v197;
										break 'b27;
									} else {
										v199 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v176 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
										v201 = v199;
										break 'b27;
									}
								}
								v205 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v201), splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v205), 1);
								(v151, v152, v153) = (v184, v201, v208);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v114 {
						if ((0u32 < v128)) {
							v210 = 0u32;
							'l24: loop {
								v211 = 4u32.wrapping_mul(v210);
								v212 = add_r(v133, splat(v211 as u32));
								{ let i = words2(v212); stj_u32(v113, splat(0u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v114 {
									v236 = v210.wrapping_add(1u32);
									if v114 {
										if ((v236 < v128)) {
											v210 = v236;
											continue 'l24;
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
					} else {
						break 'b21;
					}
				}
				v217 = add_r(v133, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v217, 1, v113, v151);
				v221 = add_r(v133, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v221, 1, v113, v152);
				v225 = add_r(v133, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v225, 1, v113, splat(1u32 as u32));
				if ((v128 > 4u32)) {
					v244 = add_r(v133, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v244, 1, v113, v153);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `drop_parts_header_items`'s chunk of every lane.
pub(super) unsafe fn i9d6d1cc3bc5e820e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i632ad5b77cb924a8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `enc_put`, called.
pub(super) unsafe extern "C" fn i9deb0f094a9c4556(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		{ let c0: R<2> = splat(0u32 as u32); i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v2[0], v2[1], a0, v88, c0[0], c0[1], 0u32, 8u32) };
		v90 = a2.wrapping_add(56u32);
		{ let c0: R<2> = splat(0u32 as u32); i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v2[0], v2[1], a0, v90, c0[0], c0[1], 0u32, 8u32) };
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = ib470aa57809f3971(cx, fp.wrapping_add(8704), v2[0], v2[1], a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v103[0], v103[1], a0, v88, v99[0], v99[1], v95, 8u32);
				ibebdc40060ddddf4(cx, fp.wrapping_add(8704), v103[0], v103[1], a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						{ let c0: R<2> = add_r(v99, splat(8u32.wrapping_mul(v95) as u32)); i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v103[0], v103[1], a0, v90, c0[0], c0[1], v96, 8u32) };
						ibebdc40060ddddf4(cx, fp.wrapping_add(8704), v103[0], v103[1], a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `consolidate_seal_items_inner`, called.
pub(super) unsafe extern "C" fn i9e1f0b7ef2a61239(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_get`, called.
pub(super) unsafe extern "C" fn i9e3789890bd118a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = i6da35f13e2c95b6a(cx, fp.wrapping_add(16896), v0[0], v0[1], a0, v16[0], v16[1]);
	v19 = { let c0: R<2> = and_r(a3, splat(268435455u32 as u32)); i6df3337434839141(cx, fp.wrapping_add(8704), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3], c0[0], c0[1], a4[0], a4[1]) };
	return v19;
}

