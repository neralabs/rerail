//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_source_write_inner`, called.
pub(super) unsafe extern "C" fn i7e97327310c3bb65(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v67: u64;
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
	let mut v102: u64;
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
	let mut v118: u64;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v264: R<2>;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v294: u64;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v304: R<2>;
	v13 = k;
	v55 = 0u32;
	v57 = 0u64;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(27136), v13[0], v13[1]);
	v67 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i21caf6f2fed31640(cx, fp.wrapping_add(27136), v13[0], v13[1], a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27136), v13[0], v13[1], v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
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
			v102 = (fp as u64).wrapping_add(19712);
			v103 = v78.wrapping_add(24u64);
			v104 = (((v103 as u64)) as *const u32).read_unaligned();
			v105 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v104);
			v107 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v108 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v107);
			v110 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v112 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v114 = (((v78.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v115 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v114);
			v116 = (fp as u64).wrapping_add(21504);
			i18dec6e21a19207b(cx, fp.wrapping_add(27136), v13[0], v13[1], v78, v105, v108, 8u32, v110, v112, v115);
			v118 = (fp as u64).wrapping_add(30720);
			core::ptr::copy((v118 as u64) as *const u8, (v102 as u64) as *mut u8, 56);
			v123 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v128 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v13, v130);
			v132 = bic_r(v13, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v132[0], v132[1], v64, v136);
				v139 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v132[0], v132[1], v64, v139);
				v142 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v123), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v132, v146), 1);
				v150 = (((v81 as u64)) as *const u32).read_unaligned();
				v153 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = v78.wrapping_add(20u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					v162 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v156[0], v156[1], v64, v161);
					v163 = { let c0: R<4> = splat64(v137 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(27136), v156[0], v156[1], c0[0], c0[1], c0[2], c0[3], v162, v140, v123[0], v123[1], v150, 1u32) };
					v165 = ceq_r(v163, splat(4294967295u32 as u32));
					v166 = and_r(v156, v165);
					v167 = orr_r(v155, v166);
					v168 = bic_r(v156, v167);
					v169 = any(&v168);
					if v169 {
						'b16: {
							v172 = { let c0: R<4> = splat64(v137 as u64); i854c4450b3257660(cx, fp.wrapping_add(27136), v168[0], v168[1], c0[0], c0[1], c0[2], c0[3], v140, v123[0], v123[1], v150) };
							v173 = v172;
							v174 = and_r(v168, v173);
							v175 = bic_r(v168, v173);
							v176 = any(&v174);
							if v176 {
								v180 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v181 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v180);
								v184 = v181;
								break 'b16;
							} else {
								v184 = v57;
								break 'b16;
							}
						}
						'b19: {
							v185 = any(&v175);
							if v185 {
								v188 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v189 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v188);
								v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
								v193 = v190;
								break 'b19;
							} else {
								v193 = splat64(v184 as u64);
								break 'b19;
							}
						}
						'b22: {
							v194 = and_r(v149, splat(268435455u32 as u32));
							v195 = v78.wrapping_add(8u64);
							v196 = (((v195 as u64)) as *const u32).read_unaligned();
							v197 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v196);
							v198 = v78.wrapping_add(12u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v199);
							v201 = (((v160 as u64)) as *const u32).read_unaligned();
							v202 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v201);
							v203 = (((v103 as u64)) as *const u32).read_unaligned();
							v204 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v203);
							v205 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v197 as u64); i40dccd7cf1ea74ef(cx, fp.wrapping_add(27136), v168[0], v168[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v200, v202, v204, v102, v140, v123[0], v123[1], v163[0], v163[1], 1u32) };
							if v176 {
								v207 = (((v195 as u64)) as *const u32).read_unaligned();
								v208 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v207);
								v209 = (((v198 as u64)) as *const u32).read_unaligned();
								v210 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v209);
								v211 = (((v160 as u64)) as *const u32).read_unaligned();
								v212 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v211);
								v213 = (((v103 as u64)) as *const u32).read_unaligned();
								v214 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v213);
								v216 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v217 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v216);
								v218 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v208 as u64); ia7b5976791ac92d7(cx, fp.wrapping_add(27136), v174[0], v174[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v210, v212, v214, v102, v140, v123[0], v123[1], v163[0], v163[1], 1u32, v217, v194[0], v194[1]) };
								v221 = v218;
								break 'b22;
							} else {
								v221 = splat(v55 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v185 {
								v223 = (((v195 as u64)) as *const u32).read_unaligned();
								v224 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v223);
								v225 = (((v198 as u64)) as *const u32).read_unaligned();
								v226 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v225);
								v227 = (((v160 as u64)) as *const u32).read_unaligned();
								v228 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v227);
								v229 = (((v103 as u64)) as *const u32).read_unaligned();
								v230 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v229);
								v232 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v233 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v232);
								v234 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v224 as u64); ia7b5976791ac92d7(cx, fp.wrapping_add(27136), v175[0], v175[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v226, v228, v230, v102, v140, v123[0], v123[1], v163[0], v163[1], 1u32, v233, v194[0], v194[1]) };
								v235 = bsl_r(v175, v234, v221);
								v238 = v235;
								break 'b25;
							} else {
								v238 = v221;
								break 'b25;
							}
						}
						v239 = add_r(v194, v238);
						(v241, v242) = (v168, v239);
						'l26: loop {
							'b31: {
								v243 = any(&v241);
								if v243 {
									v254 = clt_r(v242, add_r(v194, v205));
									v255 = and_r(v241, v254);
									v256 = any(&v255);
									if v256 {
										ic540c2343c6ee2da(cx, fp.wrapping_add(27136), v255[0], v255[1], v193[0], v193[1], v193[2], v193[3], v242[0], v242[1]);
										v260 = bic_r(v255, v167);
										v261 = any(&v260);
										if v261 {
											v264 = add_r(v242, splat(1u32 as u32));
											(v241, v242) = (v260, v264);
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
								v245 = ceq_r(v172, R([vdupq_n_u32(0); 2]));
								v247 = and_r(v245, cne_r(v238, splat(0u32 as u32)));
								v248 = v247;
								v249 = and_r(v168, v248);
								v250 = any(&v249);
								if v250 {
									v267 = (((v103 as u64)) as *const u32).read_unaligned();
									v268 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v249[0], v249[1], v64, v267);
									v269 = v268.wrapping_add(328u64);
									v270 = { let a = [(v269 as u64); 8]; let xs = words2(v238); let ys = [0; 8]; let b = bits(&v249); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v273 = clt_r(add_r(v270, v238), v270);
									v274 = and_r(v249, v273);
									v275 = any(&v274);
									if v275 {
										{ let b = bits(&v274); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v250 {
									v283 = i17ba2953362a7626(cx, fp.wrapping_add(27136), v249[0], v249[1], v137, v163[0], v163[1]);
									v284 = bsl_r(v249, v283, v247);
									v287 = v284;
									break 'b41;
								} else {
									v287 = v247;
									break 'b41;
								}
							}
							v288 = v287;
							v289 = and_r(v168, v288);
							v290 = any(&v289);
							if v290 {
								v292 = (((v103 as u64)) as *const u32).read_unaligned();
								v293 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v289[0], v289[1], v64, v292);
								v294 = v293.wrapping_add(376u64);
								v295 = { let a = [(v294 as u64); 8]; let xs = words2(v238); let ys = [0; 8]; let b = bits(&v289); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v298 = clt_r(add_r(v295, v238), v295);
								v299 = and_r(v289, v298);
								v300 = any(&v299);
								if v300 {
									{ let b = bits(&v299); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v294.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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

/// `wv_counts`, called.
pub(super) unsafe extern "C" fn i7efeb049534c8b96(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = if98ea4d7127efea6(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v18);
			v30 = { let c0: R<2> = splat(a4 as u32); ia34608639fe1a06c(cx, fp.wrapping_add(2048), v18[0], v18[1], a0[0], a0[1], a0[2], a0[3], v29[0], v29[1], c0[0], c0[1]) };
			v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v53 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v44);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `k0_own`, called.
pub(super) unsafe extern "C" fn i7f12de9d682b2804(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = ifcc284df5d35c633(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1[0], a1[1], 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `merge_encplan_items_n`, called.
pub(super) unsafe extern "C" fn i7f3856e6318d9fda(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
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
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v53: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v2[0], v2[1], v22, v18);
		v25 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v25 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v28);
		v31 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v31);
		v33 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v2[0], v2[1], v32, v11, v37);
		v40 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		v43 = (((v38.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v45 = (((v33 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			if ((v43 != 0u32)) {
				v53 = 1u32;
				break 'b3;
			} else {
				v53 = 0u32;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `runs_net`, called.
#[inline]
pub(super) unsafe extern "C" fn i7f586b390b178dd0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i9d08a2749b2550ec(cx, fp.wrapping_add(1024), v1[0], v1[1], a0, v12);
	return v13;
}

/// `merge_pscan_items`'s chunk of every lane.
pub(super) unsafe fn i7f6155e27de91bbb(cx: Cx) {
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
	id1a5270a385a6a7e(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `semi_change_header_inner`, called.
pub(super) unsafe extern "C" fn i7f74f0a0e7c245c7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v136: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u64;
	let mut v159: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	v36 = k;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (fp as u64).wrapping_add(7936);
	v82 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v36[0], v36[1]);
	v84 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v84 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v88 = (((v82.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v89 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v36[0], v36[1], a27);
	if ((v89 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v93 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v36[0], v36[1], v89);
			v97 = a1.wrapping_add((((v89.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v100 = a2.wrapping_add(((v89.wrapping_mul(v79) as u64)));
			v106 = ((v89.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = a4.wrapping_add(v106);
			v108 = a5.wrapping_add(v106);
			v110 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v111 = (v110 != 0u32);
			if v111 {
				v118 = v111;
				break 'b5;
			} else {
				v115 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v116 = (v115 != 0u32);
				v118 = v116;
				break 'b5;
			}
		}
		if v118 {
			return ;
		} else {
			v123 = add_r(splat(a27.wrapping_sub(v93).wrapping_mul(8u32) as u32), a28);
			v128 = (((v107.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v36, v130);
			v132 = bic_r(v36, v131);
			v133 = any(&v132);
			if v133 {
				'b12: {
					v135 = v100.wrapping_add(56u64);
					v136 = (((v135 as u64)) as *const u32).read_unaligned();
					if ((((v136.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v142 = v97.wrapping_add(8u64);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						v144 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v143);
						v146 = (((v100.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v148 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, ((v146 as u32)));
						id2392b3d14e17849(cx, fp.wrapping_add(20480), v132[0], v132[1], v144, v148);
						v150 = (((v142 as u64)) as *const u32).read_unaligned();
						v151 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v150);
						v152 = (((v142 as u64)) as *const u32).read_unaligned();
						v153 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v132[0], v132[1], v88, v152);
						v155 = (((v153.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v132[0], v132[1], v151, v155);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v159 = (((v135 as u64)) as *const u32).read_unaligned();
				if ((((v159.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v164 = v97.wrapping_add(16u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v165);
					(((v166.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
					v169 = (((v164 as u64)) as *const u32).read_unaligned();
					v170 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v169);
					(((v170.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v173 = (((v164 as u64)) as *const u32).read_unaligned();
					v174 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v173);
					(((v174.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v177 = (((v164 as u64)) as *const u32).read_unaligned();
					v178 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v177);
					(((v178.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v181 = (((v164 as u64)) as *const u32).read_unaligned();
					v182 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v181);
					(((v182.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v185 = (((v164 as u64)) as *const u32).read_unaligned();
					v186 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v185);
					(((v186.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v189 = (((v164 as u64)) as *const u32).read_unaligned();
					v190 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v189);
					(((v190.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v193 = (((v164 as u64)) as *const u32).read_unaligned();
					v194 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v193);
					(((v194.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v197 = (((v164 as u64)) as *const u32).read_unaligned();
					v198 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v197);
					(((v198.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v201 = (((v164 as u64)) as *const u32).read_unaligned();
					v202 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v201);
					(((v202.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v205 = (((v164 as u64)) as *const u32).read_unaligned();
					v206 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v205);
					(((v206.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v209 = (((v164 as u64)) as *const u32).read_unaligned();
					v210 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v209);
					(((v210.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v213);
					(((v214.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
					v217 = (((v164 as u64)) as *const u32).read_unaligned();
					v218 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v217);
					(((v218.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v221 = (((v164 as u64)) as *const u32).read_unaligned();
					v222 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v221);
					(((v222.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v225 = (((v164 as u64)) as *const u32).read_unaligned();
					v226 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v225);
					(((v226.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v229 = (((v164 as u64)) as *const u32).read_unaligned();
					v230 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v229);
					(((v230.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v233 = (((v164 as u64)) as *const u32).read_unaligned();
					v234 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v233);
					(((v234.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v237 = (((v164 as u64)) as *const u32).read_unaligned();
					v238 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v237);
					(((v238.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v241 = (((v164 as u64)) as *const u32).read_unaligned();
					v242 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v241);
					(((v242.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v245 = (((v164 as u64)) as *const u32).read_unaligned();
					v246 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v245);
					(((v246.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v249 = (((v164 as u64)) as *const u32).read_unaligned();
					v250 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v249);
					(((v250.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v253 = (((v164 as u64)) as *const u32).read_unaligned();
					v254 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v253);
					(((v254.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v257 = (((v164 as u64)) as *const u32).read_unaligned();
					v258 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v257);
					(((v258.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v261 = (((v164 as u64)) as *const u32).read_unaligned();
					v262 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v261);
					(((v262.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v265 = (((v164 as u64)) as *const u32).read_unaligned();
					v266 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v265);
					(((v266.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v269 = (((v164 as u64)) as *const u32).read_unaligned();
					v270 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v269);
					(((v270.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v273 = (((v164 as u64)) as *const u32).read_unaligned();
					v274 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v273);
					(((v274.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v277 = (((v164 as u64)) as *const u32).read_unaligned();
					v278 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v277);
					(((v278.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v281 = (((v164 as u64)) as *const u32).read_unaligned();
					v282 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v281);
					(((v282.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v285 = (((v164 as u64)) as *const u32).read_unaligned();
					v286 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v285);
					(((v286.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v289 = (((v164 as u64)) as *const u32).read_unaligned();
					v290 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v289);
					(((v290.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v293 = (((v164 as u64)) as *const u32).read_unaligned();
					v294 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v132[0], v132[1], v81, v293);
					v295 = (((v164 as u64)) as *const u32).read_unaligned();
					v296 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v132[0], v132[1], v88, v295);
					v298 = (((v296.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v132[0], v132[1], v294, v298);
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

/// `wv_port`, called.
pub(super) unsafe extern "C" fn i7f781339b547c6a7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i7bc448a922a0a9f4(cx, fp.wrapping_add(2560), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4, a5);
				v33 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v1);
				v40 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v42 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v40.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = any(&v44);
				if v45 {
					v51 = i7efeb049534c8b96(cx, fp.wrapping_add(2560), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4);
					v53 = bsl_r(v44, ceq_r(v51, splat(4294967295u32 as u32)), v42);
					v56 = v53;
					break 'b6;
				} else {
					v56 = v42;
					break 'b6;
				}
			}
			v57 = v56;
			v58 = bic_r(v1, v57);
			v60 = orr_r(v31, bsl_r(v58, splat(0u32 as u32), splat(2147483648u32 as u32)));
			v49 = v60;
			break 'b5;
		} else {
			v47 = i8ded52abdc5c927b(cx, fp.wrapping_add(0), v1[0], v1[1], v15, v19, v24, a3[0], a3[1], a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `wave_retract_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i807a333f437ca00e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `same_cols`, called.
pub(super) unsafe extern "C" fn i80a00d6ffdb936be(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i96bbf065595c2154(cx, fp.wrapping_add(7680), v15[0], v15[1], a0, a1, a2[0], a2[1], v16);
				v20 = i02046eb0ff24ad87(cx, fp.wrapping_add(7680), v15[0], v15[1], a3, a4, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `wv_known_mask`, called.
pub(super) unsafe extern "C" fn i80e66c3e7a7d6c36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v29 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11)));
					v30 = add_r(a1, splat(v29 as u32));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `wave_map_scan`'s chunk of every lane.
pub(super) unsafe fn i813715b2924159f8(cx: Cx) {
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
	id245d0efece6ae67(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_f16_first_child`, called.
pub(super) unsafe extern "C" fn i818a9f51ec6d81aa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = i6dd0aaea10bba260(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `cache_open_open_items_inner`, called.
pub(super) unsafe extern "C" fn i8198bded24fb2229(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_again`'s chunk of every lane.
pub(super) unsafe fn i81e1d78e4ac534a6(cx: Cx) {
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
	ia353f357c90c9047(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_outputs`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i81ed1db964c24768(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10: u32, a11: u64, a12: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: u64;
	let mut v83: u32;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: u32;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: u64;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v181: R<2>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v182: R<2>;
	let mut v233: bool;
	let mut v199: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v235: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v282: R<2>;
	'b3: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v40 = fla((fp as u64).wrapping_add(10240), 280);
		v41 = fla((fp as u64).wrapping_add(50176), 280);
		v42 = (l64(a0)[first(&v6) & 7] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = any(&v45);
		if v46 {
			{ let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a4 as u64); let c2: R<4> = splat64(a7 as u64); let c3: R<4> = splat64(a6 as u64); let c4: R<2> = splat(4294967295u32 as u32); let c5: R<2> = splat(4294967295u32 as u32); let c6: R<2> = splat(0u32 as u32); let c7: R<2> = splat(0u32 as u32); let c8: R<2> = splat(0u32 as u32); let c9: R<2> = splat(4294967295u32 as u32); i8259b263566456c2(cx, fp.wrapping_add(68608), v6[0], v6[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c5[0], c5[1], c6[0], c6[1], c7[0], c7[1], c8[0], c8[1], c9[0], c9[1]) };
			v49 = fla((fp as u64).wrapping_add(87552), 280);
			cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(87552), &v6, 280);
			break 'b3;
		} else {
			i50e4eba25fa7306a(cx, fp.wrapping_add(68608), v6[0], v6[1], v42, a1, a4, a7, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v53 = (fp as u64).wrapping_add(87552);
			cpy(at((fp as u64).wrapping_add(50176), iota(0), 280), [(v53 as u64); 8], &v6, 280);
			break 'b3;
		}
	}
	'b8: {
		v56 = fla((fp as u64).wrapping_add(59392), 4);
		v58 = fla((fp as u64).wrapping_add(19200), 4);
		cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(50176), &v6, 280);
		v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v64 = ceq_r(v63, splat(6u32 as u32));
		v67 = orr_r(v64, ceq_r(v63, splat(8u32 as u32)));
		v68 = and_r(v6, v67);
		v69 = any(&v68);
		if v69 {
			if ((a11 != 0u64)) {
				{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); ib2b9bf5fd804b3b0(cx, fp.wrapping_add(41984), v68[0], v68[1], a7, a8[0], a8[1], a11, a12, c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
				(v74, v75) = (v68, 1u32);
				break 'b8;
			} else {
				(v74, v75) = (v68, 1u32);
				break 'b8;
			}
		} else {
			(v74, v75) = (v20, v27);
			break 'b8;
		}
	}
	'b13: {
		v76 = bic_r(v6, v74);
		v77 = any(&v76);
		if v77 {
			'b14: {
				v82 = a7.wrapping_add(324u64);
				v83 = (((v82 as u64)) as *const u32).read_unaligned();
				v87 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v83 as u32), a8), splat(0u32 as u32))));
				v90 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v76, v87), 1);
				v92 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v94 = add_r(splat(v92 as u32), mul_r(splat(4u32 as u32), v90));
				v97 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v94), 1);
				v98 = add_r(v97, splat(20u32 as u32));
				v101 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v98), 1);
				v103 = cne_r(v101, splat(0u32 as u32));
				v104 = and_r(v76, v103);
				v105 = any(&v104);
				if v105 {
					v110 = { let c0: R<4> = splat64(a5 as u64); let c1: R<4> = splat64(a11 as u64); let c2: R<2> = splat(a12 as u32); ic79d7dfe3ec64be6(cx, fp.wrapping_add(41984), v104[0], v104[1], v40[0], v40[1], v40[2], v40[3], a8[0], a8[1], c0[0], c0[1], c0[2], c0[3], a9[0], a9[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1]) };
					v111 = bsl_r(v104, v110, splat(v75 as u32));
					v112 = orr_r(v74, v104);
					(v115, v116) = (v112, v111);
					break 'b14;
				} else {
					(v115, v116) = (v74, splat(v75 as u32));
					break 'b14;
				}
			}
			v117 = bic_r(v76, v115);
			v118 = any(&v117);
			if v118 {
				'b19: {
					v120 = (((v82 as u64)) as *const u32).read_unaligned();
					v124 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v120 as u32), a8), splat(1u32 as u32))));
					v127 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v117, v124), 1);
					v128 = fla((fp as u64).wrapping_add(28416), 176);
					v129 = fla((fp as u64).wrapping_add(34048), 176);
					v130 = (l64(a0)[first(&v117) & 7] as u64);
					v132 = eq64(a0, splat64(v130 as u64));
					v133 = bic_r(v117, v132);
					v134 = (l64(a2)[first(&v117) & 7] as u64);
					v136 = eq64(a2, splat64(v134 as u64));
					v137 = bic_r(v117, v136);
					v138 = orr_r(v133, v137);
					v139 = any(&v138);
					if v139 {
						{ let c0: R<4> = splat64(a3 as u64); let c1: R<4> = splat64(v39 as u64); ica712ad33196d317(cx, fp.wrapping_add(41984), v117[0], v117[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v127[0], v127[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]) };
						v143 = fla((fp as u64).wrapping_add(59904), 176);
						cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(59904), &v117, 176);
						break 'b19;
					} else {
						i13bea30489d1d025(cx, fp.wrapping_add(41984), v117[0], v117[1], v130, v134, v127[0], v127[1], a3, v39);
						v147 = fla((fp as u64).wrapping_add(59904), 176);
						cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(59904), &v117, 176);
						break 'b19;
					}
				}
				'b22: {
					cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(34048), &v117, 176);
					v157 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v127), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v117);
					v158 = v157;
					if ((a10 == 1u32)) {
						break 'b22;
					} else {
						if ((a10 == 2u32)) {
							break 'b22;
						} else {
							if v118 {
								'b36: {
									if ((a10 == 3u32)) {
										v216 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); if6d119b81e3b6228(cx, fp.wrapping_add(41984), v117[0], v117[1], c0[0], c0[1], c0[2], c0[3], v128[0], v128[1], v128[2], v128[3], v158[0], v158[1], v158[2], v158[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1]) };
										v217 = lo::<2, 4>(v216);
										v219 = lo::<2, 4>(shr64(v216, (32u64 as u32) % 64));
										v220 = iab0f28e1ad1cf419(cx, fp.wrapping_add(41984), v117[0], v117[1], v128[0], v128[1], v128[2], v128[3], v219[0], v219[1], v217[0], v217[1]);
										(v229, v230, v231, v232) = (v117, v220, splat(if false { u32::MAX } else { 0 }), v20);
										'l35: loop {
											'b48: {
												v233 = any(&v229);
												if v233 {
													v238 = cne_r(v230, splat(4294967295u32 as u32));
													v239 = and_r(v229, v238);
													v240 = any(&v239);
													if v240 {
														v243 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); ia0c7da3855b5227e(cx, fp.wrapping_add(41984), v239[0], v239[1], c0[0], c0[1], c0[2], c0[3], v128[0], v128[1], v128[2], v128[3], v158[0], v158[1], v158[2], v158[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1], v230[0], v230[1]) };
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = bsl_r(v245, splat(if true { u32::MAX } else { 0 }), v231);
														v247 = orr_r(v232, v245);
														v248 = bic_r(v239, v247);
														v249 = bic_r(v248, v115);
														v250 = any(&v249);
														if v250 {
															v253 = i76f7a81bffeae44b(cx, fp.wrapping_add(41984), v249[0], v249[1], v128[0], v128[1], v128[2], v128[3], v219[0], v219[1], v217[0], v217[1], v230[0], v230[1]);
															(v229, v230, v231, v232) = (v249, v253, v246, v247);
															continue 'l35;
														} else {
															v235 = v246;
															break 'b48;
														}
													} else {
														v235 = v231;
														break 'b48;
													}
												} else {
													v235 = v231;
													break 'b48;
												}
											}
											if v118 {
												v256 = and_r(v235, splat(1));
												v257 = add_r(a9, splat(12u32 as u32));
												v260 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v257), 1);
												v266 = cne_r(v256, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v260.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v267 = bic_r(v117, v266);
												v268 = bsl_r(v267, splat(0u32 as u32), splat(1u32 as u32));
												v227 = v268;
												break 'b36;
											} else {
												v227 = splat(0u32 as u32);
												break 'b36;
											}
										}
									} else {
										v222 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); i44f9f70c4f5296bd(cx, fp.wrapping_add(41984), v117[0], v117[1], c0[0], c0[1], c0[2], c0[3], v128[0], v128[1], v128[2], v128[3], v158[0], v158[1], v158[2], v158[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1]) };
										v223 = v222;
										v224 = bic_r(v117, v223);
										v225 = bsl_r(v224, splat(0u32 as u32), splat(1u32 as u32));
										v227 = v225;
										break 'b36;
									}
								}
								if v118 {
									'b58: {
										v271 = ceq_r(v227, splat(1u32 as u32));
										v274 = and_r(v271, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v275 = and_r(v117, v274);
										v276 = any(&v275);
										if v276 {
											{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); ib2b9bf5fd804b3b0(cx, fp.wrapping_add(41984), v275[0], v275[1], a7, a8[0], a8[1], a11, a12, c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
											break 'b58;
										} else {
											break 'b58;
										}
									}
									v282 = bsl_r(v117, v227, v116);
									v108 = v282;
									break 'b13;
								} else {
									v108 = v116;
									break 'b13;
								}
							} else {
								v108 = v116;
								break 'b13;
							}
						}
					}
				}
				v161 = add_r(a9, splat(24u32 as u32));
				v164 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v161), 1);
				v165 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); if6d119b81e3b6228(cx, fp.wrapping_add(41984), v117[0], v117[1], c0[0], c0[1], c0[2], c0[3], v128[0], v128[1], v128[2], v128[3], v158[0], v158[1], v158[2], v158[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1]) };
				v166 = lo::<2, 4>(v165);
				v168 = lo::<2, 4>(shr64(v165, (32u64 as u32) % 64));
				v169 = iab0f28e1ad1cf419(cx, fp.wrapping_add(41984), v117[0], v117[1], v128[0], v128[1], v128[2], v128[3], v168[0], v168[1], v166[0], v166[1]);
				(v176, v177, v178) = (v117, v169, splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v179 = any(&v176);
						if v179 {
							v185 = cne_r(v177, splat(4294967295u32 as u32));
							v186 = and_r(v176, v185);
							v187 = any(&v186);
							if v187 {
								'b45: {
									v190 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); ia0c7da3855b5227e(cx, fp.wrapping_add(41984), v186[0], v186[1], c0[0], c0[1], c0[2], c0[3], v128[0], v128[1], v128[2], v128[3], v158[0], v158[1], v158[2], v158[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1], v177[0], v177[1]) };
									v191 = v190;
									v192 = and_r(v186, v191);
									v193 = any(&v192);
									if v193 {
										'b51: {
											if ((a11 != 0u64)) {
												{ let c0: R<2> = add_r(splat(a12 as u32), v178); let c1: R<2> = splat((1i64 as i32) as u32); i5f6287f5ee350f73(cx, fp.wrapping_add(41984), v192[0], v192[1], a7, a8[0], a8[1], a11, c0[0], c0[1], c1[0], c1[1], v164[0], v164[1], v177[0], v177[1]) };
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v208 = bsl_r(v192, add_r(v178, splat(1u32 as u32)), v178);
										v199 = v208;
										break 'b45;
									} else {
										v199 = v178;
										break 'b45;
									}
								}
								v200 = bic_r(v186, v115);
								v201 = any(&v200);
								if v201 {
									v210 = i76f7a81bffeae44b(cx, fp.wrapping_add(41984), v200[0], v200[1], v128[0], v128[1], v128[2], v128[3], v168[0], v168[1], v166[0], v166[1], v177[0], v177[1]);
									(v176, v177, v178) = (v200, v210, v199);
									continue 'l25;
								} else {
									v181 = v199;
									break 'b34;
								}
							} else {
								v181 = v178;
								break 'b34;
							}
						} else {
							v181 = v178;
							break 'b34;
						}
					}
					v182 = bsl_r(v117, v181, v116);
					v108 = v182;
					break 'b13;
				}
			} else {
				v108 = v116;
				break 'b13;
			}
		} else {
			v108 = splat(v75 as u32);
			break 'b13;
		}
	}
	return v108;
}

/// `xt_full`, called.
pub(super) unsafe extern "C" fn i8259b263566456c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10_0: uint32x4_t, a10_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a10 = R([a10_0, a10_1]);
	let mut v0: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	v0 = k;
	v23 = fla((fp as u64).wrapping_add(9728), 280);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 280), l64(a0), &v0, 176);
	v25 = add64(v23, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), l64(a4), &v0, 56);
	v27 = fla((fp as u64).wrapping_add(18944), 280);
	v28 = add64(v27, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(0u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 280), &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(200u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(18944).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(18944).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(18944).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `src_get`, called.
pub(super) unsafe extern "C" fn i826d24650dc1d5d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<4>;
	let mut v30: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v44: u64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i543c30cebb7cc633(cx, fp.wrapping_add(13824), v1[0], v1[1], v9, a1[0], a1[1], a2[0], a2[1]);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7936), 80);
				v17 = fla((fp as u64).wrapping_add(7424), 4);
				v44 = (fp as u64).wrapping_add(7424);
				v18 = fla((fp as u64).wrapping_add(7680), 1);
				v19 = fla((fp as u64).wrapping_add(10496), 4);
				{ let c0: R<4> = splat64(a0 as u64); iaa5b815e73834174(cx, fp.wrapping_add(13824), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v44, v18[0], v18[1], v18[2], v18[3]) };
				v21 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(30208), &v1, 80);
				v24 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r))));
					v33 = i587a337dc6be1aae(cx, fp.wrapping_add(13824), v26[0], v26[1], a0, v11, v32[0], v32[1], a2[0], a2[1]);
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v37 = any(&v27);
			if v37 {
				v39 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r))));
				v40 = i40b03096a5ba4a9c(cx, fp.wrapping_add(13824), v27[0], v27[1], v16[0], v16[1], v16[2], v16[3], v39[0], v39[1], a2[0], a2[1]);
				v41 = bsl_w(v27, v40, v36);
				v30 = v41;
				break 'b3;
			} else {
				v30 = v36;
				break 'b3;
			}
		}
	}
	return v30;
}

