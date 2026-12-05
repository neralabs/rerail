//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd329b0f6e6cdf97(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v5: R<1>;
	let mut v37: u32;
	let mut v53: i32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<1>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v125: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v194: u32;
	let mut v202: u32;
	v5 = k;
	v37 = 0u32;
	v53 = 0i32;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64).wrapping_add(8704);
	v60 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(57344);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a5, a3, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words1(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = (cx.fp as u64).wrapping_add(27648);
			ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v73, v76, true);
			v130 = (cx.fp as u64).wrapping_add(59904);
			core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 208);
			v133 = (((v128.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v134 = v73.wrapping_add(4u64);
			v135 = (((v134 as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v135);
			v137 = (cx.fp as u64).wrapping_add(36352);
			i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v136, v133);
			v139 = (cx.fp as u64).wrapping_add(43520);
			core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
			v142 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v144 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v146 = (((v137.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v148 = (((v137.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v134 as u64)) as *const u32).read_unaligned();
			v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v149);
			(v152, v153, v154, v155, v156, v157) = (0u32, splat(v53 as u32), splat(v37 as u32), 0u32, splat(v37 as u32), 0u32);
			'l14: loop {
				'b19: {
					v160 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v152) as u32), a30);
					v162 = clt_r(add_r(splat(v152 as u32), a30), splat(64u32 as u32));
					v165 = and_r(v162, clt_r(v160, splat(v133 as u32)));
					v166 = and_r(v5, v165);
					v167 = bic_r(v5, v165);
					v169 = add_r(splat(v144 as u32), mul_r(splat(4u32 as u32), v160));
					v172 = ld_u32(base_on(&v166, 0u64.wrapping_add((v142 as u64))), ix_on(v166, v169), 1);
					v174 = bsl_r(v167, splat((0i64 as i32) as u32), bsl_r(v166, v172, v153));
					v176 = cne_r(v174, splat((0i64 as i32) as u32));
					v177 = and_r(v5, v176);
					v178 = bic_r(v5, v176);
					v180 = bsl_r(v178, splat(0u32 as u32), bsl_r(v177, splat(1u32 as u32), v154));
					v181 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v180, a30, a31, a27);
					v182 = v155.wrapping_add(v181);
					v184 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v174.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v185 = and_r(v5, v184);
					v186 = bic_r(v5, v184);
					v188 = bsl_r(v186, splat(0u32 as u32), bsl_r(v185, splat(1u32 as u32), v156));
					v189 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v188, a30, a31, a27);
					v190 = v157.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v194 = v152.wrapping_add(a31);
						if v191 {
							if ((v194 < 64u32)) {
								(v152, v153, v154, v155, v156, v157) = (v194, v174, v180, v182, v188, v190);
								continue 'l14;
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
				if v89 {
					v202 = 4u32.wrapping_mul(v85);
					(((v142.wrapping_add(((v146.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v182);
					(((v142.wrapping_add(((v148.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd4d95ed2594f1b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v18: u64;
	let mut v25: i64;
	let mut v38: bool;
	let mut v39: u64;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v111: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v414: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v265: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v322: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v378: bool;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v395: R<1>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v18 = 0u64;
	v25 = 0i64;
	v38 = false;
	v39 = a4.wrapping_add(324u64);
	v40 = (((v39 as u64)) as *const u32).read_unaligned();
	v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v40 as u32), a5), splat(0u32 as u32))));
	v47 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v44), 1);
	v49 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v51 = add_r(splat(v49 as u32), mul_r(splat(4u32 as u32), v47));
	v54 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v51), 1);
	v55 = add_r(v54, splat(24u32 as u32));
	v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v55), 1);
	v59 = fla((cx.fp as u64).wrapping_add(8704), 256);
	v60 = fla((cx.fp as u64).wrapping_add(35840), 256);
	cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 256), [(a0 as u64); 8], &v5, 176);
	v62 = add64(v60, splat64(208u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
	v64 = fla((cx.fp as u64).wrapping_add(44032), 256);
	v65 = add64(v64, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(44032).wrapping_add(0u64), iota(0), 256), at((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64), iota(0), 256), &v5, 176);
	cpy(at((cx.fp as u64).wrapping_add(44032).wrapping_add(208u64), iota(0), 256), at((cx.fp as u64).wrapping_add(35840).wrapping_add(208u64), iota(0), 256), &v5, 48);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(184u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(192u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(200u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(16896), 256);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(44032), &v5, 256);
	cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(16896), &v5, 256);
	(v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108) = (v5, 0u32, splat(v16 as u32), splat(if v38 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v18 as u64), splat(v16 as u32), splat64(v25 as u64), splat64(v18 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v109 = any(&v82);
			if v109 {
				v115 = clt_r(splat(v83 as u32), v58);
				v116 = and_r(v82, v115);
				v117 = any(&v116);
				if v117 {
					'b11: {
						v120 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v116, a1, v47, v83);
						v122 = add64(splat64(a1 as u64), cat_w(v120, R([vdupq_n_u32(0); 1])));
						v123 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v120), 1);
						v124 = bsl_r(v116, v123, v84);
						v125 = ceq_r(v124, splat(6u32 as u32));
						v128 = bsl_r(v116, orr_r(v125, ceq_r(v124, splat(8u32 as u32))), v85);
						v129 = v128;
						v130 = and_r(v116, v129);
						v131 = orr_r(v86, v130);
						v132 = bic_r(v116, v131);
						v133 = any(&v132);
						if v133 {
							'b12: {
								v136 = add_r(v120, splat(24u32 as u32));
								v138 = add64(splat64(a1 as u64), cat_w(v136, R([vdupq_n_u32(0); 1])));
								v139 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v132, v136), 1);
								v140 = bsl_r(v132, v139, v87);
								v141 = ceq_r(v140, splat(4294967295u32 as u32));
								v142 = v141;
								v143 = bic_r(v132, v142);
								v144 = any(&v143);
								if v144 {
									v170 = add_r(v120, splat(12u32 as u32));
									v173 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v143, v170), 1);
									v175 = bsl_r(v143, and_r(v173, splat(255u32 as u32)), v88);
									v177 = bsl_r(v143, cne_r(v175, splat(255u32 as u32)), v141);
									(v180, v181) = (v177, v175);
									break 'b12;
								} else {
									(v180, v181) = (v141, v88);
									break 'b12;
								}
							}
							'b17: {
								v182 = v180;
								v183 = bic_r(v132, v182);
								v184 = any(&v183);
								if v184 {
									v186 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v183, v120), 1);
									v187 = bsl_r(v183, v186, v89);
									v189 = bsl_r(v183, ceq_r(v187, splat(7u32 as u32)), v180);
									(v192, v193) = (v189, v187);
									break 'b17;
								} else {
									(v192, v193) = (v180, v89);
									break 'b17;
								}
							}
							v194 = v192;
							v195 = and_r(v132, v194);
							v196 = bic_r(v132, v195);
							v197 = any(&v196);
							if v197 {
								'b22: {
									v199 = add_r(v120, splat(4u32 as u32));
									v202 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v196, v199), 1);
									v203 = bsl_r(v196, v202, v90);
									v204 = ibeb73b3ae1b882a8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v196, a2, v203);
									v205 = ceq_r(v204, splat(4294967295u32 as u32));
									v206 = v205;
									v207 = bic_r(v196, v206);
									v208 = any(&v207);
									if v208 {
										v214 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(4u32 as u32))));
										v217 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v207, v214), 1);
										v218 = bsl_r(v207, v217, v91);
										v220 = bsl_r(v207, ceq_r(v218, splat(4294967295u32 as u32)), v205);
										(v223, v224) = (v220, v218);
										break 'b22;
									} else {
										(v223, v224) = (v205, v91);
										break 'b22;
									}
								}
								'b25: {
									v225 = v223;
									v226 = bic_r(v196, v225);
									v227 = any(&v226);
									if v227 {
										v232 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(4u32 as u32))));
										v235 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v226, v232), 1);
										v236 = bsl_r(v226, v235, v92);
										v238 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v241 = add_r(add_r(splat(v238 as u32), mul_r(splat(128u32 as u32), v236)), splat(8u32 as u32));
										v244 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v226, v241), 1);
										v246 = bsl_r(v226, cne_r(v244, splat(0u32 as u32)), v93);
										v248 = bsl_r(v226, ceq_r(v246, R([vdupq_n_u32(0); 1])), v223);
										(v251, v252, v253) = (v248, v236, v246);
										break 'b25;
									} else {
										(v251, v252, v253) = (v223, v92, v93);
										break 'b25;
									}
								}
								v254 = v251;
								v255 = and_r(v196, v254);
								v256 = orr_r(v195, v255);
								v257 = bic_r(v196, v131);
								v258 = bic_r(v257, v256);
								v259 = any(&v258);
								if v259 {
									'b30: {
										v261 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v258, v136), 1);
										v262 = bsl_r(v258, v261, v94);
										v263 = add_r(splat(4u32 as u32), v262);
										v264 = (((v39 as u64)) as *const u32).read_unaligned();
										v265 = bsl_r(v258, splat(v264 as u32), v95);
										v270 = bsl_r(v258, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v265, a5), v263))), v96);
										v273 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v258, v270), 1);
										v274 = add_r(v120, splat(12u32 as u32));
										v276 = add64(splat64(a1 as u64), cat_w(v274, R([vdupq_n_u32(0); 1])));
										v277 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v258, v274), 1);
										v280 = bsl_r(v258, and_r(R(core::array::from_fn(|r| vshlq_u32(v277.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v97);
										v282 = ceq_r(v280, splat(2u32 as u32));
										v283 = and_r(v258, v282);
										v284 = bic_r(v258, v282);
										v285 = any(&v283);
										if v285 {
											v288 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v283, splat64(a2 as u64), a3, v204);
											v289 = bsl_r(v283, v288, v98);
											v292 = v289;
											break 'b30;
										} else {
											v292 = v98;
											break 'b30;
										}
									}
									'b33: {
										v293 = bsl_r(v284, splat(4294967295u32 as u32), v292);
										v294 = ceq_r(v293, splat(4294967295u32 as u32));
										v297 = and_r(v294, cne_r(and_r(v273, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v298 = v297;
										v299 = and_r(v258, v298);
										v300 = any(&v299);
										if v300 {
											v302 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v299, splat64(a2 as u64), a3, v204);
											v304 = bsl_r(v299, cne_r(v302, splat(4294967295u32 as u32)), v297);
											v307 = v304;
											break 'b33;
										} else {
											v307 = v297;
											break 'b33;
										}
									}
									'b36: {
										v308 = v307;
										v309 = and_r(v258, v308);
										v310 = bic_r(v258, v308);
										v311 = any(&v309);
										if v311 {
											v313 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v309, splat64(a2 as u64), a3, v204);
											v314 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v309, splat64(a2 as u64), a3, v204);
											v315 = lda_u64(a3, v309);
											v317 = lda_u32(add64(a3, splat64(24u64 as u64)), v309);
											v322 = lda_u32(add64(v315, mul64(cat_w(add_r(v317, v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v309);
											v323 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v309, a0, v322);
											v324 = bsl_w(v309, v323, v99);
											v326 = lda_u32(add64(v324, splat64(344u64 as u64)), v309);
											v327 = bsl_r(v309, v326, v100);
											v329 = i2e4afa3fd1fddf3f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v309, a0, a3, v313, v273, sub_r(v327, splat(1u32 as u32)));
											v330 = bsl_w(v309, v329, v101);
											(v333, v334, v335) = (v330, v324, v327);
											break 'b36;
										} else {
											(v333, v334, v335) = (v101, v99, v100);
											break 'b36;
										}
									}
									'b41: {
										v336 = any(&v310);
										if v336 {
											'b42: {
												v339 = cne_r(v293, splat(4294967295u32 as u32));
												v340 = and_r(v310, v339);
												v341 = bic_r(v310, v339);
												v342 = any(&v340);
												if v342 {
													v357 = lda_u64(a3, v340);
													v359 = lda_u32(add64(a3, splat64(24u64 as u64)), v340);
													v364 = lda_u32(add64(v357, mul64(cat_w(add_r(v359, v293), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v340);
													v365 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v340, a0, v364);
													v366 = bsl_w(v340, v365, v102);
													v368 = lda_u32(add64(v366, splat64(344u64 as u64)), v340);
													v369 = bsl_r(v340, v368, v103);
													v371 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v340, v366, v273, sub_r(v369, splat(1u32 as u32)));
													v372 = bsl_w(v340, v371, v333);
													(v375, v376, v377) = (v372, v366, v369);
													break 'b42;
												} else {
													(v375, v376, v377) = (v333, v102, v103);
													break 'b42;
												}
											}
											v378 = any(&v341);
											if v378 {
												v380 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v341, v274), 1);
												v383 = bsl_r(v341, and_r(R(core::array::from_fn(|r| vshlq_u32(v380.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v104);
												v384 = (((v39 as u64)) as *const u32).read_unaligned();
												v385 = bsl_r(v341, splat(v384 as u32), v105);
												v390 = bsl_r(v341, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v385, a5), splat(2u32 as u32)))), v106);
												v393 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v341, v390), 1);
												v395 = iaad9ff894e9500f2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v341, v59, v204, v383, v393);
												v399 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(1u32 as u32))));
												v402 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v341, v399), 1);
												v403 = bsl_r(v341, v402, v107);
												v404 = sub_r(v403, splat(1u32 as u32));
												v405 = i83a2488fa90a9879(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v341, a0, v395, v273);
												v406 = fla((cx.fp as u64).wrapping_add(34048), 80);
												if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v341, a0, v405);
												v408 = fla((cx.fp as u64).wrapping_add(46080), 80);
												cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(46080), &v341, 80);
												v410 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v341, v406, v273, v404);
												v411 = bsl_w(v341, v410, v375);
												(v345, v346, v347, v348, v349, v350, v351) = (v411, v376, v377, v383, v385, v390, v403);
												break 'b41;
											} else {
												(v345, v346, v347, v348, v349, v350, v351) = (v375, v376, v377, v104, v105, v106, v107);
												break 'b41;
											}
										} else {
											(v345, v346, v347, v348, v349, v350, v351) = (v333, v102, v103, v104, v105, v106, v107);
											break 'b41;
										}
									}
									v353 = lt64s(v108, v345);
									v354 = and_r(v258, v353);
									v355 = bsl_w(v354, v345, v108);
									(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v203, v224, v252, v253, v262, v265, v270, v280, v293, v334, v335, v345, v346, v347, v348, v349, v350, v351, v355);
									break 'b11;
								} else {
									(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v203, v224, v252, v253, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
									break 'b11;
								}
							} else {
								(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
								break 'b11;
							}
						} else {
							(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
							break 'b11;
						}
					}
					if v133 {
						v414 = v83.wrapping_add(1u32);
						(v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108) = (v132, v414, v124, v128, v131, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168);
						continue 'l1;
					} else {
						v111 = v168;
						break 'b6;
					}
				} else {
					v111 = v108;
					break 'b6;
				}
			} else {
				v111 = v108;
				break 'b6;
			}
		}
		return add64(v111, splat64((1i64 as i64) as u64));
	}
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda692d740dbd6c9(cx: Cx) {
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
	i411ae36bcb0a3cb3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda8b14dd5366318(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdc0c3fea26ad2ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v120: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i6d588046934a5d80(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = if7940de4c0dc7593(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdd52be92db08e6e(cx: Cx) {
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
	i0b656ccd88d14fca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdf6e1d9419df28a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v119: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v121: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v238: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v183: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v195: R<1>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v320: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v332: bool;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v298: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v758: u64;
	let mut v762: R<2>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v769: R<1>;
	let mut v770: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v334: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v790: R<1>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v771: R<1>;
	let mut v772: R<2>;
	let mut v377: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v801: bool;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v379: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v803: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v861: R<2>;
	let mut v863: R<2>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v627: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v815: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v824: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v840: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v804: R<1>;
	let mut v805: R<2>;
	let mut v806: R<1>;
	let mut v877: bool;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v640: R<1>;
	let mut v657: R<1>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v853: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v879: R<2>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v676: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v880: R<2>;
	let mut v881: R<1>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v539: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v678: R<2>;
	let mut v896: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v735: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v743: R<2>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v492: bool;
	let mut v748: R<1>;
	let mut v937: R<1>;
	let mut v941: R<2>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v898: R<1>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v903: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<2>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v919: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v953: R<1>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v536: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(a2, splat(0u32 as u32));
		v48 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v45), 1);
		v49 = add_r(a2, splat(4u32 as u32));
		v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(8u32 as u32));
		v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(12u32 as u32));
		v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(16u32 as u32));
		v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(24u32 as u32));
		v68 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(32u32 as u32));
		v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(40u32 as u32));
		v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = ceq_r(v48, splat(1u32 as u32));
		v78 = ceq_r(v48, splat(3u32 as u32));
		v80 = orr_r(v77, v78);
		v81 = and_r(v7, v80);
		v82 = any(&v81);
		if v82 {
			v85 = ceq_r(v52, splat(0u32 as u32));
			v86 = and_r(v81, v85);
			v87 = bic_r(v81, v86);
			v88 = any(&v87);
			if v88 {
				v98 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v99 = cat_w(v52, R([vdupq_n_u32(0); 1]));
				v101 = lo::<1, 2>(bsl_w(v87, { let w0 = l64(v98); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v102 = add64(v98, splat64(63u64 as u64));
				v104 = add64(bsl_w(v87, { let w0 = l64(v102); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v107 = lt64(v104, cat_w(v56, R([vdupq_n_u32(0); 1])));
				v108 = bic_r(v87, v107);
				v110 = bsl_r(v108, v56, (lo::<1, 2>(v104)));
				(v113, v114, v115, v116, v117, v118) = (v87, v101, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v113);
						if v119 {
							v126 = clt_r(v114, v110);
							v127 = and_r(v113, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = i55a7fe8bce3ecc0d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, splat64(a0 as u64), a3, v114);
									v132 = v131;
									v134 = sub64(v132, v68);
									v135 = v78;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v143 = mul64(v140, cat_w((lo::<1, 2>(v72)), R([vdupq_n_u32(0); 1])));
										v144 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v150 = shl64(mul64(v144, sar64(v72, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v154 = bsl_w(v136, add64(v150, shr64(v143, (16u64 as u32) % 64)), v115);
										v156 = sub64(v134, v154);
										v159 = bsl_w(v136, sub64(v156, v76), v134);
										(v162, v163) = (v159, v154);
										break 'b25;
									} else {
										(v162, v163) = (v134, v115);
										break 'b25;
									}
								}
								v165 = mul64(cat_w(v114, R([vdupq_n_u32(0); 1])), v99);
								v167 = ge64(v165, add64(v98, splat64(64u64 as u64)));
								v171 = orr_r(v167, ge64(v98, add64(v165, v99)));
								v172 = and_r(v127, v171);
								v173 = bsl_w(v172, splat64(0u64 as u64), v116);
								v174 = bic_r(v127, v172);
								v176 = ge64(v165, v98);
								v177 = and_r(v174, v176);
								v178 = bic_r(v174, v176);
								v183 = bsl_w(v177, shlv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v165, v98))), R([vdupq_n_u32(0); 1]))), splat(63))), v117);
								v188 = bsl_w(v178, shrv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v98, v165))), R([vdupq_n_u32(0); 1]))), splat(63))), v183);
								v189 = bsl_w(v174, v188, v173);
								v191 = bsl_w(v127, orr_r(v118, v189), v118);
								v192 = bic_r(v127, v86);
								v193 = any(&v192);
								if v193 {
									v195 = add_r(v114, splat(1u32 as u32));
									(v113, v114, v115, v116, v117, v118) = (v192, v195, v163, v189, v188, v191);
									continue 'l6;
								} else {
									v121 = v191;
									break 'b16;
								}
							} else {
								v121 = v118;
								break 'b16;
							}
						} else {
							v121 = v118;
							break 'b16;
						}
					}
					v122 = bsl_w(v87, v121, splat64(0u64 as u64));
					v123 = orr_r(v86, v87);
					(v91, v92, v93) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v91, v92, v93) = (v86, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v94 = bic_r(v7, v91);
		v95 = any(&v94);
		if v95 {
			'b18: {
				v199 = ceq_r(v48, splat(2u32 as u32));
				v200 = and_r(v94, v199);
				v201 = any(&v200);
				if v201 {
					v207 = ceq_r(a4, splat(0u32 as u32));
					v208 = bic_r(v200, v207);
					v209 = bsl_r(v208, v60, v52);
					v211 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v212 = cat_w(v209, R([vdupq_n_u32(0); 1]));
					v214 = lo::<1, 2>(bsl_w(v200, { let w0 = l64(v211); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v215 = add64(v211, splat64(63u64 as u64));
					v217 = add64(bsl_w(v200, { let w0 = l64(v215); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v220 = lt64(v217, cat_w(v64, R([vdupq_n_u32(0); 1])));
					v221 = bic_r(v200, v220);
					v223 = bsl_r(v221, v64, (lo::<1, 2>(v217)));
					(v232, v233, v234, v235, v236, v237) = (v200, v214, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v92);
					'l17: loop {
						'b28: {
							v238 = any(&v232);
							if v238 {
								v246 = clt_r(v233, v223);
								v247 = and_r(v232, v246);
								v248 = any(&v247);
								if v248 {
									'b38: {
										v251 = ie6d1bf9e11524fd2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, splat64(a0 as u64), a3, v233);
										v252 = and_r(v247, v207);
										v253 = bic_r(v247, v207);
										v254 = any(&v252);
										if v254 {
											v257 = idff9b01daaa6b9e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v251);
											v258 = v257;
											v261 = bsl_w(v252, sub64(v258, v68), v234);
											v264 = v261;
											break 'b38;
										} else {
											v264 = v234;
											break 'b38;
										}
									}
									v266 = bsl_w(v253, cat_w(v251, R([vdupq_n_u32(0); 1])), v264);
									v268 = mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), v212);
									v270 = ge64(v268, add64(v211, splat64(64u64 as u64)));
									v274 = orr_r(v270, ge64(v211, add64(v268, v212)));
									v275 = and_r(v247, v274);
									v276 = bsl_w(v275, splat64(0u64 as u64), v235);
									v277 = bic_r(v247, v275);
									v279 = ge64(v268, v211);
									v280 = and_r(v277, v279);
									v281 = bic_r(v277, v279);
									v286 = bsl_w(v280, shlv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v268, v211))), R([vdupq_n_u32(0); 1]))), splat(63))), v236);
									v291 = bsl_w(v281, shrv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v211, v268))), R([vdupq_n_u32(0); 1]))), splat(63))), v286);
									v292 = bsl_w(v277, v291, v276);
									v294 = bsl_w(v247, orr_r(v237, v292), v237);
									v295 = bic_r(v247, v91);
									v296 = any(&v295);
									if v296 {
										v298 = add_r(v233, splat(1u32 as u32));
										(v232, v233, v234, v235, v236, v237) = (v295, v298, v266, v292, v291, v294);
										continue 'l17;
									} else {
										v240 = v294;
										break 'b28;
									}
								} else {
									v240 = v237;
									break 'b28;
								}
							} else {
								v240 = v237;
								break 'b28;
							}
						}
						v241 = bic_r(v200, v91);
						v242 = bsl_w(v241, v240, v93);
						v243 = orr_r(v91, v241);
						(v226, v227, v228) = (v243, v240, v242);
						break 'b18;
					}
				} else {
					(v226, v227, v228) = (v91, v92, v93);
					break 'b18;
				}
			}
			v229 = bic_r(v94, v226);
			v230 = any(&v229);
			if v230 {
				'b37: {
					v302 = ceq_r(v48, splat(4u32 as u32));
					v303 = and_r(v229, v302);
					v304 = any(&v303);
					if v304 {
						'b40: {
							v308 = ceq_r(a4, splat(0u32 as u32));
							v309 = and_r(v303, v308);
							v310 = any(&v309);
							if v310 {
								v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v329, v330, v331) = (v309, v64, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v332 = any(&v329);
										if v332 {
											v338 = cgt_r(sub_r(v330, v331), splat(1u32 as u32));
											v339 = and_r(v329, v338);
											v340 = any(&v339);
											if v340 {
												v344 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v330).0[r], vdupq_n_s32(-1))));
												v346 = lda_u32(add64(a3, splat64(24u64 as u64)), v339);
												v348 = lda_u32(add64(a3, splat64(28u64 as u64)), v339);
												v351 = add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32));
												v354 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v339, v351), 1);
												v356 = ge64(v320, v354);
												v357 = and_r(v339, v356);
												v358 = bic_r(v339, v356);
												v359 = bsl_r(v357, v344, v331);
												v360 = bsl_r(v358, v344, v330);
												v361 = bic_r(v339, v226);
												(v329, v330, v331) = (v361, v360, v359);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v334 = bic_r(v309, v226);
									(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v334, v331, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v227);
									'l59: loop {
										'b76: {
											v377 = any(&v364);
											if v377 {
												v384 = clt_r(v365, v64);
												v385 = and_r(v364, v384);
												v386 = any(&v385);
												if v386 {
													'b96: {
														v390 = lda_u32(add64(a3, splat64(24u64 as u64)), v385);
														v392 = lda_u32(add64(a3, splat64(28u64 as u64)), v385);
														v394 = add_r(v390, mul_r(v365, v392));
														v395 = add_r(v394, splat(48u32 as u32));
														v398 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v385, v395), 1);
														v399 = add64(v320, splat64(64u64 as u64));
														v401 = ge64(v398, v399);
														v402 = and_r(v385, v401);
														v403 = orr_r(v366, v402);
														v404 = bic_r(v385, v403);
														v405 = bic_r(v404, v226);
														v406 = any(&v405);
														if v406 {
															v411 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v394), 1);
															v412 = add_r(v394, splat(8u32 as u32));
															v415 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v412), 1);
															v416 = v415;
															v417 = v411;
															v418 = sub64(v416, v417);
															v419 = { let w0 = l64(v418); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v421 = bsl_r(v405, (lo::<1, 2>(v419)), v367);
															v423 = bsl_r(v405, sub_r(splat(64u32 as u32), v421), v368);
															v424 = mul_r(v365, splat(128u32 as u32));
															v425 = sub_r(v56, v424);
															v427 = clt_r(splat(128u32 as u32), v425);
															v428 = and_r(v405, v427);
															v429 = bic_r(v405, v427);
															v431 = bsl_r(v429, v425, bsl_r(v428, splat(128u32 as u32), v369));
															v432 = bsl_r(v405, v431, v370);
															v434 = ceq_r(v423, splat(0u32 as u32));
															v435 = and_r(v405, v434);
															v436 = bic_r(v405, v403);
															v437 = bic_r(v436, v435);
															v438 = bic_r(v437, v226);
															v439 = any(&v438);
															if v439 {
																'b108: {
																	v454 = ge64(v398, v320);
																	v455 = and_r(v438, v454);
																	v456 = bic_r(v438, v454);
																	v457 = bsl_r(v455, splat(0u32 as u32), v371);
																	v458 = any(&v456);
																	if v458 {
																		v461 = sub64(v320, v398);
																		v462 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																		v465 = bsl_r(v456, (lo::<1, 2>(bsl_w(v456, { let w0 = l64(v461); let w1 = l64(v462); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v457);
																		v468 = v465;
																		break 'b108;
																	} else {
																		v468 = v457;
																		break 'b108;
																	}
																}
																v469 = add64(v320, splat64(63u64 as u64));
																v470 = sub64(v469, v398);
																v471 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																v474 = add_r((lo::<1, 2>(bsl_w(v438, { let w0 = l64(v470); let w1 = l64(v471); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v476 = clt_r(v432, v474);
																v477 = and_r(v438, v476);
																v478 = bic_r(v438, v476);
																v480 = bsl_r(v478, v474, bsl_r(v477, v432, v372));
																v481 = bsl_r(v438, v480, v373);
																v483 = lt64(v469, v398);
																v484 = and_r(v438, v483);
																v485 = bsl_r(v484, splat(0u32 as u32), v481);
																(v487, v488, v489, v490, v491) = (v438, v468, v374, v375, v376);
																'l114: loop {
																	v492 = any(&v487);
																	if v492 {
																		v495 = clt_r(v488, v485);
																		v496 = and_r(v487, v495);
																		v497 = any(&v496);
																		if v497 {
																			v501 = i55a7fe8bce3ecc0d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v496, splat64(a0 as u64), a3, add_r(v424, v488));
																			v503 = sub64(v501, v417);
																			v506 = add64(v398, mul64(cat_w(v488, R([vdupq_n_u32(0); 1])), v471));
																			v507 = ge64(v506, v399);
																			v511 = orr_r(v507, ge64(v320, add64(v506, v471)));
																			v512 = and_r(v496, v511);
																			v513 = bsl_w(v512, splat64(0u64 as u64), v489);
																			v514 = bic_r(v496, v512);
																			v516 = ge64(v506, v320);
																			v517 = and_r(v514, v516);
																			v518 = bic_r(v514, v516);
																			v523 = bsl_w(v517, shlv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v506, v320))), R([vdupq_n_u32(0); 1]))), splat(63))), v490);
																			v528 = bsl_w(v518, shrv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v320, v506))), R([vdupq_n_u32(0); 1]))), splat(63))), v523);
																			v529 = bsl_w(v514, v528, v513);
																			v531 = bsl_w(v496, orr_r(v491, v529), v491);
																			v532 = bic_r(v496, v226);
																			v533 = any(&v532);
																			if v533 {
																				v536 = add_r(v488, splat(1u32 as u32));
																				(v487, v488, v489, v490, v491) = (v532, v536, v529, v528, v531);
																				continue 'l114;
																			} else {
																				(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v529, v528, v531);
																				break 'b96;
																			}
																		} else {
																			(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																			break 'b96;
																		}
																	} else {
																		(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																		break 'b96;
																	}
																}
															} else {
																(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v371, v372, v373, v374, v375, v376);
																break 'b96;
															}
														} else {
															(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v367, v368, v369, v370, v371, v372, v373, v374, v375, v376);
															break 'b96;
														}
													}
													if v406 {
														v539 = add_r(v365, splat(1u32 as u32));
														(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v405, v539, v403, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451);
														continue 'l59;
													} else {
														v379 = v451;
														break 'b76;
													}
												} else {
													v379 = v376;
													break 'b76;
												}
											} else {
												v379 = v376;
												break 'b76;
											}
										}
										v380 = bsl_w(v334, v379, v228);
										v381 = orr_r(v226, v334);
										(v323, v324, v325) = (v381, v379, v380);
										break 'b40;
									}
								}
							} else {
								(v323, v324, v325) = (v226, v227, v228);
								break 'b40;
							}
						}
						v326 = bic_r(v303, v323);
						v327 = any(&v326);
						if v327 {
							'b61: {
								v543 = cgt_r(v52, splat(0u32 as u32));
								v544 = and_r(v326, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v64, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v324);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = lda_u32(add64(a3, splat64(24u64 as u64)), v592);
												v601 = lda_u32(add64(a3, splat64(28u64 as u64)), v592);
												v603 = add_r(v599, mul_r(v584, v601));
												v606 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v603), 1);
												v607 = v606;
												v609 = sub64(v607, v68);
												v611 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v615 = orr_r(v611, ge64(v549, add64(v597, v550)));
												v616 = and_r(v592, v615);
												v617 = bsl_w(v616, splat64(0u64 as u64), v585);
												v618 = bic_r(v592, v616);
												v620 = ge64(v597, v549);
												v621 = and_r(v618, v620);
												v622 = bic_r(v618, v620);
												v627 = bsl_w(v621, shlv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v632 = bsl_w(v622, shrv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v627);
												v633 = bsl_w(v618, v632, v617);
												v635 = bsl_w(v592, orr_r(v587, v633), v587);
												v636 = bic_r(v592, v323);
												v637 = any(&v636);
												if v637 {
													v640 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v636, v640, v633, v632, v635);
													continue 'l60;
												} else {
													v564 = v635;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v324;
									break 'b61;
								}
							}
							v565 = cat_w(v64, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v52, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v326, v576);
							v578 = bsl_w(v577, v564, v325);
							v579 = orr_r(v323, v577);
							v580 = bic_r(v326, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v644 = lt64(v571, v573);
									v645 = and_r(v580, v644);
									v646 = bic_r(v580, v644);
									v647 = any(&v645);
									if v647 {
										v650 = sub64(v573, v571);
										v651 = cat_w(v60, R([vdupq_n_u32(0); 1]));
										v653 = lo::<1, 2>(bsl_w(v645, { let w0 = l64(v650); let w1 = l64(v651); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v656 = v653;
										break 'b89;
									} else {
										v656 = splat(v16 as u32);
										break 'b89;
									}
								}
								v657 = bsl_r(v646, splat(0u32 as u32), v656);
								v659 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v660 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v663 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v659); let w1 = l64(v660); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v665 = clt_r(v64, v663);
								v666 = bic_r(v580, v665);
								v667 = bsl_r(v666, v663, v64);
								(v669, v670, v671, v672, v673, v674, v675) = (v580, v657, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v676 = any(&v669);
										if v676 {
											v683 = clt_r(v670, v667);
											v684 = and_r(v669, v683);
											v685 = any(&v684);
											if v685 {
												v689 = lda_u32(add64(a3, splat64(24u64 as u64)), v684);
												v691 = lda_u32(add64(a3, splat64(28u64 as u64)), v684);
												v693 = add_r(v689, mul_r(v670, v691));
												v694 = add_r(v693, splat(8u32 as u32));
												v697 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v694), 1);
												v698 = v697;
												v701 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v693), 1);
												v703 = sub64(v698, v701);
												v704 = { let w0 = l64(v703); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v706 = bsl_r(v684, (lo::<1, 2>(v704)), v671);
												v708 = bsl_r(v684, sub_r(splat(64u32 as u32), v706), v672);
												v709 = add_r(v693, splat(48u32 as u32));
												v712 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v709), 1);
												v713 = shl64(v712, (7u64 as u32) % 64);
												v715 = orr_r(v713, cat_w(v708, R([vdupq_n_u32(0); 1])));
												v718 = add64(v571, mul64(cat_w(v670, R([vdupq_n_u32(0); 1])), v660));
												v719 = ge64(v718, v574);
												v723 = orr_r(v719, ge64(v573, add64(v718, v660)));
												v724 = and_r(v684, v723);
												v725 = bsl_w(v724, splat64(0u64 as u64), v673);
												v726 = bic_r(v684, v724);
												v728 = ge64(v718, v573);
												v729 = and_r(v726, v728);
												v730 = bic_r(v726, v728);
												v735 = bsl_w(v729, shlv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v718, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v674);
												v740 = bsl_w(v730, shrv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v718))), R([vdupq_n_u32(0); 1]))), splat(63))), v735);
												v741 = bsl_w(v726, v740, v725);
												v743 = bsl_w(v684, orr_r(v675, v741), v675);
												v744 = bic_r(v684, v579);
												v745 = any(&v744);
												if v745 {
													v748 = add_r(v670, splat(1u32 as u32));
													(v669, v670, v671, v672, v673, v674, v675) = (v744, v748, v706, v708, v741, v740, v743);
													continue 'l97;
												} else {
													v678 = v743;
													break 'b111;
												}
											} else {
												v678 = v675;
												break 'b111;
											}
										} else {
											v678 = v675;
											break 'b111;
										}
									}
									v679 = bsl_w(v580, v678, v578);
									v680 = orr_r(v579, v580);
									(v313, v314, v315) = (v680, v678, v679);
									break 'b37;
								}
							} else {
								(v313, v314, v315) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v313, v314, v315) = (v323, v324, v325);
							break 'b37;
						}
					} else {
						(v313, v314, v315) = (v226, v227, v228);
						break 'b37;
					}
				}
				v316 = bic_r(v229, v313);
				v317 = any(&v316);
				if v317 {
					'b58: {
						v752 = ceq_r(v48, splat(5u32 as u32));
						v753 = and_r(v316, v752);
						v754 = any(&v753);
						if v754 {
							'b63: {
								v758 = v40.wrapping_add(((v42 as u64)));
								v762 = add64(splat64(v758 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v44 as u32)), R([vdupq_n_u32(0); 1])));
								v764 = ceq_r(a4, splat(1u32 as u32));
								v765 = and_r(v753, v764);
								v766 = any(&v765);
								if v766 {
									v775 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v776 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v778 = lo::<1, 2>(bsl_w(v765, { let w0 = l64(v775); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v779 = add64(v775, splat64(63u64 as u64));
									v781 = add64(bsl_w(v765, { let w0 = l64(v779); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v784 = lt64(v781, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v785 = bic_r(v765, v784);
									v787 = bsl_r(v785, v64, (lo::<1, 2>(v781)));
									(v796, v797, v798, v799, v800) = (v765, v778, splat64(v25 as u64), splat64(v25 as u64), v314);
									'l62: loop {
										'b83: {
											v801 = any(&v796);
											if v801 {
												v809 = clt_r(v797, v787);
												v810 = and_r(v796, v809);
												v811 = any(&v810);
												if v811 {
													v815 = mul64(cat_w(v797, R([vdupq_n_u32(0); 1])), v776);
													v819 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v797), R([vdupq_n_u32(0); 1]))), v810);
													v820 = v819;
													v822 = sub64(v820, v68);
													v824 = ge64(v815, add64(v775, splat64(64u64 as u64)));
													v828 = orr_r(v824, ge64(v775, add64(v815, v776)));
													v829 = and_r(v810, v828);
													v830 = bsl_w(v829, splat64(0u64 as u64), v798);
													v831 = bic_r(v810, v829);
													v833 = ge64(v815, v775);
													v834 = and_r(v831, v833);
													v835 = bic_r(v831, v833);
													v840 = bsl_w(v834, shlv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v815, v775))), R([vdupq_n_u32(0); 1]))), splat(63))), v799);
													v845 = bsl_w(v835, shrv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v775, v815))), R([vdupq_n_u32(0); 1]))), splat(63))), v840);
													v846 = bsl_w(v831, v845, v830);
													v848 = bsl_w(v810, orr_r(v800, v846), v800);
													v849 = bic_r(v810, v313);
													v850 = any(&v849);
													if v850 {
														v853 = add_r(v797, splat(1u32 as u32));
														(v796, v797, v798, v799, v800) = (v849, v853, v846, v845, v848);
														continue 'l62;
													} else {
														v803 = v848;
														break 'b83;
													}
												} else {
													v803 = v800;
													break 'b83;
												}
											} else {
												v803 = v800;
												break 'b83;
											}
										}
										v804 = bic_r(v765, v313);
										v805 = bsl_w(v804, v803, v315);
										v806 = orr_r(v313, v804);
										(v790, v791, v792) = (v806, v803, v805);
										break 'b63;
									}
								} else {
									(v790, v791, v792) = (v313, v314, v315);
									break 'b63;
								}
							}
							v793 = bic_r(v753, v790);
							v794 = any(&v793);
							if v794 {
								v857 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v858 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v860 = lo::<1, 2>(bsl_w(v793, { let w0 = l64(v857); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v861 = add64(v857, splat64(63u64 as u64));
								v863 = add64(bsl_w(v793, { let w0 = l64(v861); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v866 = lt64(v863, cat_w(v56, R([vdupq_n_u32(0); 1])));
								v867 = bic_r(v793, v866);
								v869 = bsl_r(v867, v56, (lo::<1, 2>(v863)));
								(v872, v873, v874, v875, v876) = (v793, v860, splat64(v25 as u64), splat64(v25 as u64), v791);
								'l84: loop {
									'b100: {
										v877 = any(&v872);
										if v877 {
											v884 = clt_r(v873, v869);
											v885 = and_r(v872, v884);
											v886 = any(&v885);
											if v886 {
												v889 = i55a7fe8bce3ecc0d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v885, splat64(a0 as u64), a3, v873);
												v890 = v889;
												(v893, v894, v895) = (v885, splat(0u32 as u32), v64);
												'l107: loop {
													'b119: {
														v896 = any(&v893);
														if v896 {
															v931 = clt_r(v894, v895);
															v932 = and_r(v893, v931);
															v933 = any(&v932);
															if v933 {
																v937 = R(core::array::from_fn(|r| vshlq_u32(add_r(v894, v895).0[r], vdupq_n_s32(-1))));
																v941 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v937), R([vdupq_n_u32(0); 1]))), v932);
																v944 = lt64s(v941, v890);
																v945 = and_r(v932, v944);
																v946 = bic_r(v932, v944);
																v948 = bsl_r(v945, add_r(v937, splat(1u32 as u32)), v894);
																v949 = bsl_r(v946, v937, v895);
																v950 = bic_r(v932, v790);
																(v893, v894, v895) = (v950, v948, v949);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v898 = bic_r(v885, v790);
													v900 = mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), v858);
													v901 = cat_w(v894, R([vdupq_n_u32(0); 1]));
													v903 = ge64(v900, add64(v857, splat64(64u64 as u64)));
													v907 = orr_r(v903, ge64(v857, add64(v900, v858)));
													v908 = and_r(v898, v907);
													v909 = bsl_w(v908, splat64(0u64 as u64), v874);
													v910 = bic_r(v898, v908);
													v912 = ge64(v900, v857);
													v913 = and_r(v910, v912);
													v914 = bic_r(v910, v912);
													v919 = bsl_w(v913, shlv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v900, v857))), R([vdupq_n_u32(0); 1]))), splat(63))), v875);
													v924 = bsl_w(v914, shrv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v857, v900))), R([vdupq_n_u32(0); 1]))), splat(63))), v919);
													v925 = bsl_w(v910, v924, v909);
													v927 = bsl_w(v898, orr_r(v876, v925), v876);
													v928 = any(&v898);
													if v928 {
														v953 = add_r(v873, splat(1u32 as u32));
														(v872, v873, v874, v875, v876) = (v898, v953, v925, v924, v927);
														continue 'l84;
													} else {
														v879 = v927;
														break 'b100;
													}
												}
											} else {
												v879 = v876;
												break 'b100;
											}
										} else {
											v879 = v876;
											break 'b100;
										}
									}
									v880 = bsl_w(v793, v879, v792);
									v881 = orr_r(v790, v793);
									(v769, v770) = (v881, v880);
									break 'b58;
								}
							} else {
								(v769, v770) = (v790, v792);
								break 'b58;
							}
						} else {
							(v769, v770) = (v313, v315);
							break 'b58;
						}
					}
					v771 = bic_r(v316, v769);
					v772 = bsl_w(v771, splat64(0u64 as u64), v770);
					v204 = v772;
					break 'b13;
				} else {
					v204 = v315;
					break 'b13;
				}
			} else {
				v204 = v228;
				break 'b13;
			}
		} else {
			v204 = v93;
			break 'b13;
		}
	}
	return v204;
}

