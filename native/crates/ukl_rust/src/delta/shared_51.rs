//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_source_count_inner`, called.
pub(super) unsafe extern "C" fn i9d8bcfd8b1651d76(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v117: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v160: u32;
	let mut v164: R<2>;
	let mut v166: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(25088), v11[0], v11[1]);
	v61 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v96 = (fp as u64).wrapping_add(19712);
			v97 = v72.wrapping_add(24u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v98);
			v101 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v102 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v101);
			v104 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v109 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v108);
			v110 = (fp as u64).wrapping_add(21504);
			i18dec6e21a19207b(cx, fp.wrapping_add(25088), v11[0], v11[1], v72, v99, v102, 8u32, v104, v106, v109);
			v112 = (fp as u64).wrapping_add(28672);
			core::ptr::copy((v112 as u64) as *const u8, (v96 as u64) as *mut u8, 56);
			v117 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v122 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v124 = cge_r(v117, splat(v122 as u32));
			v125 = and_r(v11, v124);
			v126 = bic_r(v11, v125);
			v127 = any(&v126);
			if v127 {
				v130 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v126[0], v126[1], v58, v130);
				v133 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v126[0], v126[1], v58, v133);
				v135 = v72.wrapping_add(20u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v126[0], v126[1], v58, v136);
				v138 = (((v75 as u64)) as *const u32).read_unaligned();
				v139 = { let c0: R<4> = splat64(v131 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(25088), v126[0], v126[1], c0[0], c0[1], c0[2], c0[3], v137, v134, v117[0], v117[1], v138, 1u32) };
				v141 = ceq_r(v139, splat(4294967295u32 as u32));
				v142 = and_r(v126, v141);
				v143 = orr_r(v125, v142);
				v144 = bic_r(v126, v143);
				v145 = any(&v144);
				if v145 {
					v149 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v150 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v144[0], v144[1], v58, v149);
					v152 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v153 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v144[0], v144[1], v58, v152);
					v154 = (((v135 as u64)) as *const u32).read_unaligned();
					v155 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v144[0], v144[1], v58, v154);
					v156 = (((v97 as u64)) as *const u32).read_unaligned();
					v157 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v144[0], v144[1], v58, v156);
					v158 = { let c0: R<4> = splat64(v58 as u64); let c1: R<4> = splat64(v150 as u64); i16a168211ea1f9f5(cx, fp.wrapping_add(25088), v144[0], v144[1], c0[0], c0[1], c0[2], c0[3], v131, c1[0], c1[1], c1[2], c1[3], v153, v155, v157, v96, v134, v117[0], v117[1], v139[0], v139[1], 1u32) };
					v160 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v117), splat(3u32 as u32))));
					v166 = add64(splat64(v134 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v164, 1, v144, orr_r(splat(268435456u32 as u32), v158));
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

/// `ic_get`, called.
pub(super) unsafe extern "C" fn i9d95321c1ed2d317(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v17: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v123: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: R<4>;
	let mut v253: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: u64;
	let mut v293: R<4>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<4>;
	let mut v305: R<4>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v326: R<4>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<4>;
	let mut v338: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v373: R<4>;
	let mut v377: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v385: R<4>;
	let mut v387: R<4>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: u64;
	let mut v413: R<4>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v421: R<4>;
	let mut v425: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v446: R<4>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v454: R<4>;
	let mut v458: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v469: R<4>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = if2266261b7333192(cx, fp.wrapping_add(4096), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3]);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<2, 4>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<2, 4>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64_o(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 2]))), v55);
						v85 = lda_u64_o(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
						v87 = shrv64(v81, and_r(lo::<2, 4>(cat_w(v77, R([vdupq_n_u32(0); 2]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 2]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v175 = i7093bf105616a5fd(cx, fp.wrapping_add(4096), v169[0], v169[1], a0[0], a0[1], a0[2], a0[3], v174[0], v174[1]);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = if2266261b7333192(cx, fp.wrapping_add(4096), v125[0], v125[1], a0[0], a0[1], a0[2], a0[3]);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 2]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<2, 4>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<2, 4>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64_o(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 2]))), v125);
								v152 = lda_u64_o(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v154 = shrv64(v148, and_r(lo::<2, 4>(cat_w(v144, R([vdupq_n_u32(0); 2]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 2]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = if2266261b7333192(cx, fp.wrapping_add(4096), v193[0], v193[1], a0[0], a0[1], a0[2], a0[3]);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 2]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 2]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<2, 4>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<2, 4>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64_o(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 2]))), v193);
										v226 = lda_u64_o(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
										v228 = shrv64(v222, and_r(lo::<2, 4>(cat_w(v218, R([vdupq_n_u32(0); 2]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 2]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v244 = mul64(v241, cat_w((lo::<2, 4>(v240)), R([vdupq_n_u32(0); 2])));
								v245 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v249 = shl64(mul64(v245, sar64(v240, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v253 = add64(v42, add64(v249, shr64(v244, (16u64 as u32) % 64)));
								v255 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v256 = add64(v253, v255);
								v259 = bsl_w(v187, add64(v256, v238), v116);
								v260 = orr_r(v115, v187);
								(v197, v198) = (v260, v259);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v263 = ceq_r(v36, splat(4u32 as u32));
								v264 = and_r(v199, v263);
								v265 = any(&v264);
								if v265 {
									v268 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v264[0], v264[1], a0[0], a0[1], a0[2], a0[3]);
									v269 = v268;
									v270 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) };
									v272 = lda_u32(add64(a0, splat64(16u64 as u64)), v264);
									v273 = cat_w(v272, R([vdupq_n_u32(0); 2]));
									v274 = cat_w(v38, R([vdupq_n_u32(0); 2]));
									v279 = mul64(add64(shr64(add64(mul64(v273, v274), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v280 = v269;
									v281 = cat_w(v270, R([vdupq_n_u32(0); 2]));
									v282 = mul64(v281, v274);
									v284 = ceq_r(v38, splat(0u32 as u32));
									v285 = bic_r(v264, v284);
									v287 = cge_r(v38, splat(64u32 as u32));
									v288 = bic_r(v285, v287);
									v289 = (!0u64);
									v293 = bsl_w(v285, bsl_w(v288, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v274), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v295 = lo::<2, 4>(shr64(v282, (6u64 as u32) % 64));
									v297 = lo::<2, 4>(and_r(v282, splat64(63u64 as u64)));
									v298 = mul_r(splat(8u32 as u32), v295);
									v301 = lda_u64_o(add64(v280, cat_w(v298, R([vdupq_n_u32(0); 2]))), v264);
									v305 = lda_u64_o(add64(v280, cat_w(add_r(v298, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
									v307 = shrv64(v301, and_r(lo::<2, 4>(cat_w(v297, R([vdupq_n_u32(0); 2]))), splat(63)));
									v308 = shl64(v305, (1u64 as u32) % 64);
									v313 = and_r(orr_r(v307, shlv64(v308, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v297), R([vdupq_n_u32(0); 2]))), splat(63)))), v293);
									v314 = cat_w(v40, R([vdupq_n_u32(0); 2]));
									v316 = add64(v279, mul64(v281, v314));
									v318 = ceq_r(v40, splat(0u32 as u32));
									v319 = bic_r(v264, v318);
									v321 = cge_r(v40, splat(64u32 as u32));
									v322 = bic_r(v319, v321);
									v326 = bsl_w(v319, bsl_w(v322, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v314), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v328 = lo::<2, 4>(shr64(v316, (6u64 as u32) % 64));
									v330 = lo::<2, 4>(and_r(v316, splat64(63u64 as u64)));
									v331 = mul_r(splat(8u32 as u32), v328);
									v334 = lda_u64_o(add64(v280, cat_w(v331, R([vdupq_n_u32(0); 2]))), v264);
									v338 = lda_u64_o(add64(v280, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
									v340 = shrv64(v334, and_r(lo::<2, 4>(cat_w(v330, R([vdupq_n_u32(0); 2]))), splat(63)));
									v341 = shl64(v338, (1u64 as u32) % 64);
									v346 = and_r(orr_r(v340, shlv64(v341, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v330), R([vdupq_n_u32(0); 2]))), splat(63)))), v326);
									v348 = lo::<2, 4>(and_r(v346, splat64(127u64 as u64)));
									v349 = if2266261b7333192(cx, fp.wrapping_add(4096), v264[0], v264[1], a0[0], a0[1], a0[2], a0[3]);
									v350 = shr64(v346, (7u64 as u32) % 64);
									v352 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
									v353 = cat_w(v348, R([vdupq_n_u32(0); 2]));
									v355 = add64(v350, mul64(v352, v353));
									v357 = ceq_r(v348, splat(0u32 as u32));
									v358 = bic_r(v264, v357);
									v360 = cge_r(v348, splat(64u32 as u32));
									v361 = bic_r(v358, v360);
									v365 = bsl_w(v358, bsl_w(v361, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v353), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v367 = lo::<2, 4>(shr64(v355, (6u64 as u32) % 64));
									v369 = lo::<2, 4>(and_r(v355, splat64(63u64 as u64)));
									v370 = mul_r(splat(8u32 as u32), v367);
									v373 = lda_u64_o(add64(v349, cat_w(v370, R([vdupq_n_u32(0); 2]))), v264);
									v377 = lda_u64_o(add64(v349, cat_w(add_r(v370, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
									v379 = shrv64(v373, and_r(lo::<2, 4>(cat_w(v369, R([vdupq_n_u32(0); 2]))), splat(63)));
									v380 = shl64(v377, (1u64 as u32) % 64);
									v385 = and_r(orr_r(v379, shlv64(v380, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v369), R([vdupq_n_u32(0); 2]))), splat(63)))), v365);
									v387 = add64(v42, v313);
									v390 = bsl_w(v264, add64(v387, v385), v198);
									v391 = orr_r(v197, v264);
									(v394, v395) = (v391, v390);
									break 'b32;
								} else {
									(v394, v395) = (v197, v198);
									break 'b32;
								}
							}
							v396 = bic_r(v199, v394);
							v397 = any(&v396);
							if v397 {
								v399 = if2266261b7333192(cx, fp.wrapping_add(4096), v396[0], v396[1], a0[0], a0[1], a0[2], a0[3]);
								v400 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v401 = cat_w(v40, R([vdupq_n_u32(0); 2]));
								v402 = mul64(v400, v401);
								v404 = ceq_r(v40, splat(0u32 as u32));
								v405 = bic_r(v396, v404);
								v407 = cge_r(v40, splat(64u32 as u32));
								v408 = bic_r(v405, v407);
								v409 = (!0u64);
								v413 = bsl_w(v405, bsl_w(v408, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v401), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v415 = lo::<2, 4>(shr64(v402, (6u64 as u32) % 64));
								v417 = lo::<2, 4>(and_r(v402, splat64(63u64 as u64)));
								v418 = mul_r(splat(8u32 as u32), v415);
								v421 = lda_u64_o(add64(v399, cat_w(v418, R([vdupq_n_u32(0); 2]))), v396);
								v425 = lda_u64_o(add64(v399, cat_w(add_r(v418, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v396);
								v427 = shrv64(v421, and_r(lo::<2, 4>(cat_w(v417, R([vdupq_n_u32(0); 2]))), splat(63)));
								v428 = shl64(v425, (1u64 as u32) % 64);
								v433 = and_r(orr_r(v427, shlv64(v428, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v417), R([vdupq_n_u32(0); 2]))), splat(63)))), v413);
								v434 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v396[0], v396[1], a0[0], a0[1], a0[2], a0[3]);
								v435 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v436 = mul64(v433, v435);
								v438 = ceq_r(v38, splat(0u32 as u32));
								v439 = bic_r(v396, v438);
								v441 = cge_r(v38, splat(64u32 as u32));
								v442 = bic_r(v439, v441);
								v446 = bsl_w(v439, bsl_w(v442, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v435), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v448 = lo::<2, 4>(shr64(v436, (6u64 as u32) % 64));
								v450 = lo::<2, 4>(and_r(v436, splat64(63u64 as u64)));
								v451 = mul_r(splat(8u32 as u32), v448);
								v454 = lda_u64_o(add64(v434, cat_w(v451, R([vdupq_n_u32(0); 2]))), v396);
								v458 = lda_u64_o(add64(v434, cat_w(add_r(v451, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v396);
								v460 = shrv64(v454, and_r(lo::<2, 4>(cat_w(v450, R([vdupq_n_u32(0); 2]))), splat(63)));
								v461 = shl64(v458, (1u64 as u32) % 64);
								v469 = bsl_w(v396, add64(v42, and_r(orr_r(v460, shlv64(v461, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v450), R([vdupq_n_u32(0); 2]))), splat(63)))), v446)), v395);
								v51 = v469;
								break 'b5;
							} else {
								v51 = v395;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = i7780d2e64be53af2(cx, fp.wrapping_add(0), v17[0], v17[1], v29, a1[0], a1[1]);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `state_owner`, called.
pub(super) unsafe extern "C" fn i9db7bd0837086154(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v40: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v9);
			'l3: loop {
				'b9: {
					v15 = (fp as u64).wrapping_add(8960);
					i31b3a3c2fac97994(cx, fp.wrapping_add(12288), v0[0], v0[1], a0, v12);
					v17 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v20 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v22 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v24 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v20)) {
						'b10: {
							if ((a2 < v22)) {
								v39 = v12;
								break 'b10;
							} else {
								v39 = 4294967295u32;
								break 'b10;
							}
						}
						v40 = orr_r(v13, v0);
						(v42, v43, v44) = (v40, v12, v39);
						break 'b9;
					} else {
						(v42, v43, v44) = (v13, v24, v14);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v42);
				v46 = any(&v45);
				if v46 {
					if ((v43 != 4294967295u32)) {
						(v12, v13, v14) = (v43, v42, v44);
						continue 'l3;
					} else {
						(v27, v28) = (v42, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v42, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v9);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn i9de714c5cdc11f9d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	v2 = k;
	v29 = fla((fp as u64).wrapping_add(5888), 368);
	cpy(at((fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v2, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), at((fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 368), &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `delta_key_col`, called.
pub(super) unsafe extern "C" fn i9eaada7e1fd6d192(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: bool;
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
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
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
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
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
										(v36, v37, v38) = (v72, v67, v68);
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
						(v47, v48) = (v13, v17);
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

/// `wv_present`, called.
pub(super) unsafe extern "C" fn i9f2beff7a6b643e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v3: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v166: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i3f03a77e86a38d73(cx, fp.wrapping_add(14848), v3[0], v3[1], a0, a1, a3[0], a3[1], a5[0], a5[1], a6[0], a6[1], v48[0], v48[1]);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = i240a8994d96db784(cx, fp.wrapping_add(14848), v98[0], v98[1], a0, a1, a3[0], a3[1], a5[0], a5[1], a6[0], a6[1], v83);
							stj_u64(v98, v106, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
								continue 'l16;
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
				v86 = fla((fp as u64).wrapping_add(9728), 128);
				v87 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a2 as u64); i8e53a3ae63075eb5(cx, fp.wrapping_add(14848), v64[0], v64[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], a4[0], a4[1], v86[0], v86[1], v86[2], v86[3], v48[0], v48[1]) };
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 2])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = ldg_u32_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v176, v179), 4);
										v184 = if29bf7ac1a461212(cx, fp.wrapping_add(23040), v176[0], v176[1], a0, v183[0], v183[1]);
										v186 = lda_u64_o(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32_o(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 2])))), v176);
										v194 = bsl_r(v176, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn i9f5028923452c466(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v46[0], v46[1], v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i01cb46412d3f191d(cx, fp.wrapping_add(0), v1[0], v1[1], v10, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `consolidate_seal_inner`, called.
pub(super) unsafe extern "C" fn i9f6cde6fd5c57aea(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v9: R<2>;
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
	let mut v82: u64;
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
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v181: u64;
	let mut v183: u32;
	let mut v187: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(38912), v9[0], v9[1]);
	v59 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v9[0], v9[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v9[0], v9[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = v81.wrapping_add(360u64);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v9, v103);
			v105 = bic_r(v9, v104);
			v106 = any(&v105);
			if v106 {
				v109 = cne_r(v96, splat(0u32 as u32));
				v110 = and_r(v105, v109);
				v111 = orr_r(v104, v110);
				v112 = bic_r(v105, v111);
				v113 = any(&v112);
				if v113 {
					'b14: {
						v116 = (fp as u64).wrapping_add(19968);
						v117 = (fp as u64).wrapping_add(26880);
						i5aa7c7ab235f9096(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v70, v73, true);
						v119 = (fp as u64).wrapping_add(58880);
						core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
						core::ptr::copy((v119 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
						v123 = (((v117.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
						v125 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v126 = (fp as u64).wrapping_add(33792);
						v127 = v70.wrapping_add(4u64);
						v128 = (((v127 as u64)) as *const u32).read_unaligned();
						v129 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v128);
						v130 = (fp as u64).wrapping_add(35840);
						i9bfe04c43c9cc5c3(cx, fp.wrapping_add(38912), v112[0], v112[1], v129, v125);
						v132 = (fp as u64).wrapping_add(41984);
						core::ptr::copy((v132 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
						core::ptr::copy((v132 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
						v136 = (((v130.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v137 = (((v127 as u64)) as *const u32).read_unaligned();
						v138 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v137);
						v140 = (((v123.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
						if ((v140 != 0u32)) {
							v144 = (fp as u64).wrapping_add(38912);
							core::ptr::copy((v126 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
							v146 = (((v144 as u64)) as *const u64).read_unaligned();
							{ let mut b = bits(&v112); if b != 0 { let a = [(v146.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						v151 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v153 = (((v151 as u64)) as *const u64).read_unaligned();
						v155 = (((v153.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v155 != 0u32)))) {
							ia853a0fc71a19f67(cx, fp.wrapping_add(38912), v112[0], v112[1], v116, v138);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					'b20: {
						v163 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v164 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v163);
						ie39a41e6e68bf8b8(cx, fp.wrapping_add(38912), v112[0], v112[1], v116, v126, v138, v164);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v167 = (((v151 as u64)) as *const u64).read_unaligned();
						v169 = (((v167.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v169 != 0u32)))) {
							v173 = v81.wrapping_add(372u64);
							v175 = (((v138.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v173 as u64)) as *mut u32).write_unaligned(((v175 as u32)));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
					v181 = (((v151 as u64)) as *const u64).read_unaligned();
					v183 = (((v181.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v183 != 0u32)) {
						v187 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v82 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v187)));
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
	}
}

/// `merge_passes_items_n`, called.
pub(super) unsafe extern "C" fn i9f838de57de6e581(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(26112), v2[0], v2[1], v18, v15);
		v21 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `ow_hash`, called.
pub(super) unsafe extern "C" fn i9f9db2e69d6c021b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v13: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v15: R<4>;
	let mut v23: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v18 = clt_r(splat(v11 as u32), a3);
				v19 = and_r(v10, v18);
				v20 = any(&v19);
				if v20 {
					v23 = lda_u64(a0, v19);
					v27 = lda_u32(add64(a2, splat64((((v11 as u64)).wrapping_mul(4u64)) as u64)), v19);
					v28 = i3f4f8988b42066d0(cx, fp.wrapping_add(9728), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v27[0], v27[1]);
					v30 = i6a4c51a5461a99c6(cx, fp.wrapping_add(9728), v19[0], v19[1], v23[0], v23[1], v23[2], v23[3], 0u32, v12[0], v12[1], v12[2], v12[3], v28[0], v28[1], v28[2], v28[3]);
					v31 = bsl_w(v19, v30, v12);
					if v20 {
						v34 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v19, v34, v31);
						continue 'l1;
					} else {
						v15 = v31;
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

/// `wv_compare`, called.
pub(super) unsafe extern "C" fn i9fbec71eb13966a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

