//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb33cf13ad55b3a1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v122: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v186: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: bool;
	let mut v211: bool;
	let mut v208: u32;
	let mut v209: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v221: u32;
	let mut v222: bool;
	let mut v229: bool;
	let mut v226: u32;
	let mut v227: bool;
	let mut v232: R<2>;
	let mut v234: R<2>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(14336);
	if62cd387a848791b(cx, fp.wrapping_add(77312), v7);
	v59 = (fp as u64).wrapping_add(94208);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = if762121b01fc084b(cx, fp.wrapping_add(77312), v7, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = id2ad57e00e046617(cx, fp.wrapping_add(77312), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 15] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = fla((fp as u64).wrapping_add(20992), 216);
				v126 = fla((fp as u64).wrapping_add(27904), 216);
				i8ea22954b35a6ebf(cx, fp.wrapping_add(77312), v7, v56, v70, v73, true);
				v128 = fla((fp as u64).wrapping_add(97280), 216);
				cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(97280), &v7, 216);
				cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(97280), &v7, 216);
				v132 = ld_u64(((fp as u64).wrapping_add(27904).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = fla((fp as u64).wrapping_add(34816), 64);
				v136 = v70.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = icf4e1a1928d3c175(cx, fp.wrapping_add(77312), v7, v56, v137);
				v139 = fla((fp as u64).wrapping_add(36864), 4);
				id097e43695e3481e(cx, fp.wrapping_add(77312), v7, v138, v134);
				v141 = fla((fp as u64).wrapping_add(80384), 64);
				cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(80384), &v7, 64);
				v144 = (((v136 as u64)) as *const u32).read_unaligned();
				v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(77312), v7, v56, v144);
				i4e08ddf4ba03a55f(cx, fp.wrapping_add(77312), v7, v135, a30, a31, a27);
				v147 = cne_r(a30, splat(0u32 as u32));
				v148 = v147;
				v149 = bic_r(v7, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v149, 64);
					v154 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v155 = (((fp as u64).wrapping_add(77312).wrapping_add(first(&v149) as u64 * 64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = bsl_r(v149, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), v147);
					v162 = v159;
					break 'b16;
				} else {
					v162 = v147;
					break 'b16;
				}
			}
			v163 = v162;
			v164 = and_r(v7, v163);
			v165 = bic_r(v7, v164);
			v166 = any(&v165);
			if v166 {
				v169 = (((v70.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = icf4e1a1928d3c175(cx, fp.wrapping_add(77312), v165, v56, v169);
				v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v173 = v145.wrapping_add(432u64);
				v174 = (((fp as u64).wrapping_add(27904).wrapping_add(192u64).wrapping_add(first(&v165) as u64 * 216)) as *const u64).read_unaligned();
				v175 = i9fbe55644bd6e177(cx, fp.wrapping_add(77312), v165, v174, v170, v172, v173);
				if ((!v175)) {
					v179 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
					v181 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let mut b = bits(&v165); if b != 0 { let a = l64(add64(v181, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					return ;
				} else {
					if v166 {
						'b25: {
							v186 = fla((fp as u64).wrapping_add(39168), 104);
							v188 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = icf4e1a1928d3c175(cx, fp.wrapping_add(77312), v165, v56, v188);
							v190 = fla((fp as u64).wrapping_add(77312), 64);
							cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
							v192 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v194 = lda_u32_o(add64(v192, splat64(4u64 as u64)), v165);
							v195 = fla((fp as u64).wrapping_add(42496), 4);
							i6f989ba3f065bd7d(cx, fp.wrapping_add(77312), v165, splat64(v189 as u64), v125, v194);
							v197 = fla((fp as u64).wrapping_add(103424), 104);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(103424), &v165, 104);
							iffb1f734cc2535a5(cx, fp.wrapping_add(77312), v165, v125, v135, v145, v186, 3u32, v81);
							v201 = v81.wrapping_add(360u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = (v202 != 0u32);
							if v203 {
								v211 = v203;
								break 'b25;
							} else {
								v208 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v209 = (v208 != 0u32);
								v211 = v209;
								break 'b25;
							}
						}
						'b28: {
							if ((!v211)) {
								v214 = fla((fp as u64).wrapping_add(45824), 480);
								if4994b587c2d5de5(cx, fp.wrapping_add(77312), v165, v125, splat64(v145 as u64));
								v216 = fla((fp as u64).wrapping_add(114688), 480);
								cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(114688), &v165, 480);
								i9f8d7e7ff7d6cc77(cx, fp.wrapping_add(77312), v165, v145, v214, v81);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v221 = (((v201 as u64)) as *const u32).read_unaligned();
							v222 = (v221 != 0u32);
							if v222 {
								v229 = v222;
								break 'b31;
							} else {
								v226 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v227 = (v226 != 0u32);
								v229 = v227;
								break 'b31;
							}
						}
						if ((!v229)) {
							v232 = fla((fp as u64).wrapping_add(61184), 480);
							if4994b587c2d5de5(cx, fp.wrapping_add(77312), v165, v125, splat64(v145 as u64));
							v234 = fla((fp as u64).wrapping_add(114688), 480);
							cpyb((fp as u64).wrapping_add(61184), (fp as u64).wrapping_add(114688), &v165, 480);
							i8798c6e649ba6047(cx, fp.wrapping_add(77312), v165, v125, v145, v232, v81);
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

/// `ch_measure`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb3e6581e6517a78(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) {
	let mut v7: R<1>;
	let mut v18: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v187: i64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v194: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v149: u32;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v184: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v238: R<2>;
	let mut v385: u64;
	let mut v239: R<2>;
	let mut v386: u64;
	let mut v240: R<2>;
	let mut v387: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v278: u32;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v288: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v309: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v375: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v323: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: R<2>;
	let mut v388: u64;
	let mut v332: R<2>;
	let mut v389: u64;
	let mut v333: R<2>;
	let mut v390: u64;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v367: u32;
	v7 = k;
	v18 = R([vdupq_n_u32(0); 1]);
	v35 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), a2));
	v37 = add64(splat64(a1 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v35); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(v35, splat(4u32 as u32));
	v41 = add64(splat64(a1 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v39); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(v35, splat(8u32 as u32));
	v45 = add64(splat64(a1 as u64), cat_w(v43, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v43); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(v35, splat(12u32 as u32));
	v49 = add64(splat64(a1 as u64), cat_w(v47, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v47); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v51 = ide4c3d110470d1d4(cx, fp.wrapping_add(15872), v7, a0, a2);
	v53 = ceq_r(v51, splat(4294967295u32 as u32));
	v54 = and_r(v7, v53);
	v55 = bic_r(v7, v54);
	v56 = any(&v55);
	if v56 {
		v58 = add64(a0, splat64(176u64 as u64));
		v59 = lda_u32(v58, v55);
		v60 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v55, a0, v59, a2, splat(0u32 as u32));
		v61 = lda_u32(v58, v55);
		v62 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v55, a0, v61, a2, splat(1u32 as u32));
		v63 = ia0251aceb29e3323(cx, fp.wrapping_add(15872), v55, a0, splat64(a1 as u64), v60, v62);
		v64 = i1e15c848bffcdfcb(cx, fp.wrapping_add(15872), v55, a0, v60, v62, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
		(v67, v68, v69, v70, v71, v72, v73) = (v55, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v74 = any(&v67);
				if v74 {
					v80 = cne_r(v68, splat(4294967295u32 as u32));
					v81 = and_r(v67, v80);
					v82 = any(&v81);
					if v82 {
						'b13: {
							v85 = add64(a0, splat64(180u64 as u64));
							v86 = lda_u32(v85, v81);
							v87 = i619b1e4c01709e64(cx, fp.wrapping_add(23552), v81, a0, v86, v68, splat(2u32 as u32));
							v88 = bsl_w(v81, v87, v69);
							v89 = lda_u32(v85, v81);
							v90 = i619b1e4c01709e64(cx, fp.wrapping_add(23552), v81, a0, v89, v68, splat(3u32 as u32));
							v91 = bsl_w(v81, v90, v70);
							v92 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v71);
							v93 = ie1b4053892cc6088(cx, fp.wrapping_add(15872), v81, a0, v60, v62, v88, v91);
							v94 = lda_u32(v85, v81);
							v95 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v81, a0, v94, v68, splat(4u32 as u32));
							v97 = bsl_r(v81, add_r(v72, splat(1u32 as u32)), v72);
							v98 = cgt_r(v93, splat(16u32 as u32));
							v101 = and_r(v98, ceq_r(v73, splat(0u32 as u32)));
							v102 = and_r(v81, v101);
							v103 = bsl_r(v102, splat(2u32 as u32), v73);
							v105 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
							v108 = eq64(v95, splat64(((v105 as i64)) as u64));
							v109 = and_r(v81, v108);
							v110 = any(&v109);
							if v110 {
								v113 = lda_u32(v85, v109);
								v114 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v109, a0, v113, v68, splat(5u32 as u32));
								v116 = ceq_r(v93, splat(0u32 as u32));
								v117 = bic_r(v109, v116);
								v120 = i631f9663d1579c41(cx, fp.wrapping_add(15872), v109, a1, v114, bsl_r(v117, sub_r(v93, splat(1u32 as u32)), splat(0u32 as u32)));
								v121 = ceq_r(v120, splat(4294967295u32 as u32));
								v124 = and_r(v121, ceq_r(v103, splat(0u32 as u32)));
								v125 = and_r(v109, v124);
								v126 = bsl_r(v125, splat(10u32 as u32), v103);
								(v129, v130) = (v109, v126);
								break 'b13;
							} else {
								(v129, v130) = (v18, v103);
								break 'b13;
							}
						}
						'b21: {
							v131 = bic_r(v81, v129);
							v132 = bic_r(v131, v54);
							v133 = any(&v132);
							if v133 {
								'b24: {
									v136 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
									v138 = eq64(v95, splat64(((v136 as i64)) as u64));
									v139 = v138;
									v140 = bic_r(v132, v139);
									v141 = any(&v140);
									if v141 {
										v149 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
										v152 = bsl_r(v140, eq64(v95, splat64(((v149 as i64)) as u64)), v138);
										v155 = v152;
										break 'b24;
									} else {
										v155 = v138;
										break 'b24;
									}
								}
								v156 = v155;
								v157 = and_r(v132, v156);
								v158 = orr_r(v129, v157);
								v159 = bic_r(v132, v158);
								v160 = bic_r(v159, v54);
								v161 = any(&v160);
								if v161 {
									v163 = fla((fp as u64).wrapping_add(10496), 4);
									v164 = lda_u32(v85, v160);
									v165 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v160, a0, v164, v68, splat(5u32 as u32));
									v166 = i739bcc51bf7f2e50(cx, fp.wrapping_add(15872), v160, a1, v165, v93);
									{ let v = v166; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v160, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v168 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v169 = cne_r(v168, splat(4294967295u32 as u32));
									v171 = and_r(v169, ceq_r(v63, R([vdupq_n_u32(0); 1])));
									v172 = v171;
									v173 = and_r(v160, v172);
									v174 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v176 = and_r(v171, cne_r(v174, splat(6u32 as u32)));
									v179 = and_r(v176, ceq_r(v130, splat(0u32 as u32)));
									v180 = and_r(v160, v179);
									v181 = bsl_r(v180, splat(3u32 as u32), v130);
									v144 = v181;
									break 'b21;
								} else {
									v144 = v130;
									break 'b21;
								}
							} else {
								v144 = v130;
								break 'b21;
							}
						}
						v145 = bic_r(v81, v54);
						v146 = any(&v145);
						if v146 {
							v184 = i1e15c848bffcdfcb(cx, fp.wrapping_add(15872), v145, a0, v60, v62, v92, v88, v91);
							(v67, v68, v69, v70, v71, v72, v73) = (v145, v184, v88, v91, v92, v97, v144);
							continue 'l3;
						} else {
							(v76, v77) = (v97, v144);
							break 'b8;
						}
					} else {
						(v76, v77) = (v72, v73);
						break 'b8;
					}
				} else {
					(v76, v77) = (v72, v73);
					break 'b8;
				}
			}
			if v56 {
				'b18: {
					v187 = ((-1i64 as i32) as i64);
					v188 = ie1b4053892cc6088(cx, fp.wrapping_add(15872), v55, a0, v60, v62, splat64(v187 as u64), splat64(v187 as u64));
					v189 = add_r(v35, splat(16u32 as u32));
					v192 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v189), 1);
					v194 = (((a1.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
					v195 = add_r(v35, splat(20u32 as u32));
					v198 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v195), 1);
					v200 = add_r(splat(v194 as u32), mul_r(splat(168u32 as u32), v198));
					v202 = cgt_r(v76, splat(64u32 as u32));
					v203 = and_r(v55, v202);
					v204 = bic_r(v55, v202);
					v205 = bsl_r(v203, splat(1u32 as u32), v77);
					v206 = cgt_r(v188, splat(16u32 as u32));
					v209 = and_r(v206, ceq_r(v205, splat(0u32 as u32)));
					v210 = and_r(v204, v209);
					v211 = bsl_r(v210, splat(2u32 as u32), v205);
					v212 = ceq_r(v211, splat(0u32 as u32));
					v215 = and_r(v212, cgt_r(v192, splat(0u32 as u32)));
					v216 = and_r(v55, v215);
					v217 = any(&v216);
					if v217 {
						v220 = ib9f773eac02d9271(cx, fp.wrapping_add(15872), v216, a0, splat64(a1 as u64), v200, v192, v60, v62, v63);
						v221 = bsl_r(v216, v220, v211);
						v224 = v221;
						break 'b18;
					} else {
						v224 = v211;
						break 'b18;
					}
				}
				'b27: {
					v226 = cne_r(v224, splat(0u32 as u32));
					v227 = and_r(v55, v226);
					v228 = any(&v227);
					if v228 {
						{ let i = words1(v47); stj_u32(v227, v224, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v231 = orr_r(v54, v227);
						v234 = v231;
						break 'b27;
					} else {
						v234 = v54;
						break 'b27;
					}
				}
				v235 = bic_r(v55, v234);
				v236 = any(&v235);
				if v236 {
					v238 = fla((fp as u64).wrapping_add(10496), 4);
					v385 = (fp as u64).wrapping_add(10496);
					v239 = fla((fp as u64).wrapping_add(10752), 4);
					v386 = (fp as u64).wrapping_add(10752);
					v240 = fla((fp as u64).wrapping_add(11008), 4);
					v387 = (fp as u64).wrapping_add(11008);
					v241 = i013e319a2a509551(cx, fp.wrapping_add(15872), v235, a0, splat64(a1 as u64), v60, v62, 0u32, splat(0u32 as u32), v200, v192, v385, v386, v387);
					v242 = v63;
					v243 = bic_r(v235, v242);
					v245 = add_r(v241, bsl_r(v243, splat(1u32 as u32), splat(0u32 as u32)));
					v246 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v249 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v245, splat(1u32 as u32))));
					v252 = add_r(v249, mul_r(splat(4u32 as u32), add_r(v246, v188)));
					v253 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v255 = bsl_r(v243, add_r(splat(2u32 as u32), v253), splat(1u32 as u32));
					v256 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					(v259, v260, v261, v262, v263, v264) = (v235, 0u32, v252, v245, v256, v255);
					'l32: loop {
						'b37: {
							v265 = any(&v259);
							if v265 {
								v273 = clt_r(splat(v260 as u32), v192);
								v274 = and_r(v259, v273);
								v275 = any(&v274);
								if v275 {
									'b43: {
										v278 = 168u32.wrapping_mul(v260);
										v279 = add_r(v200, splat(v278 as u32));
										if v275 {
											(v282, v283, v284, v285, v286, v287) = (v274, 1u32, v261, v262, v263, v264);
											'l42: loop {
												'b48: {
													v288 = (v283 == 1u32);
													if v288 {
														v299 = add_r(v279, splat(32u32 as u32));
														v302 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v299), 1);
														v309 = v302;
														break 'b48;
													} else {
														v304 = add_r(v279, splat(36u32 as u32));
														v307 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v304), 1);
														v309 = v307;
														break 'b48;
													}
												}
												'b51: {
													if v288 {
														v311 = add_r(v279, splat(16u32 as u32));
														v314 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v311), 1);
														v315 = R([{ let r = 0usize; vpopcntq_u32(v314.0[r]) }]);
														v323 = v315;
														break 'b51;
													} else {
														v317 = add_r(v279, splat(12u32 as u32));
														v320 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v317), 1);
														v321 = add_r(v320, splat(1u32 as u32));
														v323 = v321;
														break 'b51;
													}
												}
												'b54: {
													v325 = ceq_r(v309, splat(0u32 as u32));
													v326 = and_r(v282, v325);
													v327 = bic_r(v282, v326);
													v328 = bic_r(v327, v234);
													v329 = any(&v328);
													if v329 {
														v331 = fla((fp as u64).wrapping_add(14080), 4);
														v388 = (fp as u64).wrapping_add(14080);
														v332 = fla((fp as u64).wrapping_add(14336), 4);
														v389 = (fp as u64).wrapping_add(14336);
														v333 = fla((fp as u64).wrapping_add(14592), 4);
														v390 = (fp as u64).wrapping_add(14592);
														v334 = i013e319a2a509551(cx, fp.wrapping_add(15872), v328, a0, splat64(a1 as u64), v60, v62, v283, v279, v200, v192, v388, v389, v390);
														v335 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v338 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v334, splat(1u32 as u32))));
														v341 = add_r(v338, mul_r(splat(4u32 as u32), add_r(v335, v323)));
														v343 = cgt_r(v341, v284);
														v344 = and_r(v328, v343);
														v345 = bsl_r(v344, v341, v284);
														v347 = cgt_r(v334, v285);
														v348 = and_r(v328, v347);
														v349 = bsl_r(v348, v334, v285);
														v350 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v352 = cgt_r(v350, v286);
														v353 = and_r(v328, v352);
														v354 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v355 = bsl_r(v353, v354, v286);
														v357 = bsl_r(v328, add_r(v287, v309), v287);
														(v360, v361, v362, v363) = (v345, v349, v355, v357);
														break 'b54;
													} else {
														(v360, v361, v362, v363) = (v284, v285, v286, v287);
														break 'b54;
													}
												}
												v364 = bic_r(v282, v234);
												v365 = any(&v364);
												if v365 {
													v367 = v283.wrapping_add(1u32);
													if v365 {
														if ((v367 <= 2u32)) {
															(v282, v283, v284, v285, v286, v287) = (v364, v367, v360, v361, v362, v363);
															continue 'l42;
														} else {
															(v290, v291, v292, v293) = (v360, v361, v362, v363);
															break 'b43;
														}
													} else {
														(v290, v291, v292, v293) = (v360, v361, v362, v363);
														break 'b43;
													}
												} else {
													(v290, v291, v292, v293) = (v360, v361, v362, v363);
													break 'b43;
												}
											}
										} else {
											(v290, v291, v292, v293) = (v261, v262, v263, v264);
											break 'b43;
										}
									}
									v294 = bic_r(v274, v234);
									v295 = any(&v294);
									if v295 {
										v375 = v260.wrapping_add(1u32);
										(v259, v260, v261, v262, v263, v264) = (v294, v375, v290, v291, v292, v293);
										continue 'l32;
									} else {
										(v267, v268, v269, v270) = (v290, v293, v291, v292);
										break 'b37;
									}
								} else {
									(v267, v268, v269, v270) = (v261, v264, v262, v263);
									break 'b37;
								}
							} else {
								(v267, v268, v269, v270) = (v261, v264, v262, v263);
								break 'b37;
							}
						}
						if v236 {
							{ let i = words1(v35); stj_u32(v235, v267, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words1(v39); stj_u32(v235, v268, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words1(v43); stj_u32(v235, orr_r(v269, R([{ let r = 0usize; vshlq_u32(v270.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		}
	} else {
		return ;
	}
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb9ef3f2c495e492(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i99e31e53417f2616(cx, fp.wrapping_add(9728), v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = i619b1e4c01709e64(cx, fp.wrapping_add(8192), v1, a1, splat(a2 as u32), (lo::<1, 2>(v16)), splat(a5 as u32));
			if517548ee8952ba6(cx, fp.wrapping_add(8192), v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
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
		return ;
	}
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbfa2664722340cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v33: R<1>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v178: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v180: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v181: R<1>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v199: R<1>;
	let mut v206: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v208: R<1>;
	let mut v315: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v285: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a5, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = ifc51fee8fee337db(cx, fp.wrapping_add(37888), v60, v65, a2, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 1]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = i2113f9b90b5f558d(cx, fp.wrapping_add(37888), v91, a0, v104, a2, a3, a4, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 1]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 376);
						v144 = fla((fp as u64).wrapping_add(23808), 376);
						v145 = (l64(a0)[first(&v28) & 15] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							i0a6f6ce25140bde8(cx, fp.wrapping_add(37888), v28, a0, a5);
							v153 = fla((fp as u64).wrapping_add(55808), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(55808), &v28, 376);
							break 'b22;
						} else {
							icb4a6b1717348632(cx, fp.wrapping_add(37888), v28, v145, a5);
							v157 = fla((fp as u64).wrapping_add(55808), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(55808), &v28, 376);
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23808), &v28, 376);
					v161 = fla((fp as u64).wrapping_add(12080), 376);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 376)) as *mut u8);
					v163 = fla((fp as u64).wrapping_add(12056), 376);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 1]));
					stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 376)) as *mut u8);
					v169 = fla((fp as u64).wrapping_add(12040), 376);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 376)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12048), 376);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 376)) as *mut u8);
					v173 = ic28d88d251fa432d(cx, fp.wrapping_add(37888), v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 1]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = i2113f9b90b5f558d(cx, fp.wrapping_add(37888), v236, a0, v242, a2, a5, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
																	v252 = i2113f9b90b5f558d(cx, fp.wrapping_add(37888), v236, a0, v244, a2, a5, v176, and_r(R([{ let r = 0usize; vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = i2113f9b90b5f558d(cx, fp.wrapping_add(37888), v264, a0, v274, a2, a5, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 1]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = i2113f9b90b5f558d(cx, fp.wrapping_add(37888), v299, a0, v304, a2, a5, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = i2113f9b90b5f558d(cx, fp.wrapping_add(37888), v299, a0, v306, a2, a3, a4, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = ic28d88d251fa432d(cx, fp.wrapping_add(37888), v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc167e030d106265(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i746d57aee9a63d6a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc51fee8fee337db(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = if8e5b63ce8836c45(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc52aab2f0d1c793(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i8ad10183666b789c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_in_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc7aafb05013c720(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	'b5: {
		v4 = k;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v18 = i0eca05bfa1363549(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 2u32);
		v19 = i0eca05bfa1363549(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 3u32);
		v21 = ceq_r(a2, splat(0u32 as u32));
		v22 = and_r(v4, v21);
		v23 = lt64s(v19, splat64((0i64 as i64) as u64));
		v24 = bic_r(v4, v22);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v28 = ceq_r(a2, splat(1u32 as u32));
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = and_r(v23, ge64s(v18, splat64((0i64 as i64) as u64)));
						v38 = and_r(v36, lt64s(v18, splat64((64i64 as i64) as u64)));
						v39 = v38;
						v40 = and_r(v29, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add_r(a3, splat(24u32 as u32));
							v52 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v40, v49), 1);
							v57 = bsl_r(v40, ne64(and_r(shrv64(v52, and_r(lo::<1, 2>(v18), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v38);
							v60 = v57;
							break 'b9;
						} else {
							v60 = v38;
							break 'b9;
						}
					}
					v61 = bsl_r(v29, v60, v23);
					v62 = orr_r(v22, v29);
					(v44, v45) = (v62, v61);
					break 'b8;
				} else {
					(v44, v45) = (v22, v23);
					break 'b8;
				}
			}
			v46 = bic_r(v24, v44);
			v47 = any(&v46);
			if v47 {
				'b14: {
					v64 = ge64s(v19, splat64((0i64 as i64) as u64));
					v65 = v64;
					v66 = and_r(v46, v65);
					v67 = any(&v66);
					if v67 {
						v70 = add_r(a3, splat(0u32 as u32));
						v73 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v66, v70), 1);
						v77 = bsl_r(v66, eq64(v18, sx64(v73)), v64);
						v80 = v77;
						break 'b14;
					} else {
						v80 = v64;
						break 'b14;
					}
				}
				v81 = bsl_r(v46, v80, v45);
				v33 = v81;
				break 'b5;
			} else {
				v33 = v45;
				break 'b5;
			}
		} else {
			v33 = v23;
			break 'b5;
		}
	}
	return v33;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcb863614212c674(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i28e47b050562c414(cx, fp.wrapping_add(2560), v5, a0, splat(a2 as u32));
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i8f2c6c314768cc1d(cx, fp.wrapping_add(2560), v17, v12, splat(a1 as u32));
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i28e47b050562c414(cx, fp.wrapping_add(2560), v25, a0, splat(0u32 as u32));
			v29 = i8f2c6c314768cc1d(cx, fp.wrapping_add(2560), v25, v28, splat(a1 as u32));
			v31 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(2560), v25, add64(v12, splat64(8u64 as u64)), splat(a1 as u32));
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(2560), v40, add64(v12, splat64(72u64 as u64)), splat(a1 as u32));
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcca75fec36dbc9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = ie58125d4bce748b2(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 15] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i7be600293075a3b6(cx, fp.wrapping_add(9728), v14, a0, v11);
						v30 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						i026a0bc39dc77f50(cx, fp.wrapping_add(9728), v14, v22, v11);
						v34 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i7916614001e646db(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i8592620df8aaf82e(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifced8210d981b670(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(32768), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		ibc47fd26fe4b20c9(cx, fp.wrapping_add(32768), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44).wrapping_mul(v46);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd01f53ba4b682ef(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i198fa6ec640ce35c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `ch_fn_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd1a5609068e98df(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1232u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 1])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 83u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i631f9663d1579c41(cx, fp.wrapping_add(0), v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd25853bdc49a619(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ldg_u64_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `i128_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd2aca0048e8baea(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v5 = k;
	v10 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v11 = a1;
	v12 = mul64(v10, v11);
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((fp as u64).wrapping_add(1536), 4);
	{ let v: R<2> = v21; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v: R<2> = v23; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	return ;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd6921495385ea70(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v39 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v2);
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 1]))), v2);
			v48 = lda_u32_o(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = i0116569496edc7f7(cx, fp.wrapping_add(2048), v51, a0, v37, splat(a4 as u32));
				v62 = lda_u32_o(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
				v63 = ic9a7e615e60473cf(cx, fp.wrapping_add(2048), v51, a1, v62);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = i5a5df0f91a40b973(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3, a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd76fcdc950e1153(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v34: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v44: bool;
	let mut v47: bool;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v15 = i19f7717ab5a26b32(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v16 = a2.wrapping_add(324u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = i5c6de5ab27931bf4(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v34 = (((v16 as u64)) as *const u32).read_unaligned();
			v41 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v34.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v42 = i4445c39fcefbe17c(cx, fp.wrapping_add(2560), v1, a0, v41, a4);
			v43 = i657c796f325f6613(cx, fp.wrapping_add(2560), v1, a0, v42);
			v44 = (!v43);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v51 = 2147483648u32;
			break 'b9;
		} else {
			v51 = 0u32;
			break 'b9;
		}
	}
	return ((v15 | v51));
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd8efa5c4fd78842(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v4: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(30208), v4);
	v51 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = if762121b01fc084b(cx, fp.wrapping_add(30208), v4, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id2ad57e00e046617(cx, fp.wrapping_add(30208), v4, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v4, v95);
			v97 = bic_r(v4, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 144);
				v101 = fla((fp as u64).wrapping_add(24576), 144);
				i6580aa4baa8f4352(cx, fp.wrapping_add(30208), v97, v48, v62, v65);
				v103 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v97, 144);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(44544), &v97, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v110 = icf4e1a1928d3c175(cx, fp.wrapping_add(30208), v97, v48, v109);
				v111 = i572424a6c4b87f35(cx, fp.wrapping_add(30208), v97, v100);
				v112 = (((fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				v113 = i8ced25d7046b9ee4(cx, fp.wrapping_add(30208), v97, v100, v112, v88);
				v115 = add_r(v111, mul_r(splat(4u32 as u32), v113));
				v117 = add64(splat64(v110 as u64), cat_w(v115, R([vdupq_n_u32(0); 1])));
				v118 = fla((fp as u64).wrapping_add(20012), 144);
				v119 = ld_u32(((fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
				stg_u32_o((0u64.wrapping_add((v110 as u64))) as *mut u8, v115, 1, v97, add_r(v119, v88));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd92125f0f61d235(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i47a5805765373f27(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rg_read`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2ba835ab42b78a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	'b3: {
		v3 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v25 = ceq_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v30 = lda_u32_o(add64(a0, cat_w(a2, R([vdupq_n_u32(0); 1]))), v27);
		v32 = orr_r(v25, cne_r(v30, splat(5u32 as u32)));
		v33 = v32;
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
			v41 = and_r(v40, splat(255u32 as u32));
			v42 = cge_r(v41, splat(2u32 as u32));
			v46 = bsl_r(v34, ceq_r(and_r(v42, cle_r(v41, splat(5u32 as u32))), R([vdupq_n_u32(0); 1])), v32);
			v49 = v46;
			break 'b3;
		} else {
			v49 = v32;
			break 'b3;
		}
	}
	'b8: {
		v50 = v49;
		v51 = and_r(v3, v50);
		v52 = bic_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = add_r(a2, splat(32u32 as u32));
			v56 = add_r(v55, splat(16u32 as u32));
			v59 = lda_u32_o(add64(a0, cat_w(v55, R([vdupq_n_u32(0); 1]))), v52);
			v60 = ceq_r(v59, splat(2u32 as u32));
			v61 = v60;
			v62 = and_r(v52, v61);
			v66 = lda_u32_o(add64(a0, cat_w(add_r(v55, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
			v69 = and_r(v60, ceq_r(and_r(v66, splat(255u32 as u32)), v24));
			v70 = and_r(v69, splat(1));
			v73 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 1]))), v52);
			v74 = ceq_r(v73, splat(2u32 as u32));
			v75 = v74;
			v76 = and_r(v52, v75);
			v80 = lda_u32_o(add64(a0, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
			v86 = ceq_r(v70, and_r(and_r(v74, ceq_r(and_r(v80, splat(255u32 as u32)), v24)), splat(1)));
			v87 = and_r(v52, v86);
			v88 = orr_r(v51, v87);
			v89 = bic_r(v52, v88);
			v90 = any(&v89);
			if v90 {
				v95 = v69;
				v96 = bic_r(v89, v95);
				v97 = bsl_r(v96, v56, v55);
				v98 = bsl_r(v96, v55, v56);
				v101 = lda_u32_o(add64(a0, cat_w(v98, R([vdupq_n_u32(0); 1]))), v89);
				v102 = ceq_r(v101, splat(4u32 as u32));
				v104 = orr_r(v102, ceq_r(v101, splat(5u32 as u32)));
				v105 = v104;
				v106 = bic_r(v89, v105);
				v107 = ceq_r(v101, splat(2u32 as u32));
				v108 = v107;
				v109 = and_r(v106, v108);
				v113 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v109);
				v117 = orr_r(v104, and_r(v107, cne_r(and_r(v113, splat(255u32 as u32)), v24)));
				v121 = lda_u32_o(add64(a0, cat_w(add_r(v97, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
				v123 = and_r(R([{ let r = 0usize; vshlq_u32(v121.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
				v124 = ceq_r(v117, R([vdupq_n_u32(0); 1]));
				v125 = v124;
				v126 = bic_r(v89, v125);
				v130 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v126);
				v133 = orr_r(v124, cge_r(v123, v130));
				v134 = and_r(v89, v133);
				v135 = orr_r(v88, v134);
				v136 = bic_r(v89, v135);
				v137 = any(&v136);
				if v137 {
					v146 = lda_u32_o(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v123)))), R([vdupq_n_u32(0); 1]))), v136);
					v147 = cne_r(v146, splat(1u32 as u32));
					v148 = v147;
					v149 = bic_r(v136, v148);
					v153 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v149);
					v158 = orr_r(v147, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v153.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v123.0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32)));
					v159 = and_r(v136, v158);
					v160 = orr_r(v135, v159);
					v161 = bic_r(v136, v160);
					v162 = any(&v161);
					if v162 {
						v165 = bic_r(v161, v95);
						(((a3 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v165, splat(1u32 as u32), splat(0u32 as u32)))[last(&v161)] as u32));
						(((a4 as u64)) as *mut u32).write_unaligned((words1(v123)[last(&v161)] as u32));
						v169 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v93 = v169;
						break 'b8;
					} else {
						v93 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v93 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			} else {
				v93 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v93 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v93;
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife4aa4a53b17c513(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife90936591a8442e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	'b5: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = (l64(a0)[first(&v0) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(8u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32_o(add64(v23, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v31 = add64(a0, splat64(52u64 as u64));
				v32 = lda_u32(v31, v0);
				v33 = ceq_r(v32, splat(4u32 as u32));
				v34 = v33;
				v35 = and_r(v0, v34);
				v37 = lda_u32(add64(a0, splat64(44u64 as u64)), v35);
				v40 = and_r(v33, ceq_r(v37, splat(1u32 as u32)));
				v41 = and_r(v0, v40);
				v42 = any(&v41);
				if v42 {
					v48 = ceq_r(v30, splat(1u32 as u32));
					v49 = v48;
					v50 = and_r(v41, v49);
					v51 = lda_u64(v22, v50);
					v57 = lda_u32_o(add64(v51, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v59 = lda_u32(add64(a0, splat64(48u64 as u64)), v50);
					v61 = and_r(v48, ceq_r(v57, v59));
					(v64, v65) = (v41, v61);
					break 'b6;
				} else {
					(v64, v65) = (v3, splat(if v13 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v66 = bic_r(v0, v64);
			v67 = lda_u32(v31, v66);
			v69 = ceq_r(v67, splat(4u32 as u32));
			v70 = and_r(v66, v69);
			v72 = bsl_r(v70, ceq_r(v30, splat(3u32 as u32)), v65);
			v73 = orr_r(v64, v70);
			v74 = bic_r(v66, v73);
			v76 = bsl_r(v74, ceq_r(v30, splat(0u32 as u32)), v72);
			v46 = v76;
			break 'b5;
		} else {
			v44 = ic8fe1f9b37e41453(cx, fp.wrapping_add(0), v0, v16, a1);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `k0_atom`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea3176cbfe4805a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v44: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla((fp as u64).wrapping_add(2048), 4);
		v44 = (fp as u64).wrapping_add(2048);
		v14 = ibba06ed09bf5444f(cx, fp.wrapping_add(3072), v0, a0, a6, v44, a7);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v18);
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = sx64(a4);
				v26 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
				i1fcf063c9e35e5e4(cx, fp.wrapping_add(3072), v18, a1, 1u32, v22, v23, v24, v25, a5, v26);
				v28 = id3611b78641c3289(cx, fp.wrapping_add(3072), v18, a0, a6, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = ibbc78270f611206b(cx, fp.wrapping_add(3072), v31, a0, a1, a2, a3, a4, v28, a7);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea5d7b764b906e2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `wv_hole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeaa71760f43fa7f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v29: u32;
	let mut v31: bool;
	let mut v33: u32;
	v1 = k;
	v9 = a0.wrapping_add(324u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v11 as u32), a1), splat(0u32 as u32))));
	if ((0u32 < v10)) {
		v18 = 0u32;
		'l3: loop {
			'b6: {
				v19 = 4u32.wrapping_mul(v18);
				v20 = add_r(v15, splat(v19 as u32));
				v22 = add64(splat64(a0 as u64), cat_w(v20, R([vdupq_n_u32(0); 1])));
				if ((v18 == 0u32)) {
					v29 = 4294967295u32;
					break 'b6;
				} else {
					v29 = 0u32;
					break 'b6;
				}
			}
			{ let i = words1(v20); stj_u32(v1, splat(v29 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v31 = any(&v1);
			if v31 {
				v33 = v18.wrapping_add(1u32);
				if v31 {
					if ((v33 < v10)) {
						v18 = v33;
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
		return ;
	}
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeb2060a6f9b1ea1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v70: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v76: R<1>;
	let mut v83: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, 0u32, splat(v11 as u32), v5);
			'l3: loop {
				'b7: {
					v34 = add64(a0, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v28)) as u64)) as u64));
					v35 = lda_u32(v34, v27);
					v37 = ne64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v38 = v37;
					v39 = and_r(v27, v38);
					v40 = any(&v39);
					if v40 {
						v45 = lda_u32(v34, v39);
						v48 = bsl_r(v39, eq64(cat_w(v45, R([vdupq_n_u32(0); 1])), a1), v37);
						v51 = v48;
						break 'b7;
					} else {
						v51 = v37;
						break 'b7;
					}
				}
				'b12: {
					v52 = v51;
					v53 = and_r(v27, v52);
					v54 = any(&v53);
					if v54 {
						'b13: {
							if ((v28 == 0u32)) {
								v70 = splat(5u32 as u32);
								break 'b13;
							} else {
								'b18: {
									v68 = (v28 == 2u32);
									if v68 {
										v78 = splat(if v68 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v76 = bsl_r(v53, splat(if ((v28 == 3u32)) { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }));
										v78 = v76;
										break 'b18;
									}
								}
								v79 = v78;
								v80 = bic_r(v53, v79);
								v81 = bsl_r(v80, splat(3u32 as u32), splat(4u32 as u32));
								v70 = v81;
								break 'b13;
							}
						}
						v72 = bsl_r(v53, ceq_r(v70, a2), v51);
						v59 = v72;
						break 'b12;
					} else {
						v59 = v51;
						break 'b12;
					}
				}
				'b21: {
					v60 = v59;
					v61 = and_r(v27, v60);
					v62 = bsl_r(v61, splat(v28 as u32), v29);
					v63 = orr_r(v30, v61);
					v64 = bic_r(v27, v63);
					v65 = any(&v64);
					if v65 {
						v83 = v28.wrapping_add(1u32);
						if v65 {
							if ((v83 < 7u32)) {
								(v27, v28, v29, v30) = (v64, v83, v62, v63);
								continue 'l3;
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
				v42 = bic_r(v1, v63);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v62);
				v25 = v43;
				break 'b4;
			}
		} else {
			v23 = i739bcc51bf7f2e50(cx, fp.wrapping_add(0), v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

