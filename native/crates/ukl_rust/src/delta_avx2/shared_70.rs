//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec30d0461c95425a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v123: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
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
	let mut v205: R<1>;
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
	let mut v218: R<1>;
	let mut v221: R<1>;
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
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<1>;
	v11 = k;
	v53 = 0u32;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(44032);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27136), v11, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v11) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v11, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v11, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v101 = v77.wrapping_add(24u64);
			v102 = (((v101 as u64)) as *const u32).read_unaligned();
			v103 = i3da52405010071fc(cx, fp.wrapping_add(27136), v11, v62, v102);
			v105 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v106 = i3da52405010071fc(cx, fp.wrapping_add(27136), v11, v62, v105);
			v108 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v110 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v112 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v113 = i3da52405010071fc(cx, fp.wrapping_add(27136), v11, v62, v112);
			v114 = (fp as u64).wrapping_add(19712);
			v115 = (fp as u64).wrapping_add(30720);
			i457f0031d8d30ec0(cx, fp.wrapping_add(27136), v11, v77, v103, v106, 8u32, v108, v110, v113, v114.wrapping_sub(v115));
			v118 = fla((fp as u64).wrapping_add(19712), 56);
			v119 = (l64(v118)[first(&v11) & 7] as u64);
			core::ptr::copy((v119 as u64) as *const u8, (v114 as u64) as *mut u8, 56);
			v123 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v128 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v11, v130);
			v132 = bic_r(v11, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = i3da52405010071fc(cx, fp.wrapping_add(27136), v132, v62, v136);
				v139 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = i3da52405010071fc(cx, fp.wrapping_add(27136), v132, v62, v139);
				v142 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v123), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v132, v146), 1);
				v150 = (((v80 as u64)) as *const u32).read_unaligned();
				v153 = cne_r(R([{ let r = 0usize; vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = v77.wrapping_add(20u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					v162 = i3da52405010071fc(cx, fp.wrapping_add(27136), v156, v62, v161);
					v163 = i4c32d8f46765f213(cx, fp.wrapping_add(27136), v156, splat64(v137 as u64), v162, v140, v123, v150, 3u32);
					v165 = ceq_r(v163, splat(4294967295u32 as u32));
					v166 = and_r(v156, v165);
					v167 = orr_r(v155, v166);
					v168 = bic_r(v156, v167);
					v169 = any(&v168);
					if v169 {
						'b16: {
							v172 = i69eddf7fcdcea658(cx, fp.wrapping_add(27136), v168, splat64(v137 as u64), v140, v123, v150);
							v173 = v172;
							v174 = and_r(v168, v173);
							v175 = bic_r(v168, v173);
							v176 = any(&v174);
							if v176 {
								v180 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v181 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v62, v180);
								v184 = v181;
								break 'b16;
							} else {
								v184 = v55;
								break 'b16;
							}
						}
						'b19: {
							v185 = any(&v175);
							if v185 {
								v188 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v189 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v62, v188);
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
							v195 = v77.wrapping_add(8u64);
							v196 = (((v195 as u64)) as *const u32).read_unaligned();
							v197 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v62, v196);
							v198 = v77.wrapping_add(12u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v62, v199);
							v201 = (((v160 as u64)) as *const u32).read_unaligned();
							v202 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v62, v201);
							v203 = (((v101 as u64)) as *const u32).read_unaligned();
							v204 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v62, v203);
							v205 = ie46ed6287e843c91(cx, fp.wrapping_add(27136), v168, splat64(v62 as u64), v137, splat64(v197 as u64), v200, v202, v204, v114, v140, v123, v163, 3u32);
							if v176 {
								v207 = (((v195 as u64)) as *const u32).read_unaligned();
								v208 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v62, v207);
								v209 = (((v198 as u64)) as *const u32).read_unaligned();
								v210 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v62, v209);
								v211 = (((v160 as u64)) as *const u32).read_unaligned();
								v212 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v62, v211);
								v213 = (((v101 as u64)) as *const u32).read_unaligned();
								v214 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v62, v213);
								v216 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v217 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v62, v216);
								v218 = i02f9a6abdb4dad5e(cx, fp.wrapping_add(27136), v174, splat64(v62 as u64), v137, splat64(v208 as u64), v210, v212, v214, v114, v140, v123, v163, 3u32, v217, v194);
								v221 = v218;
								break 'b22;
							} else {
								v221 = splat(v53 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v185 {
								v223 = (((v195 as u64)) as *const u32).read_unaligned();
								v224 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v62, v223);
								v225 = (((v198 as u64)) as *const u32).read_unaligned();
								v226 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v62, v225);
								v227 = (((v160 as u64)) as *const u32).read_unaligned();
								v228 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v62, v227);
								v229 = (((v101 as u64)) as *const u32).read_unaligned();
								v230 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v62, v229);
								v232 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v233 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v62, v232);
								v234 = i02f9a6abdb4dad5e(cx, fp.wrapping_add(27136), v175, splat64(v62 as u64), v137, splat64(v224 as u64), v226, v228, v230, v114, v140, v123, v163, 3u32, v233, v194);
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
							v243 = any(&v241);
							if v243 {
								v247 = clt_r(v242, add_r(v194, v205));
								v248 = and_r(v241, v247);
								v249 = any(&v248);
								if v249 {
									i1e7037d5c4c42d65(cx, fp.wrapping_add(27136), v248, v193, v242);
									v253 = bic_r(v248, v167);
									v254 = any(&v253);
									if v254 {
										v257 = add_r(v242, splat(1u32 as u32));
										(v241, v242) = (v253, v257);
										continue 'l26;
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
			} else {
				return ;
			}
		}
	}
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecd7d55d75ff7277(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = id360ee0b8b092c13(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v9 = id08dbbad7983a83f(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecf51527044d1c52(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>, a4: u64) {
	let mut v2: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v46 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
		v47 = bic_r(v43, v46);
		v49 = bsl_r(v43, bsl_r(v47, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v50 = any(&v43);
		if v50 {
			v52 = sub_r(a1, splat(v30 as u32));
			v55 = bsl_r(v43, bsl_r(v47, sub_r(v52, splat(v32 as u32)), v52), splat(0u32 as u32));
			v58 = v55;
			break 'b3;
		} else {
			v58 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v59 = (v34 == 2u32);
		if v59 {
			v61 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]);
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v59 {
			v66 = sub_r(splat(v36 as u32), v64);
			v68 = clt_r(splat(4096u32 as u32), v66);
			v69 = bic_r(v2, v68);
			v70 = bsl_r(v69, v66, splat(4096u32 as u32));
			v73 = v70;
			break 'b9;
		} else {
			v73 = splat(v36 as u32);
			break 'b9;
		}
	}
	v74 = R([{ let r = 0usize; vshlq_u32(v64.0[r], vdupq_n_s32(-7)) }]);
	v80 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), v74), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v81 = fla((fp as u64).wrapping_add(5120), 32);
	v82 = add64(splat64(a4 as u64), v81);
	stj_u32(v2, v49, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v58, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v64, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v73, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v80, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied12b61d72be26ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v9: u32;
	let mut v14: u32;
	let mut v19: u32;
	let mut v24: u32;
	'b3: {
		v0 = k;
		v8 = i01d4abe374af24b9(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		v9 = ifefd5e2755a212e0(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		if ((v9 < v8)) {
			v14 = v8;
			break 'b3;
		} else {
			v14 = v9;
			break 'b3;
		}
	}
	'b6: {
		v19 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 < v19)) {
			v24 = v14;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	return v24;
}

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied5c341f6ba1f7d2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v9: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v141: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v245: bool;
	let mut v169: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v273: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v196: bool;
	let mut v287: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v289: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v305: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v314: u64;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v324: u32;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v344: bool;
	let mut v420: u32;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v359: R<1>;
	let mut v367: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v396: R<1>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	'b5: {
		v9 = k;
		v35 = (l64(a0)[first(&v9) & 7] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v9, v37);
		v39 = (l64(a1)[first(&v9) & 7] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v9, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			v46 = add64(a0, splat64(352u64 as u64));
			v47 = lda_u32(v46, v9);
			v49 = ceq_r(v47, splat(4294967295u32 as u32));
			v50 = and_r(v9, v49);
			v51 = bic_r(v9, v50);
			v52 = any(&v51);
			if v52 {
				v59 = lda_u32(add64(a0, splat64(304u64 as u64)), v51);
				(v62, v63) = (v51, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v64 = any(&v62);
						if v64 {
							'b12: {
								v88 = clt_r(v63, v59);
								v89 = v88;
								v90 = and_r(v62, v89);
								v92 = lda_u32(add64(a1, splat64(56u64 as u64)), v90);
								v94 = and_r(v88, clt_r(v63, v92));
								v95 = v94;
								v96 = and_r(v62, v95);
								v97 = any(&v96);
								if v97 {
									v101 = lda_u64(add64(a1, splat64(24u64 as u64)), v96);
									v104 = lda_u8(add64(v101, cat_w(v63, R([vdupq_n_u32(0); 1]))), v96);
									v105 = v104;
									v107 = lda_u64(add64(a0, splat64(280u64 as u64)), v96);
									v114 = bsl_r(v96, ceq_r(v105, and_r((lo::<1, 2>(shrv64(v107, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v63), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v94);
									v117 = v114;
									break 'b12;
								} else {
									v117 = v94;
									break 'b12;
								}
							}
							v118 = v117;
							v119 = and_r(v62, v118);
							v120 = any(&v119);
							if v120 {
								v123 = bsl_r(v119, add_r(v63, splat(1u32 as u32)), v63);
								v124 = bic_r(v119, v50);
								(v62, v63) = (v124, v123);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v66 = ceq_r(v63, v59);
						v67 = v66;
						v68 = and_r(v51, v67);
						v70 = lda_u32(add64(a1, splat64(56u64 as u64)), v68);
						v72 = and_r(v66, clt_r(v59, v70));
						v73 = v72;
						v74 = and_r(v51, v73);
						v76 = lda_u64(add64(a1, splat64(24u64 as u64)), v74);
						v79 = lda_u8_o(add64(v76, cat_w(v59, R([vdupq_n_u32(0); 1]))), v74);
						v80 = v79;
						v81 = lda_u32(v46, v74);
						v84 = and_r(v72, ceq_r(v80, v81));
						v85 = and_r(v51, v84);
						v86 = any(&v85);
						if v86 {
							v128 = lda_u32(add64(a1, splat64(44u64 as u64)), v85);
							v129 = add64(a1, splat64(48u64 as u64));
							v130 = lda_u32(v129, v85);
							(v138, v139, v140) = (v85, v128, v130);
							'l17: loop {
								'b25: {
									v141 = any(&v138);
									if v141 {
										v148 = clt_r(v139, v140);
										v149 = and_r(v138, v148);
										v150 = any(&v149);
										if v150 {
											v154 = R([{ let r = 0usize; vshlq_u32(add_r(v139, v140).0[r], vdupq_n_s32(-1)) }]);
											v155 = i704186f7687b117e(cx, fp.wrapping_add(5632), v149, a0, a1, v154, v59);
											v157 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v155.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v158 = and_r(v149, v157);
											v159 = bic_r(v149, v157);
											v161 = bsl_r(v158, add_r(v154, splat(1u32 as u32)), v139);
											v162 = bsl_r(v159, v154, v140);
											v163 = bic_r(v149, v50);
											(v138, v139, v140) = (v163, v161, v162);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v143 = bic_r(v85, v50);
								v144 = lda_u32(v129, v143);
								v145 = bsl_r(v143, v144, v140);
								(v166, v167, v168) = (v143, v139, v145);
								'l27: loop {
									'b37: {
										v169 = any(&v166);
										if v169 {
											v175 = clt_r(v167, v168);
											v176 = and_r(v166, v175);
											v177 = any(&v176);
											if v177 {
												v181 = R([{ let r = 0usize; vshlq_u32(add_r(v167, v168).0[r], vdupq_n_s32(-1)) }]);
												v182 = i704186f7687b117e(cx, fp.wrapping_add(5632), v176, a0, a1, v181, v59);
												v184 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v182.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v185 = and_r(v176, v184);
												v186 = bic_r(v176, v184);
												v188 = bsl_r(v185, add_r(v181, splat(1u32 as u32)), v167);
												v189 = bsl_r(v186, v181, v168);
												v190 = bic_r(v176, v50);
												(v166, v167, v168) = (v190, v188, v189);
												continue 'l27;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									}
									v171 = bsl_r(v143, v139, v167);
									v172 = bsl_r(v143, v167, v168);
									(v193, v194, v195) = (v143, v171, v172);
									'l40: loop {
										'b48: {
											v196 = any(&v193);
											if v196 {
												v210 = clt_r(v194, v195);
												v211 = and_r(v193, v210);
												v212 = any(&v211);
												if v212 {
													v216 = R([{ let r = 0usize; vshlq_u32(add_r(v194, v195).0[r], vdupq_n_s32(-1)) }]);
													v217 = lda_u32(v46, v211);
													v218 = i2c82e3d3c14eba47(cx, fp.wrapping_add(5632), v211, a1, v216, v217);
													v220 = lda_u64(add64(a0, splat64(360u64 as u64)), v211);
													v222 = lt64s(v218, v220);
													v223 = and_r(v211, v222);
													v224 = bic_r(v211, v222);
													v226 = bsl_r(v223, add_r(v216, splat(1u32 as u32)), v194);
													v227 = bsl_r(v224, v216, v195);
													v228 = bic_r(v211, v50);
													(v193, v194, v195) = (v228, v226, v227);
													continue 'l40;
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
										sta_u32(add64(a0, splat64(320u64 as u64)), v143, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(336u64 as u64)), v143, v59);
										sta_u32(add64(a0, splat64(328u64 as u64)), v143, v139);
										sta_u32(add64(a0, splat64(332u64 as u64)), v143, v194);
										v206 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										v207 = orr_r(v50, v143);
										(v133, v134) = (v207, v206);
										break 'b18;
									}
								}
							}
						} else {
							(v133, v134) = (v50, splat(if false { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					v135 = bic_r(v51, v133);
					v136 = any(&v135);
					if v136 {
						v232 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v135), R([vdupq_n_u32(0); 1]));
						v233 = v232;
						v234 = bic_r(v135, v233);
						v235 = lda_u64(a1, v234);
						v237 = lda_u32_o(add64(v235, splat64(36u64 as u64)), v234);
						v238 = bsl_r(v234, v237, splat(0u32 as u32));
						(v241, v242, v243, v244) = (v135, 0u32, v133, v134);
						'l26: loop {
							'b34: {
								v245 = any(&v241);
								if v245 {
									v253 = clt_r(splat(v242 as u32), v238);
									v254 = and_r(v241, v253);
									v255 = any(&v254);
									if v255 {
										'b41: {
											v258 = i649d2490b33c610e(cx, fp.wrapping_add(5632), v254, a1, v242);
											v260 = lda_u32(add64(v258, splat64(4u64 as u64)), v254);
											v261 = ceq_r(v260, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v254, v262);
											v265 = lda_u32(add64(v258, splat64(0u64 as u64)), v263);
											v267 = and_r(v261, cgt_r(v265, v59));
											v268 = v267;
											v269 = and_r(v254, v268);
											v270 = any(&v269);
											if v270 {
												v273 = add64(v258, splat64(8u64 as u64));
												v277 = lda_u16(add64(v273, cat_w(mul_r(splat(2u32 as u32), v59), R([vdupq_n_u32(0); 1]))), v269);
												v278 = v277;
												v279 = lda_u32(v46, v269);
												v281 = bsl_r(v269, ceq_r(v278, v279), v267);
												(v284, v285, v286) = (v254, 0u32, v281);
												break 'b41;
											} else {
												(v284, v285, v286) = (v254, 0u32, v267);
												break 'b41;
											}
										}
										'l41: loop {
											'b51: {
												v287 = any(&v284);
												if v287 {
													v300 = and_r(clt_r(splat(v285 as u32), v59), v286);
													v301 = and_r(v284, v300);
													v302 = any(&v301);
													if v302 {
														v305 = add64(v258, splat64(8u64 as u64));
														v309 = lda_u16(add64(v305, splat64(((2u32.wrapping_mul(v285) as u64)) as u64)), v301);
														v310 = v309;
														v312 = lda_u64(add64(a0, splat64(280u64 as u64)), v301);
														v314 = (4u32.wrapping_mul(v285) as u64);
														v319 = bsl_r(v301, ceq_r(v310, and_r((lo::<1, 2>(shr64(v312, (v314 as u32) % 64))), splat(15u32 as u32))), v286);
														v320 = bic_r(v301, v243);
														v321 = any(&v320);
														if v321 {
															v324 = v285.wrapping_add(1u32);
															(v284, v285, v286) = (v320, v324, v319);
															continue 'l41;
														} else {
															v289 = v319;
															break 'b51;
														}
													} else {
														v289 = v286;
														break 'b51;
													}
												} else {
													v289 = v286;
													break 'b51;
												}
											}
											'b58: {
												v290 = bic_r(v254, v243);
												v292 = ceq_r(v289, R([vdupq_n_u32(0); 1]));
												v293 = and_r(v290, v292);
												v294 = bic_r(v290, v293);
												v295 = bic_r(v294, v243);
												v296 = any(&v295);
												if v296 {
													'b59: {
														sta_u32(add64(a0, splat64(320u64 as u64)), v295, splat(4u32 as u32));
														v330 = cne_r(v59, splat(0u32 as u32));
														v331 = and_r(v295, v330);
														v332 = bic_r(v295, v330);
														v333 = any(&v331);
														if v333 {
															i77b1319e6655d45d(cx, fp.wrapping_add(5632), v331, a0, v258);
															break 'b59;
														} else {
															break 'b59;
														}
													}
													'b64: {
														v344 = any(&v332);
														if v344 {
															v346 = lda_u64(a1, v332);
															v347 = v258;
															v349 = sub64(v347, v346);
															v351 = lo::<1, 2>(({ let w0 = l64(v349); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
															v352 = add64(a0, splat64(340u64 as u64));
															v353 = add_r(v351, splat(40u32 as u32));
															v356 = cat_w(and_r(v353, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
															v359 = lda_u32(add64(v346, cat_w(v353, R([vdupq_n_u32(0); 1]))), v332);
															sta_u32(v352, v332, (lo::<1, 2>(add64(v356, mul64(sx64(v359), splat64((4i64 as i64) as u64))))));
															sta_u32(add64(a0, splat64(328u64 as u64)), v332, splat(0u32 as u32));
															v367 = add64(a0, splat64(332u64 as u64));
															v371 = lda_u32(add64(v346, cat_w(add_r(v353, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v332);
															sta_u32(v367, v332, v371);
															break 'b64;
														} else {
															break 'b64;
														}
													}
													v376 = lda_u32(add64(a0, splat64(328u64 as u64)), v295);
													v377 = add64(a0, splat64(332u64 as u64));
													v378 = lda_u32(v377, v295);
													(v380, v381, v382) = (v295, v376, v378);
													'l65: loop {
														'b70: {
															v383 = any(&v380);
															if v383 {
																v390 = clt_r(v381, v382);
																v391 = and_r(v380, v390);
																v392 = any(&v391);
																if v392 {
																	v396 = R([{ let r = 0usize; vshlq_u32(add_r(v381, v382).0[r], vdupq_n_s32(-1)) }]);
																	v398 = lda_u64(add64(a0, splat64(184u64 as u64)), v391);
																	v400 = lda_u32(add64(a0, splat64(340u64 as u64)), v391);
																	v405 = lda_u32(add64(v398, cat_w(add_r(v400, mul_r(splat(4u32 as u32), v396)), R([vdupq_n_u32(0); 1]))), v391);
																	v406 = lda_u32(v46, v391);
																	v407 = i2c82e3d3c14eba47(cx, fp.wrapping_add(5632), v391, a1, v405, v406);
																	v409 = lda_u64(add64(a0, splat64(360u64 as u64)), v391);
																	v411 = lt64s(v407, v409);
																	v412 = and_r(v391, v411);
																	v413 = bic_r(v391, v411);
																	v415 = bsl_r(v412, add_r(v396, splat(1u32 as u32)), v381);
																	v416 = bsl_r(v413, v396, v382);
																	v417 = bic_r(v391, v243);
																	(v380, v381, v382) = (v417, v415, v416);
																	continue 'l65;
																} else {
																	break 'b70;
																}
															} else {
																break 'b70;
															}
														}
														sta_u32(v377, v295, v381);
														v386 = bsl_r(v295, splat(if true { u32::MAX } else { 0 }), v244);
														v387 = orr_r(v243, v295);
														(v336, v337) = (v387, v386);
														break 'b58;
													}
												} else {
													(v336, v337) = (v243, v244);
													break 'b58;
												}
											}
											v338 = bic_r(v254, v336);
											v339 = any(&v338);
											if v339 {
												v420 = v242.wrapping_add(1u32);
												(v241, v242, v243, v244) = (v338, v420, v336, v337);
												continue 'l26;
											} else {
												(v247, v248) = (v336, v337);
												break 'b34;
											}
										}
									} else {
										(v247, v248) = (v243, v244);
										break 'b34;
									}
								} else {
									(v247, v248) = (v243, v244);
									break 'b34;
								}
							}
							v249 = bic_r(v135, v247);
							v250 = bsl_r(v249, splat(if false { u32::MAX } else { 0 }), v248);
							v56 = v250;
							break 'b5;
						}
					} else {
						v56 = v134;
						break 'b5;
					}
				}
			} else {
				v56 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = ibfaba0a10dcba461(cx, fp.wrapping_add(0), v9, v35, v39);
			v56 = splat(if v54 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v56;
}

/// `consolidate_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied60c4314cbfa2f7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v7: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v123: R<1>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<2>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v209: bool;
	let mut v206: u32;
	let mut v207: bool;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v233: u64;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(94208);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(77312), v7, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v7) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(77312), v7, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(77312), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words1(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			'b16: {
				v126 = fla((fp as u64).wrapping_add(20992), 216);
				v127 = (fp as u64).wrapping_add(20992);
				v128 = (fp as u64).wrapping_add(97280);
				i141ad6184d17b940(cx, fp.wrapping_add(77312), v7, v56, v71, v74, true, v127.wrapping_sub(v128));
				v132 = ld_u64(((fp as u64).wrapping_add(20992).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = v71.wrapping_add(4u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = i3da52405010071fc(cx, fp.wrapping_add(77312), v7, v56, v136);
				v138 = (fp as u64).wrapping_add(34816);
				v139 = (fp as u64).wrapping_add(80384);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(77312), v7, v137, v134, v138.wrapping_sub(v139));
				v142 = (((v135 as u64)) as *const u32).read_unaligned();
				v143 = i3da52405010071fc(cx, fp.wrapping_add(77312), v7, v56, v142);
				v144 = fla((fp as u64).wrapping_add(34816), 64);
				iaee9f06e3ce37331(cx, fp.wrapping_add(77312), v7, v144, a30, a31, a27);
				v146 = cne_r(a30, splat(0u32 as u32));
				v147 = v146;
				v148 = bic_r(v7, v147);
				v149 = any(&v148);
				if v149 {
					v151 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v148, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v154 = (((fp as u64).wrapping_add(77312).wrapping_add(first(&v148) as u64 * 64)) as *const u64).read_unaligned();
					v156 = (((v154.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v158 = bsl_r(v148, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), v146);
					v161 = v158;
					break 'b16;
				} else {
					v161 = v146;
					break 'b16;
				}
			}
			v162 = v161;
			v163 = and_r(v7, v162);
			v164 = bic_r(v7, v163);
			v165 = any(&v164);
			if v165 {
				v168 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v169 = i3da52405010071fc(cx, fp.wrapping_add(77312), v164, v56, v168);
				v171 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v172 = v143.wrapping_add(432u64);
				v173 = (((fp as u64).wrapping_add(20992).wrapping_add(192u64).wrapping_add(first(&v164) as u64 * 216)) as *const u64).read_unaligned();
				v174 = ie0d126eb71d8cda5(cx, fp.wrapping_add(77312), v164, v173, v169, v171, v172);
				if ((!v174)) {
					v178 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v164, 64);
					v180 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let mut b = bits(&v164); if b != 0 { let a = l64(add64(v180, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					return ;
				} else {
					if v165 {
						'b25: {
							v186 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v187 = i3da52405010071fc(cx, fp.wrapping_add(77312), v164, v56, v186);
							v188 = fla((fp as u64).wrapping_add(77312), 64);
							cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v164, 64);
							v190 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v192 = lda_u32_o(add64(v190, splat64(4u64 as u64)), v164);
							v193 = (fp as u64).wrapping_add(39168);
							v194 = (fp as u64).wrapping_add(103424);
							ic432955322547fbd(cx, fp.wrapping_add(77312), v164, splat64(v187 as u64), v126, v192, v193.wrapping_sub(v194));
							v197 = fla((fp as u64).wrapping_add(39168), 104);
							ifb5f73ecdb3b0a4b(cx, fp.wrapping_add(77312), v164, v126, v144, v143, v197, 3u32, v82);
							v199 = v82.wrapping_add(360u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = (v200 != 0u32);
							if v201 {
								v209 = v201;
								break 'b25;
							} else {
								v206 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v207 = (v206 != 0u32);
								v209 = v207;
								break 'b25;
							}
						}
						'b28: {
							if ((!v209)) {
								v212 = fla((fp as u64).wrapping_add(45824), 480);
								v213 = (fp as u64).wrapping_add(45824);
								v214 = (fp as u64).wrapping_add(114688);
								i88a7214544cd44aa(cx, fp.wrapping_add(77312), v164, v126, splat64(v143 as u64), v213.wrapping_sub(v214));
								i1b4cb89e8cf36937(cx, fp.wrapping_add(77312), v164, v143, v212, v82);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v220 = (((v199 as u64)) as *const u32).read_unaligned();
							v221 = (v220 != 0u32);
							if v221 {
								v228 = v221;
								break 'b31;
							} else {
								v225 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								v228 = v226;
								break 'b31;
							}
						}
						if ((!v228)) {
							v231 = fla((fp as u64).wrapping_add(61184), 480);
							v232 = (fp as u64).wrapping_add(61184);
							v233 = (fp as u64).wrapping_add(114688);
							i88a7214544cd44aa(cx, fp.wrapping_add(77312), v164, v126, splat64(v143 as u64), v232.wrapping_sub(v233));
							ibe227fb6c4064d38(cx, fp.wrapping_add(77312), v164, v126, v143, v231, v82);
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

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied74b5221b638b2e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v15);
			v29 = i070bafb0b05ae229(cx, fp.wrapping_add(9216), v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i87b975794be8ea85(cx, fp.wrapping_add(10752), v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied8cbe4d7df182e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v78: R<1>;
	'b5: {
		v7 = k;
		v11 = 0u32;
		v15 = (l64(a0)[first(&v7) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v7, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(12u64 as u64)), v7);
				v24 = lda_u32(add64(a0, splat64(16u64 as u64)), v7);
				v26 = cge_r(a1, v24);
				v27 = and_r(v7, v26);
				v28 = bic_r(v7, v26);
				v29 = any(&v27);
				if v29 {
					v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v27);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat(v11 as u32);
					break 'b6;
				}
			}
			v40 = any(&v28);
			if v40 {
				v42 = icab006c3ae76c5e8(cx, fp.wrapping_add(1536), v28, a0);
				v43 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v44 = cat_w(v22, R([vdupq_n_u32(0); 1]));
				v45 = mul64(v43, v44);
				v47 = ceq_r(v22, splat(0u32 as u32));
				v48 = bic_r(v28, v47);
				v50 = cge_r(v22, splat(64u32 as u32));
				v51 = bic_r(v48, v50);
				v52 = (!0u64);
				v56 = bsl_w(v48, bsl_w(v51, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v44), splat(63))), splat64(1u64 as u64)), splat64(v52 as u64)), splat64(0u64 as u64));
				v58 = lo::<1, 2>(shr64(v45, (6u64 as u32) % 64));
				v60 = lo::<1, 2>(and_r(v45, splat64(63u64 as u64)));
				v61 = mul_r(splat(8u32 as u32), v58);
				v64 = lda_u64_o(add64(v42, cat_w(v61, R([vdupq_n_u32(0); 1]))), v28);
				v68 = lda_u64_o(add64(v42, cat_w(add_r(v61, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v28);
				v70 = shrv64(v64, and_r(lo::<1, 2>(cat_w(v60, R([vdupq_n_u32(0); 1]))), splat(63)));
				v71 = shl64(v68, (1u64 as u32) % 64);
				v78 = bsl_r(v28, (lo::<1, 2>(and_r(orr_r(v70, shlv64(v71, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v60), R([vdupq_n_u32(0); 1]))), splat(63)))), v56))), v39);
				v33 = v78;
				break 'b5;
			} else {
				v33 = v39;
				break 'b5;
			}
		} else {
			v31 = i69caaf4cae58f2c0(cx, fp.wrapping_add(0), v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied9faaa5b015968c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: u64;
	let mut v30: u32;
	let mut v33: u32;
	let mut v36: u64;
	let mut v41: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v16 = 336u32.wrapping_add(4u32.wrapping_mul(v12));
		v18 = v16.wrapping_add(4u32.wrapping_mul(v14));
		v19 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 24);
		(((v19 as u64)) as *mut u64).write_unaligned(a0);
		v22 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v30 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = v30;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	(((v22 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v33));
	v36 = (fp as u64).wrapping_add(1548);
	v41 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v36 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v41));
	v44 = (fp as u64).wrapping_add(1552);
	(((v44 as u64)) as *mut u8).write_unaligned((false as u8));
	v46 = fla((fp as u64).wrapping_add(2560), 24);
	cpy(at((fp as u64).wrapping_add(2560).wrapping_add((a2 as u64)), iota(0), 24), [(v19 as u64); 8], &v3, 24);
	return ;
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieda761b3b57998b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v59: u32;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v53: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(59904);
		i1a24eaf414c40895(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(43008);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(39936), v2, v19, v16, v20.wrapping_sub(v21));
		v24 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v24);
		v26 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v28 = (((v26 as u64)) as *const u64).read_unaligned();
		v30 = (((v28.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v30 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v34 = (fp as u64).wrapping_add(39936);
			core::ptr::copy((v11 as u64) as *const u8, (v34 as u64) as *mut u8, 216);
			v36 = (fp as u64).wrapping_add(40120);
			v37 = (((v36 as u64)) as *const u64).read_unaligned();
			v39 = (((v37.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v39.wrapping_add(8u32);
			v41 = (fp as u64).wrapping_add(25600);
			v42 = (fp as u64).wrapping_add(55808);
			ica80115f6ed6b5f5(cx, fp.wrapping_add(39936), v2, v11, v41.wrapping_sub(v42));
			v45 = (((v41 as u64)) as *const u32).read_unaligned();
			v46 = (fp as u64).wrapping_add(32512);
			ica80115f6ed6b5f5(cx, fp.wrapping_add(39936), v2, v11, v46.wrapping_sub(v42));
			v50 = (((v46.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v50);
			core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
			v53 = (((v26 as u64)) as *const u64).read_unaligned();
			v55 = (((v53.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v56 = v51.wrapping_mul(v55);
			if ((v40 > v56)) {
				v59 = v40;
				break 'b3;
			} else {
				v59 = v56;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `semi_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd6f80cf9d9fa99(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v26 = fla((fp as u64).wrapping_add(0), 4);
		v27 = (fp as u64).wrapping_add(0);
		v29 = add64(v26, splat64(a4.wrapping_sub(v27) as u64));
		v11 = i667453d32b3cad4c(cx, fp.wrapping_add(7168), v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i667453d32b3cad4c(cx, fp.wrapping_add(7168), v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `sk_group_emit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedee2ddd9e556538(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v121: u64;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v107: R<1>;
	let mut v134: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v148: bool;
	let mut v139: R<1>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v166: R<1>;
	let mut v157: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v161: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v330: bool;
	let mut v201: u32;
	let mut v204: bool;
	let mut v335: bool;
	let mut v516: u64;
	let mut v520: u64;
	let mut v518: u64;
	let mut v208: u64;
	let mut v216: u32;
	let mut v217: u32;
	let mut v230: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v337: R<1>;
	let mut v218: u64;
	let mut v221: u64;
	let mut v223: i64;
	let mut v224: i64;
	let mut v227: u64;
	let mut v346: u64;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v338: u32;
	let mut v524: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v236: u32;
	let mut v240: i64;
	let mut v241: u64;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v529: bool;
	let mut v246: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v289: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v531: R<1>;
	let mut v256: u32;
	let mut v260: u32;
	let mut v292: R<1>;
	let mut v324: R<1>;
	let mut v382: u64;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v532: u32;
	let mut v264: u64;
	let mut v272: u32;
	let mut v294: R<1>;
	let mut v295: u32;
	let mut v385: u32;
	let mut v386: u64;
	let mut v389: u32;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v296: u64;
	let mut v299: u64;
	let mut v301: i64;
	let mut v302: i64;
	let mut v306: R<1>;
	let mut v308: i64;
	let mut v310: R<1>;
	let mut v387: u32;
	let mut v390: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v316: u32;
	let mut v395: u64;
	let mut v403: u32;
	let mut v404: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: u64;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v572: i64;
	let mut v573: i64;
	let mut v577: R<1>;
	let mut v568: u64;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v434: R<1>;
	let mut v580: u32;
	let mut v581: u64;
	let mut v584: u32;
	let mut v443: bool;
	let mut v435: R<1>;
	let mut v436: u64;
	let mut v582: u32;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v445: R<1>;
	let mut v487: R<1>;
	let mut v588: u64;
	let mut v597: i64;
	let mut v598: i64;
	let mut v601: u64;
	let mut v605: u32;
	let mut v456: R<1>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v611: u32;
	let mut v612: u64;
	let mut v608: u32;
	let mut v609: R<1>;
	let mut v460: R<2>;
	let mut v466: bool;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v501: R<1>;
	let mut v613: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v468: R<1>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v617: u64;
	let mut v478: R<1>;
	let mut v469: R<1>;
	let mut v508: u32;
	let mut v482: R<2>;
	'b4: {
		v9 = k;
		v24 = 0u64;
		v25 = 0u32;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i3d4a81fab1a80d0e(cx, fp.wrapping_add(5120), v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 1])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words1(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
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
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v112 = add_r(splat(v110 as u32), a3);
			v113 = clt_r(v112, splat(256u32 as u32));
			v114 = v113;
			v115 = and_r(v9, v114);
			v116 = bic_r(v9, v114);
			v117 = any(&v115);
			if v117 {
				v121 = a0.wrapping_add(336u64);
				v125 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v121 as u64))) as *const u32, v112.0[r], v115.0[r]) }]);
				v126 = sx64(v125);
				v127 = shl64(v126, ((1i64 as i64) as u32) % 64);
				v130 = eor_r(v127, sar64(v126, ((63i64 as i64) as u32) % 64));
				v133 = v130;
				break 'b30;
			} else {
				v133 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v134 = bsl_w(v116, splat64(0u64 as u64), v133);
			if v117 {
				(v145, v146, v147) = (v115, v134, splat(1u32 as u32));
				'l33: loop {
					v148 = any(&v145);
					if v148 {
						v151 = ge64(v146, splat64(128u64 as u64));
						v152 = and_r(v145, v151);
						v153 = any(&v152);
						if v153 {
							v157 = bsl_r(v152, add_r(v147, splat(1u32 as u32)), v147);
							if v153 {
								v161 = bsl_w(v152, shr64(v146, (7u64 as u32) % 64), v146);
								(v145, v146, v147) = (v152, v161, v157);
								continue 'l33;
							} else {
								v138 = v157;
								break 'b34;
							}
						} else {
							v138 = v147;
							break 'b34;
						}
					} else {
						v138 = v147;
						break 'b34;
					}
				}
			} else {
				v138 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v139 = bsl_r(v116, splat(0u32 as u32), v138);
			v140 = (fp as u64).wrapping_add(2816);
			v141 = (fp as u64).wrapping_add(8192);
			icabe9f72f5ce9c33(cx, fp.wrapping_add(5120), v9, v139, a3, a4, a5, v140.wrapping_sub(v141));
			if v48 {
				v166 = v113;
				break 'b41;
			} else {
				v166 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v167 = v166;
			v168 = and_r(v9, v167);
			v169 = any(&v168);
			if v169 {
				v171 = add_r(splat(a2 as u32), v111);
				v172 = fla((fp as u64).wrapping_add(2816), 8);
				v173 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v175 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v168, a1, add_r(v171, v173), v134);
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v178 = fla((fp as u64).wrapping_add(2820), 8);
			v179 = ld_u32(((fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v180 = add_r(v111, v179);
			v181 = any(&v9);
			if v181 {
				v183 = v110.wrapping_add(a4);
				if v181 {
					if ((v183 < 256u32)) {
						(v110, v111) = (v183, v180);
						continue 'l23;
					} else {
						break 'b51;
					}
				} else {
					break 'b51;
				}
			} else {
				break 'b51;
			}
		}
		'b126: {
			if ((v37 == 0u32)) {
				'b61: {
					v192 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v193 = (v192 as u32);
					v194 = (v193 as u64);
					if ((v194 >= 128u64)) {
						(v199, v200) = (1u32, v194);
						'l60: loop {
							v201 = v199.wrapping_add(1u32);
							if v181 {
								v208 = v200.wrapping_shr(7u64 as u32);
								if v181 {
									if ((v208 >= 128u64)) {
										(v199, v200) = (v201, v208);
										continue 'l60;
									} else {
										v203 = v201;
										break 'b61;
									}
								} else {
									v203 = v201;
									break 'b61;
								}
							} else {
								v203 = v201;
								break 'b61;
							}
						}
					} else {
						v203 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v204 = (0u32 < v193);
					if v204 {
						(v216, v217) = (0u32, v203);
						'l74: loop {
							'b93: {
								v218 = a0.wrapping_add(1360u64);
								v221 = v218.wrapping_add((((v216 as u64)).wrapping_mul(16u64)));
								v223 = (((v221.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v224 = v223.wrapping_shl((1i64 as i64) as u32);
								v227 = (((v224 ^ v223.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v227 >= 128u64)) {
									(v234, v235) = (1u32, v227);
									'l92: loop {
										v236 = v234.wrapping_add(1u32);
										if v181 {
											v246 = v235.wrapping_shr(7u64 as u32);
											if v181 {
												if ((v246 >= 128u64)) {
													(v234, v235) = (v236, v246);
													continue 'l92;
												} else {
													v238 = v236;
													break 'b93;
												}
											} else {
												v238 = v236;
												break 'b93;
											}
										} else {
											v238 = v236;
											break 'b93;
										}
									}
								} else {
									v238 = 1u32;
									break 'b93;
								}
							}
							'b110: {
								v240 = (((v221.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v241 = (v240 as u64);
								if ((v241 >= 128u64)) {
									(v254, v255) = (1u32, v241);
									'l109: loop {
										v256 = v254.wrapping_add(1u32);
										if v181 {
											v264 = v255.wrapping_shr(7u64 as u32);
											if v181 {
												if ((v264 >= 128u64)) {
													(v254, v255) = (v256, v264);
													continue 'l109;
												} else {
													v258 = v256;
													break 'b110;
												}
											} else {
												v258 = v256;
												break 'b110;
											}
										} else {
											v258 = v256;
											break 'b110;
										}
									}
								} else {
									v258 = 1u32;
									break 'b110;
								}
							}
							v260 = v217.wrapping_add(v238.wrapping_add(v258));
							if v181 {
								v272 = v216.wrapping_add(1u32);
								if v181 {
									if ((v272 < v193)) {
										(v216, v217) = (v272, v260);
										continue 'l74;
									} else {
										v230 = v260;
										break 'b75;
									}
								} else {
									v230 = v260;
									break 'b75;
								}
							} else {
								v230 = v260;
								break 'b75;
							}
						}
					} else {
						v230 = v203;
						break 'b75;
					}
				}
				'b94: {
					if v48 {
						v280 = ceq_r(a3, splat(0u32 as u32));
						v283 = v280;
						break 'b94;
					} else {
						v283 = splat(if v48 { u32::MAX } else { 0 });
						break 'b94;
					}
				}
				'b113: {
					v284 = v283;
					v285 = and_r(v9, v284);
					v286 = any(&v285);
					if v286 {
						v289 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v285, a1, add_r(splat(a2 as u32), v180), v194);
						if v286 {
							if v204 {
								(v294, v295) = (v289, 0u32);
								'l137: loop {
									v296 = a0.wrapping_add(1360u64);
									v299 = v296.wrapping_add((((v295 as u64)).wrapping_mul(16u64)));
									v301 = (((v299.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v302 = v301.wrapping_shl((1i64 as i64) as u32);
									v306 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v285, a1, v294, splat64(((((v302 ^ v301.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64));
									v308 = (((v299.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v310 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v285, a1, v306, splat64(((v308 as u64)) as u64));
									if v286 {
										v316 = v295.wrapping_add(1u32);
										if v286 {
											if ((v316 < v193)) {
												(v294, v295) = (v310, v316);
												continue 'l137;
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									} else {
										break 'b113;
									}
								}
							} else {
								break 'b113;
							}
						} else {
							break 'b113;
						}
					} else {
						break 'b113;
					}
				}
				v292 = add_r(v180, splat(v230 as u32));
				v324 = v292;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v327 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v328 = (v327 as u32);
					(v332, v333, v334) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v335 = any(&v332);
							if v335 {
								v341 = clt_r(v333, splat(v328 as u32));
								v342 = and_r(v332, v341);
								v343 = any(&v342);
								if v343 {
									v346 = a0.wrapping_add(18768u64);
									v349 = add64(splat64(v346 as u64), mul64(cat_w(v333, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v351 = ld_u64((0u64.wrapping_add((v346 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v342, v333), 16);
									v352 = ne64(v351, splat64((-1i64 as i64) as u64));
									v353 = v352;
									v354 = and_r(v342, v353);
									v356 = ld_u64(base_on(&v354, 0u64.wrapping_add((v346 as u64)).wrapping_add(8u64)), ix_on(v354, v333), 16);
									v359 = and_r(v352, lt64s(splat64((0i64 as i64) as u64), v356));
									v360 = bic_r(v342, v359);
									v363 = bsl_r(v342, add_r(v334, bsl_r(v360, splat(0u32 as u32), splat(1u32 as u32))), v334);
									if v343 {
										v366 = add_r(v333, splat(a4 as u32));
										(v332, v333, v334) = (v342, v366, v363);
										continue 'l62;
									} else {
										v337 = v363;
										break 'b78;
									}
								} else {
									v337 = v334;
									break 'b78;
								}
							} else {
								v337 = v334;
								break 'b78;
							}
						}
						'b95: {
							v338 = i8e40625a592b06d0(cx, fp.wrapping_add(5120), v9, v337, a3, a4, a5);
							if v48 {
								v369 = ceq_r(a3, splat(0u32 as u32));
								v372 = v369;
								break 'b95;
							} else {
								v372 = splat(if v48 { u32::MAX } else { 0 });
								break 'b95;
							}
						}
						'b114: {
							v373 = v372;
							v374 = and_r(v9, v373);
							v375 = any(&v374);
							if v375 {
								v377 = add_r(splat(a2 as u32), v180);
								v379 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v374, a1, v377, ((v338 as u64)));
								break 'b114;
							} else {
								break 'b114;
							}
						}
						'b139: {
							v382 = (v338 as u64);
							if ((v382 >= 128u64)) {
								(v385, v386) = (1u32, v382);
								'l138: loop {
									v387 = v385.wrapping_add(1u32);
									if v181 {
										v395 = v386.wrapping_shr(7u64 as u32);
										if v181 {
											if ((v395 >= 128u64)) {
												(v385, v386) = (v387, v395);
												continue 'l138;
											} else {
												v389 = v387;
												break 'b139;
											}
										} else {
											v389 = v387;
											break 'b139;
										}
									} else {
										v389 = v387;
										break 'b139;
									}
								}
							} else {
								v389 = 1u32;
								break 'b139;
							}
						}
						v390 = add_r(v180, splat(v389 as u32));
						if ((0u32 < v328)) {
							(v403, v404) = (0u32, v390);
							'l157: loop {
								'b170: {
									v405 = add_r(splat(v403 as u32), a3);
									v406 = clt_r(v405, splat(v328 as u32));
									v407 = v406;
									v408 = and_r(v9, v407);
									v409 = a0.wrapping_add(18768u64);
									v412 = add64(splat64(v409 as u64), mul64(cat_w(v405, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v413 = add64(v412, splat64(0u64 as u64));
									v414 = ld_u64(base_on(&v408, 0u64.wrapping_add((v409 as u64)).wrapping_add(0u64)), ix_on(v408, v405), 16);
									v416 = and_r(v406, ne64(v414, splat64((-1i64 as i64) as u64)));
									v417 = v416;
									v418 = and_r(v9, v417);
									v419 = add64(v412, splat64(8u64 as u64));
									v420 = ld_u64(base_on(&v418, 0u64.wrapping_add((v409 as u64)).wrapping_add(8u64)), ix_on(v418, v405), 16);
									v422 = and_r(v416, lt64s(splat64((0i64 as i64) as u64), v420));
									v423 = v422;
									v424 = and_r(v9, v423);
									v425 = bic_r(v9, v423);
									v426 = any(&v424);
									if v426 {
										v430 = ld_u64((0u64.wrapping_add((v409 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v424, v405), 16);
										v431 = v430;
										(v440, v441, v442) = (v424, v431, splat(1u32 as u32));
										'l169: loop {
											'b183: {
												v443 = any(&v440);
												if v443 {
													v450 = ge64(v441, splat64(128u64 as u64));
													v451 = and_r(v440, v450);
													v452 = any(&v451);
													if v452 {
														v456 = bsl_r(v451, add_r(v442, splat(1u32 as u32)), v442);
														if v452 {
															v460 = bsl_w(v451, shr64(v441, (7u64 as u32) % 64), v441);
															(v440, v441, v442) = (v451, v460, v456);
															continue 'l169;
														} else {
															v445 = v456;
															break 'b183;
														}
													} else {
														v445 = v442;
														break 'b183;
													}
												} else {
													v445 = v442;
													break 'b183;
												}
											}
											v446 = ld_u64((0u64.wrapping_add((v409 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v424, v405), 16);
											v447 = v446;
											(v463, v464, v465) = (v424, v447, splat(1u32 as u32));
											'l192: loop {
												'b205: {
													v466 = any(&v463);
													if v466 {
														v472 = ge64(v464, splat64(128u64 as u64));
														v473 = and_r(v463, v472);
														v474 = any(&v473);
														if v474 {
															v478 = bsl_r(v473, add_r(v465, splat(1u32 as u32)), v465);
															if v474 {
																v482 = bsl_w(v473, shr64(v464, (7u64 as u32) % 64), v464);
																(v463, v464, v465) = (v473, v482, v478);
																continue 'l192;
															} else {
																v468 = v478;
																break 'b205;
															}
														} else {
															v468 = v465;
															break 'b205;
														}
													} else {
														v468 = v465;
														break 'b205;
													}
												}
												v469 = add_r(v445, v468);
												v434 = v469;
												break 'b170;
											}
										}
									} else {
										v434 = splat(v25 as u32);
										break 'b170;
									}
								}
								'b184: {
									v435 = bsl_r(v425, splat(0u32 as u32), v434);
									v436 = (fp as u64).wrapping_add(3840);
									icabe9f72f5ce9c33(cx, fp.wrapping_add(5120), v9, v435, a3, a4, a5, v436.wrapping_sub(v141));
									if v48 {
										v487 = v422;
										break 'b184;
									} else {
										v487 = splat(if v48 { u32::MAX } else { 0 });
										break 'b184;
									}
								}
								'b200: {
									v488 = v487;
									v489 = and_r(v9, v488);
									v490 = any(&v489);
									if v490 {
										v492 = add_r(splat(a2 as u32), v404);
										v493 = fla((fp as u64).wrapping_add(3840), 8);
										v494 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
										v495 = add_r(v492, v494);
										v496 = ld_u64((0u64.wrapping_add((v409 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v489, v405), 16);
										v498 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v489, a1, v495, v496);
										v499 = ld_u64((0u64.wrapping_add((v409 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v489, v405), 16);
										v501 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v489, a1, v498, v499);
										break 'b200;
									} else {
										break 'b200;
									}
								}
								v504 = fla((fp as u64).wrapping_add(3844), 8);
								v505 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
								v506 = add_r(v404, v505);
								if v181 {
									v508 = v403.wrapping_add(a4);
									if v181 {
										if ((v508 < v328)) {
											(v403, v404) = (v508, v506);
											continue 'l157;
										} else {
											v324 = v506;
											break 'b126;
										}
									} else {
										v324 = v506;
										break 'b126;
									}
								} else {
									v324 = v506;
									break 'b126;
								}
							}
						} else {
							v324 = v390;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v330 = (v37 == 1u32);
						if v330 {
							v516 = a0.wrapping_add(2384u64);
							v520 = v516;
							break 'b71;
						} else {
							v518 = a0.wrapping_add(51536u64);
							v520 = v518;
							break 'b71;
						}
					}
					'b91: {
						if v330 {
							v524 = 4096u32;
							break 'b91;
						} else {
							v524 = 8192u32;
							break 'b91;
						}
					}
					(v526, v527, v528) = (v9, a3, splat(0u32 as u32));
					'l96: loop {
						'b117: {
							v529 = any(&v526);
							if v529 {
								v535 = clt_r(v527, splat(v524 as u32));
								v536 = and_r(v526, v535);
								v537 = any(&v536);
								if v537 {
									v543 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v520 as u64))) as *const u32, v527.0[r], v536.0[r]) }]);
									v545 = cne_r(v543, splat(0u32 as u32));
									v546 = bic_r(v536, v545);
									v549 = bsl_r(v536, add_r(v528, bsl_r(v546, splat(0u32 as u32), splat(1u32 as u32))), v528);
									if v537 {
										v552 = add_r(v527, splat(a4 as u32));
										(v526, v527, v528) = (v536, v552, v549);
										continue 'l96;
									} else {
										v531 = v549;
										break 'b117;
									}
								} else {
									v531 = v528;
									break 'b117;
								}
							} else {
								v531 = v528;
								break 'b117;
							}
						}
						'b140: {
							v532 = i8e40625a592b06d0(cx, fp.wrapping_add(5120), v9, v531, a3, a4, a5);
							if v48 {
								v555 = ceq_r(a3, splat(0u32 as u32));
								v558 = v555;
								break 'b140;
							} else {
								v558 = splat(if v48 { u32::MAX } else { 0 });
								break 'b140;
							}
						}
						'b160: {
							v559 = v558;
							v560 = and_r(v9, v559);
							v561 = any(&v560);
							if v561 {
								v563 = add_r(splat(a2 as u32), v180);
								v565 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v560, a1, v563, ((v532 as u64)));
								if v330 {
									v572 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v573 = v572.wrapping_shl((1i64 as i64) as u32);
									v577 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v560, a1, v565, ((((v573 ^ v572.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b160;
								} else {
									break 'b160;
								}
							} else {
								break 'b160;
							}
						}
						'b172: {
							v568 = (v532 as u64);
							if ((v568 >= 128u64)) {
								(v580, v581) = (1u32, v568);
								'l171: loop {
									v582 = v580.wrapping_add(1u32);
									if v181 {
										v588 = v581.wrapping_shr(7u64 as u32);
										if v181 {
											if ((v588 >= 128u64)) {
												(v580, v581) = (v582, v588);
												continue 'l171;
											} else {
												v584 = v582;
												break 'b172;
											}
										} else {
											v584 = v582;
											break 'b172;
										}
									} else {
										v584 = v582;
										break 'b172;
									}
								}
							} else {
								v584 = 1u32;
								break 'b172;
							}
						}
						'b189: {
							if v330 {
								v597 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v598 = v597.wrapping_shl((1i64 as i64) as u32);
								v601 = (((v598 ^ v597.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v601 >= 128u64)) {
									(v611, v612) = (1u32, v601);
									'l197: loop {
										v613 = v611.wrapping_add(1u32);
										if v181 {
											v617 = v612.wrapping_shr(7u64 as u32);
											if v181 {
												if ((v617 >= 128u64)) {
													(v611, v612) = (v613, v617);
													continue 'l197;
												} else {
													v605 = v613;
													break 'b189;
												}
											} else {
												v605 = v613;
												break 'b189;
											}
										} else {
											v605 = v613;
											break 'b189;
										}
									}
								} else {
									v605 = 1u32;
									break 'b189;
								}
							} else {
								v605 = 0u32;
								break 'b189;
							}
						}
						v608 = (words1(add_r(v180, splat(v584.wrapping_add(v605) as u32)))[first(&v9) & 7] as u32);
						v609 = i1789a42b3611da7a(cx, fp.wrapping_add(5120), v9, v520, v524, a1, a2, v608, a3, a4, a5);
						v324 = v609;
						break 'b126;
					}
				}
			}
		}
		return v324;
	}
}

/// `k0_args`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee02ace3db2f89a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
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
	let mut v74: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i397c3a4202f9063d(cx, fp.wrapping_add(4096), v0, v18, v19, v20, a4);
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
						v41 = if7e830f4080e280d(cx, fp.wrapping_add(3072), v37, a0, v24);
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
							i056d08dfd9d42bc1(cx, fp.wrapping_add(3072), v46, a1, 2u32, v51, v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = i846b89052cf96c1d(cx, fp.wrapping_add(3072), v46, a0, a1, v24, a5);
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
						v74 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(3072), v71, a0, a4, v24);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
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

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee395ba635eb21ea(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(200u64);
				v44 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i48bdc8222f8b7d6d(cx, fp.wrapping_add(10752), v40, v17, a2, a3, a4);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee5149fca8a04ffc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v35: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v86: R<1>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v89: R<2>;
	let mut v107: u32;
	'b5: {
		v4 = k;
		v17 = ieeeea5f808201476(cx, fp.wrapping_add(8192), v4, a0, splat(a1 as u32), a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i34db3fc3e285e26b(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, splat(v38 as u32), a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = id8d8d095ff8afe34(cx, fp.wrapping_add(8192), v53, a0, splat(a1 as u32), a2, splat(v88 as u32));
										i4b3e2dc016be659d(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v107 = v88.wrapping_add(1u32);
											if v54 {
												if ((v107 < a4)) {
													v88 = v107;
													continue 'l30;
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
						v93 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v94 = mul_r(splat(4u32 as u32), a6);
						stg_u32_o((0u64.wrapping_add((v93 as u64)).wrapping_add((a5 as u64))) as *mut u8, v94, 1, v53, splat((-1i64 as i32) as u32));
						iec11010c0c4069f5(cx, fp.wrapping_add(9728), v53, a5, a6, (-1i64 as i32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee6fe0fc6515cef1(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<1>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v110: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v95, v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = i0987c490efd094ed(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = i8c6bf4a3ea637444(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v112, v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v61 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeeea5f808201476(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i06888a28a328edfc(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						v29 = (fp as u64).wrapping_add(6400);
						v30 = (fp as u64).wrapping_add(18432);
						i65e65f30ed254d82(cx, fp.wrapping_add(9728), v14, a0, v11, v29.wrapping_sub(v30));
						break 'b8;
					} else {
						v34 = (fp as u64).wrapping_add(6400);
						v35 = (fp as u64).wrapping_add(18432);
						i74545e635a39fc7e(cx, fp.wrapping_add(9728), v14, v22, v11, v34.wrapping_sub(v35));
						break 'b8;
					}
				}
				v39 = ia15618b1143e5d82(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v40 = bsl_r(v14, v39, v12);
				v19 = v40;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = ie1cc73ac0cce6eaf(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieefaa43d33b9d113(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(37888);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20992), v8, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v8) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v8, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v8, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v8, v98);
			v100 = bic_r(v8, v99);
			v101 = any(&v100);
			if v101 {
				v104 = cne_r(v91, splat(0u32 as u32));
				v105 = and_r(v100, v104);
				v106 = orr_r(v99, v105);
				v107 = bic_r(v100, v106);
				v108 = any(&v107);
				if v108 {
					v112 = (((v65.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v113 = i3da52405010071fc(cx, fp.wrapping_add(20992), v107, v50, v112);
					v114 = v113.wrapping_add(328u64);
					v115 = (((v68 as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v115);
					(((v113.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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

