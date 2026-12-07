//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf15cc75c16cfad2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: R<1>;
	let mut v159: u32;
	let mut v163: R<1>;
	let mut v165: R<2>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(25088), v11);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v11, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v11, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v11, v104);
			v106 = bic_r(v11, v105);
			v107 = any(&v106);
			if v107 {
				v110 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v111 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v106, v57, v110);
				v113 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v114 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v106, v57, v113);
				v115 = v71.wrapping_add(20u64);
				v116 = (((v115 as u64)) as *const u32).read_unaligned();
				v117 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v106, v57, v116);
				v118 = (((v74 as u64)) as *const u32).read_unaligned();
				v119 = i7c474adf47cf33d5(cx, fp.wrapping_add(25088), v106, splat64(v111 as u64), v117, splat64(v114 as u64), v97, v118, 3u32);
				v121 = ceq_r(v119, splat(4294967295u32 as u32));
				v122 = and_r(v106, v121);
				v123 = orr_r(v105, v122);
				v124 = bic_r(v106, v123);
				v125 = any(&v124);
				if v125 {
					v128 = (fp as u64).wrapping_add(20736);
					v129 = v71.wrapping_add(24u64);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v131 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v130);
					v133 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v134 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v133);
					v136 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v138 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v140 = (((v71.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v141 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v140);
					v142 = (fp as u64).wrapping_add(22528);
					i6ae44a80434143d0(cx, fp.wrapping_add(25088), v124, v71, v131, v134, 8u32, v136, v138, v141);
					v144 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 56);
					core::ptr::copy((v142 as u64) as *const u8, (v128 as u64) as *mut u8, 56);
					v148 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v149 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v148);
					v151 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v152 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v151);
					v153 = (((v115 as u64)) as *const u32).read_unaligned();
					v154 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v153);
					v155 = (((v129 as u64)) as *const u32).read_unaligned();
					v156 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v155);
					v157 = i105c2b2669114a73(cx, fp.wrapping_add(25088), v124, v57, v111, v149, v152, v154, v156, v128, v114, v97, v119, 3u32);
					v159 = (((v114.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v97), splat(3u32 as u32))));
					v165 = add64(splat64(v114 as u64), cat_w(v163, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v114 as u64))) as *mut u8, v163, 1, v124, orr_r(splat(805306368u32 as u32), v157));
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