/// `text_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe4fd5e60614d938(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: u32;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v64: u32;
	let mut v166: u32;
	let mut v164: u32;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: u32;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 92u32, a2);
							v41 = v101;
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 34u32, a2);
															(v111, v112) = (v12, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v11);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v11);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v11);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v11);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v11);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, v11);
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v12, v144);
													break 'b28;
												} else {
													v41 = v112;
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v12, v148);
												break 'b30;
											} else {
												v41 = v116;
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v12, v152);
											break 'b29;
										} else {
											v41 = v120;
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v12, v156);
										break 'b31;
									} else {
										v41 = v124;
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = ie210f19d9fd215bd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = 4294967295u32;
											break 'b51;
										} else {
											v164 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, v159, a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = if any(&v127) { v166 } else { v128 };
									(v131, v132) = (v12, v167);
									break 'b32;
								} else {
									v41 = v128;
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v131, 92u32, a2);
								v173 = if any(&v131) { v172 } else { v132 };
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = v55;
								break 'b3;
							}
						} else {
							v41 = v55;
							break 'b3;
						}
					} else {
						v41 = v55;
						break 'b3;
					}
				}
			} else {
				v41 = v55;
				break 'b3;
			}
		}
	}
	return v41;
}

/// `doc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe7f38fe86c92602(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v16);
	v18 = (cx.fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(20224), 168);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(20232), 168);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20232)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(20240), 168);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(20240)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(20248), 168);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v27 as u64), |j| (((cx.fp as u64).wrapping_add(20248)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v40 = ld_u64(((cx.fp as u64).wrapping_add(20232)) as *const u8, iota(0), 168);
	i52f1e1b1defc0b4c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v40, splat64(v21 as u64), add64(v28, splat64(32u64 as u64)));
	v43 = fla((cx.fp as u64).wrapping_add(25600), 168);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(20224), &v3, 168);
	v45 = fla((cx.fp as u64).wrapping_add(7168), 168);
	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(25600), &v3, 168);
	v47 = fla((cx.fp as u64).wrapping_add(12800), 168);
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(7168), &v3, 168);
	return ;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibeb73b3ae1b882a8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v27: bool;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, 0u32, splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v36 = bsl_r(v21, splat(v35 as u32), v23);
						v38 = clt_r(splat(v22 as u32), v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v49 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = bsl_r(v39, splat(v49 as u32), v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, splat(v22 as u32), v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v60 = v22.wrapping_add(1u32);
								(v21, v22, v23, v24, v25, v26) = (v56, v60, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibed803ad23c673f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