/// `wv_xbound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf5baf051f3d6806(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v67: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v161: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v291: R<2>;
	let mut v295: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v333: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v351: bool;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: u64;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v379: R<2>;
	let mut v383: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v396: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: u64;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v398: R<1>;
	let mut v416: R<2>;
	let mut v420: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32_o(add64(v28, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v33 = idebbd5fad8a1e61e(cx, fp.wrapping_add(35840), v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v38 = lda_u32_o(add64(v34, v36), v1);
		v40 = and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(208u64 as u64));
						v58 = i06eb4fff08c6e271(cx, fp.wrapping_add(35840), v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((fp as u64).wrapping_add(35840), 56);
							cpy(at((fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((fp as u64).wrapping_add(35848), 56);
							v72 = ld_u64(((fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v77 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 1]))), v61);
							v78 = ie436c6abc990230f(cx, fp.wrapping_add(35840), v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((fp as u64).wrapping_add(35840), 56);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((fp as u64).wrapping_add(35880), 56);
						v96 = ld_u32(((fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((fp as u64).wrapping_add(35884), 56);
						v101 = ld_u32(((fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
						v117 = lda_u32_o(add64(v113, splat64(324u64 as u64)), v50);
						v124 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v117, v115), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
						v126 = i9a4f1d9cdef57dc8(cx, fp.wrapping_add(35840), v50, a0, v33, v40, v124);
						v127 = lda_u64(v25, v50);
						v129 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(35840), v50, v127, add64(a0, splat64(208u64 as u64)), v33);
						v131 = cne_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v50, v131);
						v133 = bic_r(v50, v131);
						v134 = any(&v132);
						if v134 {
							v142 = id5c86a1f5ac6c4a1(cx, fp.wrapping_add(35840), v132, a0, a1, v129);
							v145 = v142;
							break 'b17;
						} else {
							v145 = splat(v12 as u32);
							break 'b17;
						}
					}
					v146 = bsl_r(v133, splat(0u32 as u32), v145);
					v148 = ceq_r(v126, splat(4294967295u32 as u32));
					v149 = and_r(v50, v148);
					v150 = bsl_r(v149, v146, v65);
					v151 = orr_r(v66, v149);
					v152 = bic_r(v50, v151);
					v153 = any(&v152);
					if v153 {
						'b29: {
							v155 = ceq_r(v40, splat(4u32 as u32));
							v156 = v155;
							v157 = and_r(v152, v156);
							v158 = any(&v157);
							if v158 {
								v161 = lda_u64(v25, v157);
								v168 = lda_u32_o(add64(v161, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v157);
								v170 = bsl_r(v157, ceq_r(v168, splat(4294967295u32 as u32)), v155);
								v173 = v170;
								break 'b29;
							} else {
								v173 = v155;
								break 'b29;
							}
						}
						v174 = v173;
						v175 = and_r(v152, v174);
						v176 = bsl_r(v175, splat(0u32 as u32), v150);
						v177 = orr_r(v151, v175);
						v178 = bic_r(v152, v177);
						v179 = any(&v178);
						if v179 {
							'b44: {
								v181 = fla((fp as u64).wrapping_add(10752), 368);
								v182 = fla((fp as u64).wrapping_add(22528), 368);
								v183 = (l64(a0)[first(&v178) & 7] as u64);
								v185 = eq64(a0, splat64(v183 as u64));
								v186 = bic_r(v178, v185);
								v187 = any(&v186);
								if v187 {
									iaa0e3fae12a3ea09(cx, fp.wrapping_add(35840), v178, a0, a1, v33, v126);
									v191 = fla((fp as u64).wrapping_add(70656), 368);
									cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								} else {
									i8bf5729ad6bca7ad(cx, fp.wrapping_add(35840), v178, v183, a1, v33, v126);
									v195 = fla((fp as u64).wrapping_add(70656), 368);
									cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								}
							}
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22528), &v178, 368);
							i947a7349a76e4057(cx, fp.wrapping_add(35840), v178, a0, v181, v33, v129);
							v200 = i139cf5ca0c53607f(cx, fp.wrapping_add(35840), v178, v181);
							v202 = bsl_r(v178, add_r(v200, v146), v176);
							v203 = orr_r(v177, v178);
							(v137, v138) = (v203, v202);
							break 'b16;
						} else {
							(v137, v138) = (v177, v176);
							break 'b16;
						}
					} else {
						(v137, v138) = (v151, v150);
						break 'b16;
					}
				} else {
					(v137, v138) = (v66, v65);
					break 'b16;
				}
			}
			v139 = bic_r(v44, v137);
			v140 = any(&v139);
			if v140 {
				'b28: {
					v205 = lda_u64(v25, v139);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32_o(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v139);
					v213 = lda_u64(v25, v139);
					v219 = lda_u32_o(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v139);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v139, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((fp as u64).wrapping_add(41728), 80);
							v227 = (l64(a0)[first(&v222) & 7] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								i9c9cf7b41b73505c(cx, fp.wrapping_add(45056), v222, a0, v212);
								v255 = fla((fp as u64).wrapping_add(53760), 80);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							} else {
								i9cb7ffde911b880e(cx, fp.wrapping_add(45056), v222, v227, v212);
								v259 = fla((fp as u64).wrapping_add(53760), 80);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							}
						}
						v263 = ld_u32(((fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v264 = bsl_r(v222, v263, splat(0u32 as u32));
						v234 = v264;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v139);
					v237 = lda_u32_o(add64(v235, v36), v139);
					v241 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v139, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = i2b1da9264463a641(cx, fp.wrapping_add(35840), v139, a0);
					v245 = add64(a0, splat64(208u64 as u64));
					v246 = i5b2ef0797ec2862e(cx, fp.wrapping_add(35840), v139, v245, v243, v244);
					v248 = i5b2ef0797ec2862e(cx, fp.wrapping_add(35840), v139, v245, sub_r(R([vdupq_n_u32(0); 1]), v243), v244);
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v139, v250);
					v252 = any(&v251);
					if v252 {
						v268 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
						v269 = and_r(v251, v268);
						v270 = bsl_r(v269, splat(0u32 as u32), v138);
						v271 = orr_r(v137, v269);
						v272 = bic_r(v251, v271);
						v273 = any(&v272);
						if v273 {
							'b45: {
								v281 = fla((fp as u64).wrapping_add(11776), 368);
								v282 = fla((fp as u64).wrapping_add(23552), 368);
								v283 = (l64(a0)[first(&v272) & 7] as u64);
								v285 = eq64(a0, splat64(v283 as u64));
								v286 = bic_r(v272, v285);
								v287 = any(&v286);
								if v287 {
									i12b1d164e3362e19(cx, fp.wrapping_add(35840), v272, a0, v212);
									v291 = fla((fp as u64).wrapping_add(53760), 368);
									cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								} else {
									i2038aa69780055a3(cx, fp.wrapping_add(35840), v272, v283, v212);
									v295 = fla((fp as u64).wrapping_add(53760), 368);
									cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								}
							}
							cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v272, 368);
							v299 = i139cf5ca0c53607f(cx, fp.wrapping_add(35840), v272, v281);
							v300 = bsl_r(v272, v299, v270);
							v301 = orr_r(v271, v272);
							(v276, v277) = (v301, v300);
							break 'b37;
						} else {
							(v276, v277) = (v271, v270);
							break 'b37;
						}
					} else {
						(v276, v277) = (v137, v138);
						break 'b37;
					}
				}
				v278 = bic_r(v139, v276);
				v279 = any(&v278);
				if v279 {
					'b50: {
						v303 = v246;
						v304 = and_r(v278, v303);
						v305 = bic_r(v278, v303);
						v306 = any(&v304);
						if v306 {
							'b53: {
								v309 = bic_r(v304, v250);
								v310 = any(&v309);
								if v310 {
									'b56: {
										v324 = fla((fp as u64).wrapping_add(41728), 80);
										v325 = (l64(a0)[first(&v309) & 7] as u64);
										v327 = eq64(a0, splat64(v325 as u64));
										v328 = bic_r(v309, v327);
										v329 = any(&v328);
										if v329 {
											i9c9cf7b41b73505c(cx, fp.wrapping_add(45056), v309, a0, v219);
											v336 = fla((fp as u64).wrapping_add(53760), 80);
											cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										} else {
											i9cb7ffde911b880e(cx, fp.wrapping_add(45056), v309, v325, v219);
											v340 = fla((fp as u64).wrapping_add(53760), 80);
											cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										}
									}
									v344 = ld_u32(((fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v345 = bsl_r(v309, v344, splat(0u32 as u32));
									v332 = v345;
									break 'b53;
								} else {
									v332 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v333 = sub_r(v332, v234);
							v313 = v333;
							break 'b50;
						} else {
							v313 = splat(v12 as u32);
							break 'b50;
						}
					}
					v314 = bsl_r(v305, splat(0u32 as u32), v313);
					v317 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
					v318 = and_r(v278, v317);
					v319 = bsl_r(v318, v314, v277);
					v320 = orr_r(v276, v318);
					v321 = bic_r(v278, v320);
					v322 = any(&v321);
					if v322 {
						(v349, v350) = (v321, v219);
						'l57: loop {
							'b62: {
								v351 = any(&v349);
								if v351 {
									v362 = cne_r(v350, splat(4294967295u32 as u32));
									v365 = and_r(v362, cne_r(v350, v212));
									v366 = and_r(v349, v365);
									v367 = any(&v366);
									if v367 {
										'b67: {
											v370 = fla((fp as u64).wrapping_add(12288), 80);
											v371 = (l64(a0)[first(&v366) & 7] as u64);
											v373 = eq64(a0, splat64(v371 as u64));
											v374 = bic_r(v366, v373);
											v375 = any(&v374);
											if v375 {
												i9c9cf7b41b73505c(cx, fp.wrapping_add(35840), v366, a0, v350);
												v379 = fla((fp as u64).wrapping_add(44544), 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											} else {
												i9cb7ffde911b880e(cx, fp.wrapping_add(35840), v366, v371, v350);
												v383 = fla((fp as u64).wrapping_add(44544), 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											}
										}
										v387 = ld_u32(((fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v388 = bsl_r(v366, v387, v350);
										v389 = bic_r(v366, v320);
										(v349, v350) = (v389, v388);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v354 = cne_r(v350, v212);
							v355 = and_r(v321, v354);
							v357 = bsl_r(v355, add_r(v314, v234), v319);
							v358 = orr_r(v320, v355);
							v359 = bic_r(v321, v358);
							v360 = any(&v359);
							if v360 {
								(v393, v394, v395) = (v359, v219, v314);
								'l68: loop {
									'b73: {
										v396 = any(&v393);
										if v396 {
											v401 = cne_r(v394, v212);
											v402 = and_r(v393, v401);
											v403 = any(&v402);
											if v403 {
												'b76: {
													v406 = fla((fp as u64).wrapping_add(12288), 80);
													v407 = fla((fp as u64).wrapping_add(14848), 80);
													v408 = (l64(a0)[first(&v402) & 7] as u64);
													v410 = eq64(a0, splat64(v408 as u64));
													v411 = bic_r(v402, v410);
													v412 = any(&v411);
													if v412 {
														i9c9cf7b41b73505c(cx, fp.wrapping_add(35840), v402, a0, v394);
														v416 = fla((fp as u64).wrapping_add(44544), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													} else {
														i9cb7ffde911b880e(cx, fp.wrapping_add(35840), v402, v408, v394);
														v420 = fla((fp as u64).wrapping_add(44544), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													}
												}
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(14848), &v402, 80);
												v425 = ld_u32(((fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v426 = i13888049e247ea3d(cx, fp.wrapping_add(35840), v402, v406);
												v428 = bsl_r(v402, add_r(v395, v426), v395);
												v429 = bsl_r(v402, v425, v394);
												v430 = bic_r(v402, v358);
												(v393, v394, v395) = (v430, v429, v428);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v398 = bsl_r(v359, v395, v357);
									v54 = v398;
									break 'b5;
								}
							} else {
								v54 = v357;
								break 'b5;
							}
						}
					} else {
						v54 = v319;
						break 'b5;
					}
				} else {
					v54 = v277;
					break 'b5;
				}
			} else {
				v54 = v138;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf65dcbd64ad9abe(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = id8df326d953993b2(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i1bcb16b22f3a2057(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfa99c068b0933e7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v13: R<1>;
	let mut v57: bool;
	let mut v58: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<1>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v145: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v212: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v219: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v226: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v233: u32;
	let mut v236: u32;
	let mut v240: u64;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v146: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: u64;
	let mut v263: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v650: u64;
	let mut v651: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v343: u32;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v347: R<1>;
	let mut v364: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v409: R<1>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v442: u32;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v465: u32;
	let mut v466: u32;
	let mut v469: i32;
	let mut v470: u64;
	let mut v473: i32;
	let mut v477: u32;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v504: bool;
	let mut v490: R<1>;
	let mut v492: u32;
	let mut v493: R<2>;
	let mut v495: u32;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v401: u32;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v506: R<1>;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v569: R<1>;
	let mut v570: u32;
	let mut v571: R<1>;
	let mut v508: u32;
	let mut v509: u32;
	let mut v510: u32;
	let mut v512: i32;
	let mut v513: u64;
	let mut v516: i32;
	let mut v518: i32;
	let mut v519: u32;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v532: u32;
	let mut v533: u32;
	let mut v535: i32;
	let mut v536: u64;
	let mut v539: i32;
	let mut v541: i32;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v550: u32;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v572: bool;
	let mut v606: R<2>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: bool;
	let mut v616: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: u32;
	let mut v625: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v635: R<1>;
	let mut v581: R<1>;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v585: u32;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v643: R<1>;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v591: u32;
	v13 = k;
	v57 = false;
	v58 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(46592), v13);
	v83 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = i1589d6829c219f01(cx, fp.wrapping_add(46592), v13, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i31c96e1c255d59d3(cx, fp.wrapping_add(46592), v13, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v108 = ceq_r(a30, splat(0u32 as u32));
			v109 = and_r(v13, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words1(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v149 = fla((fp as u64).wrapping_add(20992), 176);
			v150 = fla((fp as u64).wrapping_add(26624), 176);
			i72db0cbdd0697554(cx, fp.wrapping_add(46592), v13, v80, v94, v97);
			v152 = fla((fp as u64).wrapping_add(59392), 176);
			cpyb((fp as u64).wrapping_add(26624), (fp as u64).wrapping_add(59392), &v13, 176);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26624), &v13, 176);
			v155 = (fp as u64).wrapping_add(32256);
			v157 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v158 = i66e97e4abdc83e73(cx, fp.wrapping_add(46592), v13, v80, v157);
			v159 = (fp as u64).wrapping_add(46848);
			core::ptr::write_bytes((v159 as u64) as *mut u8, 0, 16);
			(((v159 as u64)) as *mut u64).write_unaligned(v158);
			v162 = (fp as u64).wrapping_add(46856);
			v164 = (((v158.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v162 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (fp as u64).wrapping_add(47616);
			core::ptr::copy((v159 as u64) as *const u8, (v166 as u64) as *mut u8, 16);
			v168 = (fp as u64).wrapping_add(32768);
			core::ptr::copy((v166 as u64) as *const u8, (v168 as u64) as *mut u8, 16);
			core::ptr::copy((v168 as u64) as *const u8, (v155 as u64) as *mut u8, 16);
			v172 = (((v168.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v175 = i66e97e4abdc83e73(cx, fp.wrapping_add(46592), v13, v80, v174);
			v177 = (((v94.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v178 = i66e97e4abdc83e73(cx, fp.wrapping_add(46592), v13, v80, v177);
			v179 = fla((fp as u64).wrapping_add(21016), 176);
			v180 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = lda_u32_o(add64(v180, splat64(332u64 as u64)), v13);
			v185 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v186 = fla((fp as u64).wrapping_add(34304), 24);
			v187 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v188 = sub_r(v182, splat(1u32 as u32));
			v189 = fla((fp as u64).wrapping_add(35072), 24);
			v190 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 176)) as *const u64).read_unaligned();
			i33c69f8ef30b607c(cx, fp.wrapping_add(46592), v13, v190, v188);
			v192 = fla((fp as u64).wrapping_add(49152), 24);
			cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(49152), &v13, 24);
			cpyb((fp as u64).wrapping_add(34304), (fp as u64).wrapping_add(35072), &v13, 24);
			v195 = i9e4cf7b9e9a3c6b6(cx, fp.wrapping_add(46592), v13, v186);
			v196 = i2200002c97e1df66(cx, fp.wrapping_add(46592), v13, splat64(v155 as u64), v186, v195);
			v198 = ceq_r(v196, splat(4294967295u32 as u32));
			v199 = bic_r(v13, v198);
			v200 = bsl_r(v199, splat(0u32 as u32), v182);
			v201 = add_r(v200, splat(2u32 as u32));
			v203 = add_r(v201, mul_r(splat(2u32 as u32), v185));
			v204 = (fp as u64).wrapping_add(46592);
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v206 = (((v204 as u64)) as *const u64).read_unaligned();
			v207 = (fp as u64).wrapping_add(46600);
			v208 = (((v207 as u64)) as *const u32).read_unaligned();
			v212 = (((v206.wrapping_add(((v208.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v214 = (((v204 as u64)) as *const u64).read_unaligned();
			v215 = (((v207 as u64)) as *const u32).read_unaligned();
			v219 = (((v214.wrapping_add(((v215.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v221 = (((v204 as u64)) as *const u64).read_unaligned();
			v222 = (((v207 as u64)) as *const u32).read_unaligned();
			v226 = (((v221.wrapping_add(((v222.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v228 = (((v204 as u64)) as *const u64).read_unaligned();
			v229 = (((v207 as u64)) as *const u32).read_unaligned();
			v233 = (((v228.wrapping_add(((v229.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v236 = v233.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v240 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v244 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v246, v247, v248, v249, v250, v251) = (v13, 0u32, splat(if v57 { u32::MAX } else { 0 }), splat(if v57 { u32::MAX } else { 0 }), splat(v58 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v252 = any(&v246);
					if v252 {
						v256 = clt_r(splat(v247 as u32), v203);
						v257 = and_r(v246, v256);
						v258 = any(&v257);
						if v258 {
							'b24: {
								v261 = i0b2de94dc42c7f85(cx, fp.wrapping_add(46592), v257, v149, v175, v200, v203, v247, v244, a30, a31, a27);
								v263 = (v261.wrapping_shr(32u64 as u32) as u32);
								v266 = clt_r(a30, splat(((v261 as u32)) as u32));
								v267 = and_r(v257, v266);
								v268 = bic_r(v257, v266);
								v270 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v272 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v244 as u64))) as *const u32, a30.0[r], v267.0[r]) }]);
								v273 = bsl_r(v268, splat(4294967295u32 as u32), v272);
								v274 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v248);
								v275 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v249);
								v276 = bsl_r(v257, splat(4294967295u32 as u32), v250);
								v278 = cne_r(v273, splat(4294967295u32 as u32));
								v279 = and_r(v257, v278);
								v280 = any(&v279);
								if v280 {
									v283 = fla((fp as u64).wrapping_add(38656), 32);
									v284 = fla((fp as u64).wrapping_add(39680), 32);
									i5380d6ad410f094e(cx, fp.wrapping_add(46592), v279, v149, v175, v178, v200, v273);
									v286 = fla((fp as u64).wrapping_add(54272), 32);
									cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(54272), &v279, 32);
									v288 = add64(v283, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(38656).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(39680).wrapping_add(0u64), iota(0), 32), &v279, 24);
									v292 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v294 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v296 = ld_u32(((fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v297 = bsl_r(v279, v292, v274);
									v298 = bsl_r(v279, v294, v275);
									v299 = bsl_r(v279, v296, v276);
									(v302, v303, v304) = (v297, v298, v299);
									break 'b24;
								} else {
									(v302, v303, v304) = (v274, v275, v276);
									break 'b24;
								}
							}
							'b27: {
								v305 = v302;
								v306 = and_r(v257, v305);
								v307 = bic_r(v257, v305);
								v308 = any(&v306);
								if v308 {
									v310 = fla((fp as u64).wrapping_add(38656), 32);
									v311 = i9e4cf7b9e9a3c6b6(cx, fp.wrapping_add(46592), v306, v310);
									v314 = v311;
									break 'b27;
								} else {
									v314 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v315 = bsl_w(v307, splat64(0u64 as u64), v314);
								if v308 {
									v317 = fla((fp as u64).wrapping_add(38656), 32);
									v318 = i2200002c97e1df66(cx, fp.wrapping_add(46592), v306, splat64(v155 as u64), v317, v315);
									v321 = v318;
									break 'b30;
								} else {
									v321 = splat(v58 as u32);
									break 'b30;
								}
							}
							v322 = bsl_r(v307, splat(4294967295u32 as u32), v321);
							v323 = and_r(v302, v303);
							v324 = ceq_r(v322, splat(4294967295u32 as u32));
							v325 = and_r(v323, v324);
							v326 = mul_r(splat(2u32 as u32), a30);
							v329 = add64(splat64(a28 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v330 = v325;
							v331 = bic_r(v257, v330);
							{ let i = words1(v326); stj_u32(v257, bsl_r(v331, splat(4294967295u32 as u32), v273), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v334 = add_r(v326, splat(1u32 as u32));
							v337 = add64(splat64(a28 as u64), mul64(cat_w(v334, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v338 = lo::<1, 2>(v315);
							{ let i = words1(v334); stj_u32(v257, v338, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v342, v343, v344) = (v257, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v345 = any(&v342);
									if v345 {
										v356 = and_r(v325, clt_r(splat(v343 as u32), a30));
										v359 = and_r(v356, ceq_r(v344, splat(4294967295u32 as u32)));
										v360 = and_r(v342, v359);
										v361 = any(&v360);
										if v361 {
											'b41: {
												v364 = 2u32.wrapping_mul(v343);
												v367 = a28.wrapping_add((((v364 as u64)).wrapping_mul(4u64)));
												v368 = (((v367 as u64)) as *const u32).read_unaligned();
												v369 = (v368 != 4294967295u32);
												if v369 {
													v376 = (((a28.wrapping_add((((v364.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v378 = bsl_r(v360, ceq_r(splat(v376 as u32), v338), splat(if v369 { u32::MAX } else { 0 }));
													v381 = v378;
													break 'b41;
												} else {
													v381 = splat(if v369 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v382 = v381;
												v383 = and_r(v360, v382);
												v384 = any(&v383);
												if v384 {
													v386 = (((v367 as u64)) as *const u32).read_unaligned();
													v387 = fla((fp as u64).wrapping_add(41984), 32);
													i5380d6ad410f094e(cx, fp.wrapping_add(46592), v383, v149, v175, v178, v200, splat(v386 as u32));
													v389 = fla((fp as u64).wrapping_add(54272), 32);
													cpyb((fp as u64).wrapping_add(41984), (fp as u64).wrapping_add(54272), &v383, 32);
													v391 = fla((fp as u64).wrapping_add(38656), 32);
													v392 = i3e3e3e4b6031a8a8(cx, fp.wrapping_add(46592), v383, v387, v391);
													v393 = bsl_r(v383, v392, v381);
													v396 = v393;
													break 'b47;
												} else {
													v396 = v381;
													break 'b47;
												}
											}
											v397 = v396;
											v398 = and_r(v360, v397);
											v399 = bsl_r(v398, splat(v343 as u32), v344);
											if v361 {
												v401 = v343.wrapping_add(1u32);
												(v342, v343, v344) = (v360, v401, v399);
												continue 'l31;
											} else {
												v347 = v399;
												break 'b36;
											}
										} else {
											v347 = v344;
											break 'b36;
										}
									} else {
										v347 = v344;
										break 'b36;
									}
								}
								'b42: {
									v349 = and_r(v325, ceq_r(v347, splat(4294967295u32 as u32)));
									v350 = v349;
									v351 = and_r(v257, v350);
									v352 = bic_r(v257, v350);
									v353 = any(&v351);
									if v353 {
										v404 = fla((fp as u64).wrapping_add(38656), 32);
										v405 = ieeebaa9c5643b636(cx, fp.wrapping_add(46592), v351, v404);
										v408 = v405;
										break 'b42;
									} else {
										v408 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b49: {
									v409 = bsl_r(v352, splat(0u32 as u32), v408);
									v410 = fla((fp as u64).wrapping_add(42240), 8);
									v411 = bsl_r(v352, splat(0u32 as u32), splat(1u32 as u32));
									v412 = fla((fp as u64).wrapping_add(42496), 8);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(46592), v257, v411, a30, a31, a27);
									v414 = fla((fp as u64).wrapping_add(49664), 8);
									cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(49664), &v257, 8);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(42496), &v257, 8);
									v417 = fla((fp as u64).wrapping_add(42752), 8);
									v418 = fla((fp as u64).wrapping_add(43008), 8);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(46592), v257, v409, a30, a31, a27);
									cpyb((fp as u64).wrapping_add(43008), (fp as u64).wrapping_add(49664), &v257, 8);
									cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(43008), &v257, 8);
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v423 = (((v204 as u64)) as *const u64).read_unaligned();
									v424 = (((v207 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v430 = (((v204 as u64)) as *const u64).read_unaligned();
									v431 = (((v207 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v437 = (((v204 as u64)) as *const u64).read_unaligned();
									v438 = (((v207 as u64)) as *const u32).read_unaligned();
									v442 = (((v437.wrapping_add(((v438.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v443 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v446 = and_r(v349, clt_r(add_r(splat(v428 as u32), v443), splat(v219 as u32)));
									v447 = v446;
									v448 = and_r(v257, v447);
									v449 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v453 = and_r(v446, cle_r(add_r(add_r(splat(v435 as u32), v449), v409), splat(v226 as u32)));
									v454 = v453;
									v455 = and_r(v257, v454);
									v456 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v460 = and_r(v453, clt_r(add_r(splat(v442 as u32), v456), splat(v236 as u32)));
									v461 = and_r(v257, v460);
									v462 = any(&v461);
									if v462 {
										core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
										v465 = (((v207 as u64)) as *const u32).read_unaligned();
										v466 = v465.wrapping_add(88u32);
										v469 = (((v466 & ((!0u32)))) as i32);
										v470 = (((v204 as u64)) as *const u64).read_unaligned();
										v473 = (((v470.wrapping_add(((v466 as u64))) as u64)) as *const i32).read_unaligned();
										v477 = ((v469.wrapping_add(v473.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v435);
										v478 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v479 = add_r(splat(v477 as u32), v478);
										v480 = fla((fp as u64).wrapping_add(44800), 4);
										v481 = fla((fp as u64).wrapping_add(38664), 32);
										v482 = ld_u32(((fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let p = ((fp as u64).wrapping_add(44800)) as *mut u32; let v: R<1> = v482; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v461.0[r], v.0[r], o)); } }
										(v501, v502, v503) = (v461, v251, v479);
										'l48: loop {
											'b58: {
												v504 = any(&v501);
												if v504 {
													v555 = fla((fp as u64).wrapping_add(38656), 32);
													v556 = fla((fp as u64).wrapping_add(45056), 4);
													v557 = id83ded0312ae407d(cx, fp.wrapping_add(46592), v501, v555, v480, v556);
													v558 = bsl_r(v501, v557, v502);
													v559 = cne_r(v557, splat(0u32 as u32));
													v562 = and_r(v559, cne_r(v558, splat(4294967295u32 as u32)));
													v563 = and_r(v501, v562);
													v564 = any(&v563);
													if v564 {
														(v569, v570, v571) = (v563, 0u32, v503);
														'l60: loop {
															v572 = any(&v569);
															if v572 {
																v575 = clt_r(splat(v570 as u32), v558);
																v576 = and_r(v569, v575);
																v577 = any(&v576);
																if v577 {
																	v581 = bsl_r(v576, add_r(v571, splat(1u32 as u32)), v571);
																	v583 = add64(splat64(v172 as u64), cat_w(v571, R([vdupq_n_u32(0); 1])));
																	v584 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r)) }]);
																	v585 = 8u32.wrapping_mul(v570);
																	{ let i = words1(v571); stj_u8(v576, and_r(R([{ let r = 0usize; vshlq_u32(v584.0[r], vdupq_n_s32(-(((v585 as u32) % 32) as i32))) }]), splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v577 {
																		v591 = v570.wrapping_add(1u32);
																		(v569, v570, v571) = (v576, v591, v581);
																		continue 'l60;
																	} else {
																		(v501, v502, v503) = (v563, v558, v581);
																		continue 'l48;
																	}
																} else {
																	(v501, v502, v503) = (v563, v558, v571);
																	continue 'l48;
																}
															} else {
																(v501, v502, v503) = (v563, v558, v571);
																continue 'l48;
															}
														}
													} else {
														v506 = v558;
														break 'b58;
													}
												} else {
													v506 = v502;
													break 'b58;
												}
											}
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v508 = (((v207 as u64)) as *const u32).read_unaligned();
											v509 = v508.wrapping_add(64u32);
											v510 = (!7u32);
											v512 = (((v509 & v510)) as i32);
											v513 = (((v204 as u64)) as *const u64).read_unaligned();
											v516 = (((v513.wrapping_add(((v509 as u64))) as u64)) as *const i32).read_unaligned();
											v518 = v512.wrapping_add(v516.wrapping_mul((8i64 as i32)));
											v519 = (v518 as u32);
											v520 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v523 = add_r(splat(v519 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v520)));
											v525 = add64(splat64(v172 as u64), cat_w(v523, R([vdupq_n_u32(0); 1])));
											v526 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words1(v523); stj_u64(v461, cat_w(add_r(add_r(splat(v435 as u32), v526), v409), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v532 = (((v207 as u64)) as *const u32).read_unaligned();
											v533 = v532.wrapping_add(72u32);
											v535 = (((v533 & v510)) as i32);
											v536 = (((v204 as u64)) as *const u64).read_unaligned();
											v539 = (((v536.wrapping_add(((v533 as u64))) as u64)) as *const i32).read_unaligned();
											v541 = v535.wrapping_add(v539.wrapping_mul((8i64 as i32)));
											v542 = (v541 as u32);
											v543 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v546 = add_r(splat(v542 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v543)));
											{ let i = words1(v546); stj_u64(v461, v315, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v550 = v212.wrapping_add(v428);
											v551 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v553 = bsl_r(v461, add_r(splat(v550 as u32), v551), splat(4294967295u32 as u32));
											(v486, v487) = (v553, v506);
											break 'b49;
										}
									} else {
										(v486, v487) = (splat(4294967295u32 as u32), v251);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words1(a30); stj_u32(v257, v486, |j| ((0u64.wrapping_add((v240 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v490 = bic_r(v257, v460);
									v492 = i8e40625a592b06d0(cx, fp.wrapping_add(46592), v257, bsl_r(v490, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v493 = fla((fp as u64).wrapping_add(44800), 4);
									v495 = i8e40625a592b06d0(cx, fp.wrapping_add(46592), v257, bsl_r(v490, splat(0u32 as u32), v409), a30, a31, a27);
									{ let p = ((fp as u64).wrapping_add(44800)) as *mut u32; let v: R<1> = splat(v495 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v257.0[r], v.0[r], o)); } }
									v498 = and_r(v257, v108);
									v499 = any(&v498);
									if v499 {
										v594 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(44800)) as *const u32).add(8 * r)) }]);
										v595 = (((fp as u64).wrapping_add(44800).wrapping_add(first(&v498) as u64 * 4)) as *const u32).read_unaligned();
										i3ac2702be93355fc(cx, fp.wrapping_add(46592), v498, v155, v212, v428, v492, v442, v435, v595);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v602 = and_r(v302, cne_r(v304, splat(4294967295u32 as u32)));
									v603 = and_r(v257, v602);
									v604 = any(&v603);
									if v604 {
										'b70: {
											v606 = fla((fp as u64).wrapping_add(45056), 4);
											{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = v322; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v603.0[r], v.0[r], o)); } }
											v610 = and_r(ceq_r(v303, R([vdupq_n_u32(0); 1])), v324);
											v611 = and_r(v603, v610);
											v612 = bic_r(v603, v610);
											v613 = any(&v611);
											if v613 {
												v619 = fla((fp as u64).wrapping_add(38656), 32);
												v620 = i2200002c97e1df66(cx, fp.wrapping_add(46592), v611, splat64(v155 as u64), v619, v315);
												v621 = cne_r(v620, splat(4294967295u32 as u32));
												v622 = v621;
												v623 = and_r(v611, v622);
												v624 = v212.wrapping_add(v428);
												v625 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v629 = and_r(v621, clt_r(v620, add_r(splat(v624 as u32), v625)));
												v630 = bic_r(v611, v629);
												{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = bsl_r(v630, splat(0u32 as u32), v620); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v611.0[r], v.0[r], o)); } }
												v635 = v620;
												break 'b70;
											} else {
												v635 = v487;
												break 'b70;
											}
										}
										v636 = and_r(v612, v350);
										v637 = bic_r(v612, v350);
										{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = v486; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v636.0[r], v.0[r], o)); } }
										v639 = and_r(v637, v330);
										v643 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v240 as u64))) as *const u32, v347.0[r], v639.0[r]) }]);
										{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = v643; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v639.0[r], v.0[r], o)); } }
										v646 = add64(splat64(v175 as u64), cat_w(v304, R([vdupq_n_u32(0); 1])));
										v647 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r)) }]);
										{ let i = words1(v304); stj_u32(v603, v647, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v616 = v635;
										break 'b67;
									} else {
										v616 = v487;
										break 'b67;
									}
								}
								(v246, v247, v248, v249, v250, v251) = (v257, v263, v302, v303, v304, v616);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v110 {
					v650 = v105.wrapping_add(380u64);
					v651 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v109) as u64 * 176)) as *const u32).read_unaligned();
					(((v650 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v651)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfac0ded336da242(cx: Cx) {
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
	ieb6900837937c07e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_fn_state`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie008697ec9f0c86f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: u64, a9: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v15: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v33: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v126: u32;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	v3 = k;
	v129 = fla((fp as u64).wrapping_add(0), 4);
	v130 = (fp as u64).wrapping_add(0);
	v131 = a8.wrapping_sub(v130);
	v132 = add64(v129, splat64(v131 as u64));
	v133 = fla((fp as u64).wrapping_add(0), 4);
	v134 = (fp as u64).wrapping_add(0);
	v135 = a9.wrapping_sub(v134);
	v136 = add64(v133, splat64(v135 as u64));
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = false;
	{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	(v25, v26, v27, v28) = (v3, 0u32, splat(if v21 { u32::MAX } else { 0 }), v15);
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = clt_r(splat(v26 as u32), a7);
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b9: {
						v42 = i75fadd7f8d5236db(cx, fp.wrapping_add(10752), v38, a0, a1, a4, a5, a6, splat(v26 as u32));
						v43 = fla((fp as u64).wrapping_add(9728), 8);
						{ let o = ld64n((fp as u64).wrapping_add(9728) as u64); st64n((fp as u64).wrapping_add(9728) as u64, bsl_w(v38, splat64((0i64 as i64) as u64), o)); }
						v46 = ceq_r(v42, splat(4294967295u32 as u32));
						v47 = bic_r(v38, v46);
						v48 = any(&v47);
						if v48 {
							v52 = i486b472c0c5dfb87(cx, fp.wrapping_add(10752), v47, a0, a4, cat_w(v42, R([vdupq_n_u32(0); 1])), v43);
							v53 = bsl_r(v47, v52, splat(0u32 as u32));
							v56 = v53;
							break 'b9;
						} else {
							v56 = splat(0u32 as u32);
							break 'b9;
						}
					}
					'b12: {
						v57 = ceq_r(v56, splat(4u32 as u32));
						v60 = orr_r(v57, ceq_r(v56, splat(5u32 as u32)));
						v61 = and_r(v38, v60);
						v62 = bic_r(v38, v60);
						v63 = any(&v61);
						if v63 {
							v65 = 1u32.wrapping_shl(v26 as u32);
							v66 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
							{ let v = orr_r(v66, splat(v65 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v61, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b12;
						} else {
							break 'b12;
						}
					}
					'b17: {
						v71 = any(&v62);
						if v71 {
							'b18: {
								v73 = ceq_r(v56, splat(1u32 as u32));
								v74 = v73;
								v75 = and_r(v62, v74);
								v76 = any(&v75);
								if v76 {
									v84 = ld64n((fp as u64).wrapping_add(9728) as u64);
									v85 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(10752), v75, a1, a2, a3, v84);
									v87 = bsl_r(v75, cne_r(v85, splat(4294967295u32 as u32)), v73);
									v90 = v87;
									break 'b18;
								} else {
									v90 = v73;
									break 'b18;
								}
							}
							'b23: {
								v91 = v90;
								v92 = and_r(v62, v91);
								v93 = bic_r(v62, v91);
								v94 = any(&v92);
								if v94 {
									v96 = 1u32.wrapping_shl(v26 as u32);
									v97 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let v = orr_r(v97, splat(v96 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v92, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									break 'b23;
								} else {
									break 'b23;
								}
							}
							v102 = any(&v93);
							if v102 {
								'b28: {
									v105 = ceq_r(v56, splat(6u32 as u32));
									v106 = and_r(v93, v105);
									v107 = bic_r(v93, v105);
									v108 = any(&v106);
									if v108 {
										v111 = 1u32.wrapping_shl(v26 as u32);
										v112 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
										{ let v = orr_r(v112, splat(v111 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v106, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										break 'b28;
									} else {
										break 'b28;
									}
								}
								v117 = ceq_r(v56, splat(0u32 as u32));
								v121 = and_r(v117, clt_r(splat(v26.wrapping_add(1u32) as u32), a7));
								v122 = and_r(v107, v121);
								v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v27);
								v124 = orr_r(v28, v122);
								(v79, v80) = (v124, v123);
								break 'b17;
							} else {
								(v79, v80) = (v28, v27);
								break 'b17;
							}
						} else {
							(v79, v80) = (v28, v27);
							break 'b17;
						}
					}
					v81 = bic_r(v38, v79);
					v82 = any(&v81);
					if v82 {
						v126 = v26.wrapping_add(1u32);
						(v25, v26, v27, v28) = (v81, v126, v80, v79);
						continue 'l1;
					} else {
						(v31, v32) = (v79, v80);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v3, v31);
		return bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
	}
}

/// `merge_sketch_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0169dcb3595dbff(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(39936), v7);
	v56 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(39936), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(39936), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			i96fa3e764ea88003(cx, fp.wrapping_add(39936), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i66e97e4abdc83e73(cx, fp.wrapping_add(39936), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			id73a473afb4cb312(cx, fp.wrapping_add(39936), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i66e97e4abdc83e73(cx, fp.wrapping_add(39936), v7, v53, v139);
			v142 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i66e97e4abdc83e73(cx, fp.wrapping_add(39936), v7, v53, v142);
			i41ffcdd5ed73a5a8(cx, fp.wrapping_add(39936), v7, v122, v140, v143, v79, a30, a31, a27, a28, v78);
			return ;
		}
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie023bd9aa59bb861(cx: Cx) {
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
	ice109147ceeff0aa(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie03fdcbe268b48c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v17: i32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<2>;
	v3 = k;
	v17 = 0i32;
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26, v27, v28, v29) = (v3, a1, splat64(v18 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v30 = any(&v22);
		if v30 {
			v33 = cne_r(v23, splat(4294967295u32 as u32));
			v34 = and_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				'b8: {
					v38 = fla((fp as u64).wrapping_add(6912), 80);
					v39 = fla((fp as u64).wrapping_add(9472), 80);
					i9cb7ffde911b880e(cx, fp.wrapping_add(13312), v34, a0, v23);
					v41 = fla((fp as u64).wrapping_add(22016), 80);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v34, 80);
					cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v34, 80);
					v45 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v47 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v49 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v51 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v53 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v54 = bsl_w(v34, v45, v24);
					v55 = bsl_r(v34, v47, v25);
					v56 = bsl_r(v34, v49, v26);
					v57 = bsl_r(v34, v51, v27);
					v58 = bsl_r(v34, v53, v28);
					v60 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
					v61 = v58;
					v62 = and_r(v34, v61);
					v63 = bic_r(v34, v61);
					v64 = any(&v62);
					if v64 {
						v67 = cgt_r(a3, splat(0u32 as u32));
						v68 = v67;
						v69 = and_r(v62, v68);
						v74 = lda_u64(add64(v54, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v60)), R([vdupq_n_u32(0); 1]))), v69);
						v77 = and_r(and_r(v67, ne64(v74, splat64(0u64 as u64))), splat(1));
						v80 = v77;
						break 'b8;
					} else {
						v80 = splat(v17 as u32);
						break 'b8;
					}
				}
				'b11: {
					v81 = any(&v63);
					if v81 {
						v83 = i74375bb5b31826c5(cx, fp.wrapping_add(13312), v63, v38, a2, a3);
						v85 = bsl_r(v63, and_r(v83, splat(1)), v80);
						v88 = v85;
						break 'b11;
					} else {
						v88 = v80;
						break 'b11;
					}
				}
				v90 = cne_r(v88, R([vdupq_n_u32(0); 1]));
				v91 = bic_r(v34, v90);
				v96 = bsl_w(v34, add64(v29, bsl_w(v91, cat_w(sub_r(v56, v55), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v29);
				(v22, v23, v24, v25, v26, v27, v28, v29) = (v34, v57, v54, v55, v56, v57, v58, v96);
				continue 'l1;
			} else {
				return v29;
			}
		} else {
			return v29;
		}
	}
}

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie122156e57bc5982(cx: Cx) {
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
	idf15cc75c16cfad2(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie12773c9611c39ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32_o(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i1e9cef0f8b145824(cx, fp.wrapping_add(10240), v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = i7ec5121b683c6fab(cx, fp.wrapping_add(10240), v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie16656ce3f7f61fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, 0u64, v17);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v39, v4);
								(v76, v77, v78) = (v69, v40, 4294967295u32);
								break 'b20;
							} else {
								v71 = v40.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v39, v4);
									(v76, v77, v78) = (v82, v73, 4294967295u32);
									break 'b20;
								} else {
									(v76, v77, v78) = (v39, v73, v41);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v76, v77, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v77, v78);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v77, v78);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v77, v78);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v11, 0u64, v17);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie16c469405e49a1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: u32;
	'b4: {
		v3 = k;
		v14 = (l64(a0)[first(&v3) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i8a4551480b3e4f82(cx, fp.wrapping_add(8704), v3, a0, a1, a2, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v26, v27, v28) = (v3, 0u32, v20);
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = clt_r(splat(v27 as u32), a3);
					v34 = and_r(v31, cne_r(v28, splat(4294967295u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = add64(a0, splat64(180u64 as u64));
							v40 = lda_u32(v39, v35);
							v41 = i4bc88c31f072e7de(cx, fp.wrapping_add(26112), v35, a0, v40, v28);
							v42 = fla((fp as u64).wrapping_add(22784), 80);
							v43 = (l64(a0)[first(&v35) & 7] as u64);
							v45 = eq64(a0, splat64(v43 as u64));
							v46 = bic_r(v35, v45);
							v47 = any(&v46);
							if v47 {
								i9c9cf7b41b73505c(cx, fp.wrapping_add(26112), v35, a0, v41);
								v51 = fla((fp as u64).wrapping_add(34816), 80);
								cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v35, 80);
								break 'b11;
							} else {
								i9cb7ffde911b880e(cx, fp.wrapping_add(26112), v35, v43, v41);
								v55 = fla((fp as u64).wrapping_add(34816), 80);
								cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v35, 80);
								break 'b11;
							}
						}
						'b14: {
							v58 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(26112), v35, v42, v28, splat(2u32 as u32));
							v59 = lda_u32(v39, v35);
							v60 = i4bc88c31f072e7de(cx, fp.wrapping_add(26112), v35, a0, v59, v28);
							if v47 {
								i9c9cf7b41b73505c(cx, fp.wrapping_add(26112), v35, a0, v60);
								v63 = fla((fp as u64).wrapping_add(34816), 80);
								cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v35, 80);
								break 'b14;
							} else {
								i9cb7ffde911b880e(cx, fp.wrapping_add(26112), v35, v43, v60);
								v67 = fla((fp as u64).wrapping_add(34816), 80);
								cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v35, 80);
								break 'b14;
							}
						}
						v70 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(26112), v35, v42, v28, splat(3u32 as u32));
						v71 = i8a4551480b3e4f82(cx, fp.wrapping_add(8704), v35, a0, a1, a2, splat(if false { u32::MAX } else { 0 }), v58, v70);
						v72 = bsl_r(v35, v71, v28);
						if v36 {
							v74 = v27.wrapping_add(1u32);
							(v26, v27, v28) = (v35, v74, v72);
							continue 'l3;
						} else {
							v24 = v72;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = i32544c18f90df8b6(cx, fp.wrapping_add(0), v3, v14, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie185b68b65d047d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: bool;
	let mut v41: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			'b6: {
				v16 = i935a3591db2a4e9b(cx, fp.wrapping_add(9728), v1, a3, a4.wrapping_add(40u32), v14, 1u32);
				v18 = lo::<1, 2>(v16);
				v19 = i4bc88c31f072e7de(cx, fp.wrapping_add(17920), v1, a1, splat(a2 as u32), v18);
				v20 = fla((fp as u64).wrapping_add(14592), 80);
				v21 = (l64(a1)[first(&v1) & 7] as u64);
				v23 = eq64(a1, splat64(v21 as u64));
				v24 = bic_r(v1, v23);
				v25 = any(&v24);
				if v25 {
					i9c9cf7b41b73505c(cx, fp.wrapping_add(17920), v1, a1, v19);
					v30 = fla((fp as u64).wrapping_add(26624), 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				} else {
					i9cb7ffde911b880e(cx, fp.wrapping_add(17920), v1, v21, v19);
					v34 = fla((fp as u64).wrapping_add(26624), 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				}
			}
			v37 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(17920), v1, v20, v18, splat(a5 as u32));
			i04f471b8b5fda10e(cx, fp.wrapping_add(8192), v1, a0, v37, 1u64);
			v39 = any(&v1);
			if v39 {
				v41 = v14.wrapping_add(1u32);
				if v39 {
					if ((v41 < a7)) {
						v14 = v41;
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

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1b43c6c3e1c00b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 7] as u64);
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
			v38 = id7ac07b92e2cca31(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1b6cf61c6a413cd(cx: Cx) {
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
	i1ba08cb979d00457(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie250cbed1a946b99(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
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

