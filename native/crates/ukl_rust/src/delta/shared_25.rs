//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_window_inner`, called.
pub(super) unsafe extern "C" fn i42997f59ed333568(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v17: R<2>;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v216: R<4>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v235: bool;
	let mut v241: bool;
	let mut v239: bool;
	let mut v246: bool;
	let mut v244: bool;
	let mut v249: R<2>;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v263: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v305: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v326: u64;
	let mut v329: R<4>;
	let mut v624: u64;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v340: R<4>;
	let mut v341: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v358: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v383: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v395: R<4>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<4>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v360: u32;
	let mut v361: u32;
	let mut v363: R<2>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v422: R<4>;
	let mut v625: u64;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v533: R<2>;
	let mut v456: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: u32;
	let mut v462: u32;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v469: R<4>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v476: R<4>;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v534: bool;
	let mut v479: R<2>;
	let mut v480: u32;
	let mut v482: u32;
	let mut v483: R<2>;
	let mut v485: R<4>;
	let mut v539: bool;
	let mut v558: R<4>;
	let mut v626: u64;
	let mut v560: R<4>;
	let mut v627: u64;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<4>;
	let mut v567: R<4>;
	let mut v568: u32;
	let mut v569: u32;
	let mut v571: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v576: u32;
	let mut v577: u32;
	let mut v579: R<2>;
	let mut v581: R<4>;
	let mut v584: u32;
	let mut v585: u32;
	let mut v587: R<2>;
	let mut v589: R<4>;
	let mut v592: u32;
	let mut v593: u32;
	let mut v595: R<2>;
	let mut v599: u32;
	let mut v600: u32;
	let mut v602: R<2>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v607: u32;
	let mut v608: u32;
	let mut v610: R<2>;
	let mut v612: R<4>;
	let mut v613: u32;
	let mut v614: u32;
	let mut v616: R<2>;
	let mut v619: R<2>;
	let mut v490: bool;
	let mut v541: u32;
	let mut v542: u32;
	let mut v544: R<2>;
	let mut v548: u32;
	let mut v549: u32;
	let mut v551: R<2>;
	let mut v553: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v498: R<4>;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<4>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v517: R<4>;
	v17 = k;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (fp as u64).wrapping_add(7936);
	v75 = (fp as u64).wrapping_add(50176);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(33280), v17[0], v17[1], v74.wrapping_sub(v75));
	v78 = fla((fp as u64).wrapping_add(7936), 176);
	v79 = (l64(v78)[first(&v17) & 7] as u64);
	core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v81 = i21caf6f2fed31640(cx, fp.wrapping_add(33280), v17[0], v17[1], a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = i7ae4700ab417ae6a(cx, fp.wrapping_add(33280), v17[0], v17[1], v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v72) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v102 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v103 = (v102 != 0u32);
			if v103 {
				v110 = v103;
				break 'b5;
			} else {
				v107 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				v110 = v108;
				break 'b5;
			}
		}
		if v110 {
			return ;
		} else {
			v115 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v120 = (((v99.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v17, v122);
			v124 = bic_r(v17, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v128);
				v131 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v131);
				v134 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v134);
				v137 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v137);
				v140 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v140);
				v143 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v143);
				v146 = (((v89.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v147 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v146);
				v148 = (((v92 as u64)) as *const u32).read_unaligned();
				v150 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v152 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v155 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v154);
				v157 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v158 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v157);
				v160 = (((v89.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v161 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v124[0], v124[1], v74, v160);
				v162 = (fp as u64).wrapping_add(22528);
				v163 = (fp as u64).wrapping_add(36864);
				i03e130c56ffe4eeb(cx, fp.wrapping_add(33280), v124[0], v124[1], v89, v155, v158, 5u32, v150, 2u32, v161, v162.wrapping_sub(v163));
				v166 = fla((fp as u64).wrapping_add(22528), 56);
				v167 = (l64(v166)[first(&v124) & 7] as u64);
				core::ptr::copy((v167 as u64) as *const u8, (v162 as u64) as *mut u8, 56);
				v169 = fla((fp as u64).wrapping_add(26112), 24);
				v170 = { let c0: R<4> = splat64(v74 as u64); let c1: R<4> = splat64(v129 as u64); let c2: R<4> = splat64(v132 as u64); let c3: R<4> = splat64(v135 as u64); let c4: R<4> = splat64(v138 as u64); let c5: R<4> = splat64(v162 as u64); let c6: R<4> = splat64(v141 as u64); let c7: R<4> = splat64(v144 as u64); i96ec289089ad4944(cx, fp.wrapping_add(33280), v124[0], v124[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], c7[0], c7[1], c7[2], c7[3], v115[0], v115[1], v148, v150, v169[0], v169[1], v169[2], v169[3]) };
				v172 = ceq_r(v170, splat(4294967295u32 as u32));
				v173 = and_r(v124, v172);
				v174 = orr_r(v123, v173);
				v175 = bic_r(v124, v174);
				v176 = any(&v175);
				if v176 {
					'b14: {
						v179 = fla((fp as u64).wrapping_add(26116), 24);
						v180 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
						v181 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 24);
						v182 = i4592c0607ed6e6a2(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1]);
						v183 = i4592c0607ed6e6a2(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1]);
						v186 = add_r(v183, mul_r(splat(8u32 as u32), add_r(v180, splat(1u32 as u32))));
						v189 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v186), 1);
						v190 = v189;
						v192 = cat_w((lo::<2, 4>(v190)), R([vdupq_n_u32(0); 2]));
						v193 = i9ab4afa886fdb3c1(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1], 1u32);
						v196 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v193), 1);
						v199 = add64(v192, sx64(v196));
						v202 = cat_w((lo::<2, 4>(shr64(v190, (32u64 as u32) % 64))), R([vdupq_n_u32(0); 2]));
						v203 = i9ab4afa886fdb3c1(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1], 2u32);
						v206 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v203), 1);
						v209 = add64(v202, sx64(v206));
						v210 = i4592c0607ed6e6a2(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1]);
						v213 = add_r(v210, mul_r(splat(8u32 as u32), add_r(v180, splat(5u32 as u32))));
						v216 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v213), 1);
						v218 = cat_w((lo::<2, 4>(v216)), R([vdupq_n_u32(0); 2]));
						v219 = i4592c0607ed6e6a2(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1]);
						v222 = add_r(v219, mul_r(splat(8u32 as u32), add_r(v180, splat(2u32 as u32))));
						v225 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v222), 1);
						v226 = i9ab4afa886fdb3c1(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1], 3u32);
						v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v226), 1);
						v230 = ia6559b63072129ba(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v229[0], v229[1], v180[0], v180[1], v181[0], v181[1]);
						v231 = i9ab4afa886fdb3c1(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1], 3u32);
						stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v231, 1, v175, v230);
						v235 = (v152 == 2u32);
						if v235 {
							v241 = v235;
							break 'b14;
						} else {
							v239 = (v152 == 5u32);
							v241 = v239;
							break 'b14;
						}
					}
					'b17: {
						if v241 {
							v246 = v241;
							break 'b17;
						} else {
							v244 = (v152 == 6u32);
							v246 = v244;
							break 'b17;
						}
					}
					'b20: {
						if ((!v246)) {
							v249 = sub_r(v230, splat(1u32 as u32));
							v251 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v253 = 384u32.wrapping_add(16u32.wrapping_mul(v251));
							v255 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v256 = 8u32.wrapping_mul(v255);
							v258 = add_r(splat(v253 as u32), mul_r(splat(v256 as u32), v249));
							v260 = add_r(v258, mul_r(splat(8u32 as u32), v180));
							v263 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v260), 1);
							(v275, v276, v277, v278) = (v199, v209, v263, splat(0u32 as u32));
							break 'b20;
						} else {
							'b23: {
								v265 = fla((fp as u64).wrapping_add(26120), 24);
								v266 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
								v267 = i0992598d39c42869(cx, fp.wrapping_add(33280), v175[0], v175[1], v147, v144, v182[0], v182[1], v266[0], v266[1], v180[0], v180[1]);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v271 = and_r(v268, splat(if ((v152 == 5u32)) { u32::MAX } else { 0 }));
								v272 = and_r(v175, v271);
								v273 = any(&v272);
								if v273 {
									{ let c0: R<2> = (lo::<2, 4>(v225)); i4d36bbc9bb843b6e(cx, fp.wrapping_add(33280), v272[0], v272[1], v147, v267[0], v267[1], c0[0], c0[1]) };
									break 'b23;
								} else {
									break 'b23;
								}
							}
							'b26: {
								v314 = ceq_r(v267, splat(4294967295u32 as u32));
								v315 = and_r(v175, v314);
								v316 = any(&v315);
								if v316 {
									v318 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v320 = { let c0: R<2> = (lo::<2, 4>(v225)); i2e3c972db9b3647e(cx, fp.wrapping_add(33280), v315[0], v315[1], v147, v144, v182[0], v182[1], v318[0], v318[1], v180[0], v180[1], c0[0], c0[1]) };
									v321 = bsl_r(v315, v320, v267);
									v324 = v321;
									break 'b26;
								} else {
									v324 = v267;
									break 'b26;
								}
							}
							'b29: {
								v325 = (fp as u64).wrapping_add(30464);
								v326 = (fp as u64).wrapping_add(34304);
								i1d4dd2b07a4aefa1(cx, fp.wrapping_add(33280), v175[0], v175[1], v147, v324[0], v324[1], v181[0], v181[1], v325.wrapping_sub(v326));
								v329 = fla((fp as u64).wrapping_add(30976), 4);
								v624 = (fp as u64).wrapping_add(30976);
								v330 = add_r(v324, splat(8u32 as u32));
								v331 = v147.wrapping_add(384u64);
								v332 = (((v331 as u64)) as *const u32).read_unaligned();
								v333 = 8u32.wrapping_mul(v332);
								v335 = add_r(add_r(v330, splat(v333 as u32)), splat(20u32 as u32));
								v338 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v175, v335), 1);
								{ let v = v338; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v175, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v340 = sub64(v199, v218);
								v341 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v345 = lt64s(v340, sub64(cat_w(v341, R([vdupq_n_u32(0); 2])), v340));
								v346 = and_r(v175, v345);
								v347 = any(&v346);
								if v347 {
									v349 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v350 = { let c0: R<4> = splat64(v147 as u64); iecca89319392c4ca(cx, fp.wrapping_add(33280), v346[0], v346[1], c0[0], c0[1], c0[2], c0[3], v144, v182[0], v182[1], v324[0], v324[1], v181[0], v181[1], v349[0], v349[1], v180[0], v180[1]) };
									{ let v = v350; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v346, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v354, v355, v356, v357) = (v175, v230, v340, v209);
									break 'b29;
								} else {
									(v354, v355, v356, v357) = (v175, v230, v340, v209);
									break 'b29;
								}
							}
							'l29: loop {
								'b34: {
									v358 = any(&v354);
									if v358 {
										v375 = cne_r(v355, splat(0u32 as u32));
										v376 = and_r(v354, v375);
										v377 = any(&v376);
										if v377 {
											'b41: {
												v380 = fla((fp as u64).wrapping_add(31488), 4);
												v381 = sub_r(v355, splat(1u32 as u32));
												v383 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v385 = 384u32.wrapping_add(16u32.wrapping_mul(v383));
												v387 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v388 = 8u32.wrapping_mul(v387);
												v390 = add_r(splat(v385 as u32), mul_r(splat(v388 as u32), v381));
												v392 = add_r(v390, mul_r(splat(8u32 as u32), v180));
												v395 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v392), 1);
												{ let v: R<4> = v395; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v376, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v376, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
												v397 = mul_r(splat(4u32 as u32), v381);
												v400 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32))));
												v403 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v400), 1);
												v404 = cat_w(v403, R([vdupq_n_u32(0); 2]));
												v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(1u32 as u32))));
												v410 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v407), 1);
												v413 = add64(v404, sx64(v410));
												v414 = i91999e20fa6ac62b(cx, fp.wrapping_add(33280), v376[0], v376[1], v144, v355[0], v355[1], v180[0], v180[1]);
												v415 = lt64s(v356, v225);
												v417 = ceq_r(v415, R([vdupq_n_u32(0); 2]));
												v418 = and_r(v376, v417);
												v419 = any(&v418);
												if v419 {
													v422 = fla((fp as u64).wrapping_add(32256), 4);
													v625 = (fp as u64).wrapping_add(32256);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v418, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v418, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v424 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
													v425 = { let c0: R<4> = splat64(v147 as u64); let c1: R<4> = splat64(v144 as u64); ie59ede2e15235f2b(cx, fp.wrapping_add(33280), v418[0], v418[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v182[0], v182[1], v324[0], v324[1], v181[0], v181[1], v424[0], v424[1], v180[0], v180[1], false, v624, v625) };
													v426 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v427 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v429 = ceq_r(v181, splat(3u32 as u32));
													v430 = bic_r(v418, v429);
													v432 = and_r(lt64s(v426, v427), splat(1));
													v437 = bsl_r(v418, cne_r(bsl_r(v430, and_r(lt64s(v427, v426), splat(1)), v432), R([vdupq_n_u32(0); 2])), v415);
													v438 = v437;
													v439 = and_r(v418, v438);
													v440 = any(&v439);
													if v440 {
														v456 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
														v457 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														v458 = i2010317a66a19bb0(cx, fp.wrapping_add(33280), v439[0], v439[1], v147, v144, v182[0], v182[1], v456[0], v456[1], v180[0], v180[1], v457[0], v457[1], v457[2], v457[3]);
														v459 = add_r(v458, splat(8u32 as u32));
														v460 = (((v331 as u64)) as *const u32).read_unaligned();
														v462 = 8u32.wrapping_mul(v460.wrapping_add(1u32));
														v463 = add_r(v459, splat(v462 as u32));
														v466 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v439, v463), 1);
														v469 = bsl_w(v439, add64(v357, cat_w(v466, R([vdupq_n_u32(0); 2]))), v357);
														i66b35ac298160b30(cx, fp.wrapping_add(33280), v439[0], v439[1], v147, v458[0], v458[1]);
														v471 = fla((fp as u64).wrapping_add(30464), 8);
														v472 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v473 = { let c0: R<4> = splat64(v147 as u64); i6b3d5d9b3ff2b66c(cx, fp.wrapping_add(33280), v439[0], v439[1], c0[0], c0[1], c0[2], c0[3], v471[0], v471[1], v471[2], v471[3], v472[0], v472[1]) };
														{ let v = v473; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v439, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v476 = bsl_w(v439, sub64(v356, splat64((1i64 as i64) as u64)), v356);
														(v443, v444, v445) = (v437, v469, v476);
														break 'b41;
													} else {
														(v443, v444, v445) = (v437, v357, v356);
														break 'b41;
													}
												} else {
													(v443, v444, v445) = (v415, v357, v356);
													break 'b41;
												}
											}
											'b50: {
												v446 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
												v447 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
												v448 = i2010317a66a19bb0(cx, fp.wrapping_add(33280), v376[0], v376[1], v147, v144, v182[0], v182[1], v446[0], v446[1], v180[0], v180[1], v447[0], v447[1], v447[2], v447[3]);
												v451 = and_r(v443, cne_r(v448, splat(4294967295u32 as u32)));
												v452 = and_r(v376, v451);
												v453 = bic_r(v376, v451);
												v454 = any(&v452);
												if v454 {
													v479 = add_r(v448, splat(8u32 as u32));
													v480 = (((v331 as u64)) as *const u32).read_unaligned();
													v482 = 8u32.wrapping_mul(v480.wrapping_add(1u32));
													v483 = add_r(v479, splat(v482 as u32));
													v485 = add64(splat64(v147 as u64), cat_w(v483, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v483); stj_u32(v452, (lo::<2, 4>(v413)), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b50;
												} else {
													break 'b50;
												}
											}
											'b57: {
												v490 = any(&v453);
												if v490 {
													'b58: {
														v492 = v443;
														v493 = and_r(v453, v492);
														v494 = bic_r(v453, v492);
														v495 = any(&v493);
														if v495 {
															v505 = fla((fp as u64).wrapping_add(30464), 8);
															v506 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
															v507 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															v508 = { let c0: R<4> = splat64(v147 as u64); ibcc0cd8c9f1ff649(cx, fp.wrapping_add(33280), v493[0], v493[1], c0[0], c0[1], c0[2], c0[3], v505[0], v505[1], v505[2], v505[3], v506[0], v506[1], v507[0], v507[1], v507[2], v507[3]) };
															{ let v = v508; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v493, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
															v510 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
															v511 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															{ let c0: R<4> = splat64(v147 as u64); let c1: R<2> = (lo::<2, 4>(v413)); i01c64aa4a9263f2a(cx, fp.wrapping_add(33280), v493[0], v493[1], c0[0], c0[1], c0[2], c0[3], v144, v182[0], v182[1], v510[0], v510[1], v180[0], v180[1], v511[0], v511[1], v511[2], v511[3], c1[0], c1[1]) };
															break 'b58;
														} else {
															break 'b58;
														}
													}
													v517 = bsl_w(v494, add64(v444, v413), v444);
													v498 = v517;
													break 'b57;
												} else {
													v498 = v444;
													break 'b57;
												}
											}
											v499 = v443;
											v500 = and_r(v376, v499);
											v502 = bsl_w(v500, add64(v445, splat64((1i64 as i64) as u64)), v445);
											v503 = bic_r(v376, v174);
											(v354, v355, v356, v357) = (v503, v414, v502, v498);
											continue 'l29;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
								'b44: {
									v360 = (((v331 as u64)) as *const u32).read_unaligned();
									v361 = 8u32.wrapping_mul(v360);
									v363 = add_r(add_r(v330, splat(v361 as u32)), splat(20u32 as u32));
									v365 = add64(splat64(v147 as u64), cat_w(v363, R([vdupq_n_u32(0); 2])));
									v366 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v363, 1, v175, v366);
									v369 = eq64(v356, splat64((0i64 as i64) as u64));
									v370 = and_r(v175, v369);
									v371 = bic_r(v175, v369);
									v372 = any(&v370);
									if v372 {
										'b47: {
											v520 = eq64(v357, splat64((0i64 as i64) as u64));
											v521 = bic_r(v370, v520);
											v523 = bsl_r(v370, bsl_r(v521, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
											v524 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
											{ let c0: R<4> = splat64(v147 as u64); ia740fc9df220ccad(cx, fp.wrapping_add(33280), v370[0], v370[1], c0[0], c0[1], c0[2], c0[3], v144, v182[0], v182[1], v324[0], v324[1], v181[0], v181[1], v524[0], v524[1], v180[0], v180[1]) };
											v527 = ceq_r(v523, splat(1u32 as u32));
											v528 = and_r(v370, v527);
											v529 = bic_r(v370, v527);
											v530 = any(&v528);
											if v530 {
												i99dc9c4bcb887626(cx, fp.wrapping_add(33280), v528[0], v528[1], v147, v324[0], v324[1]);
												break 'b47;
											} else {
												break 'b47;
											}
										}
										v539 = any(&v529);
										if v539 {
											v541 = (((v331 as u64)) as *const u32).read_unaligned();
											v542 = 8u32.wrapping_mul(v541);
											v544 = add_r(add_r(v330, splat(v542 as u32)), splat(0u32 as u32));
											stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v544, 1, v529, splat(0u32 as u32));
											v548 = (((v331 as u64)) as *const u32).read_unaligned();
											v549 = 8u32.wrapping_mul(v548);
											v551 = add_r(add_r(v330, splat(v549 as u32)), splat(4u32 as u32));
											v553 = add64(splat64(v147 as u64), cat_w(v551, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v551, 1, v529, (lo::<2, 4>(v357)));
											v533 = v523;
											break 'b44;
										} else {
											v533 = v523;
											break 'b44;
										}
									} else {
										v533 = splat(0u32 as u32);
										break 'b44;
									}
								}
								v534 = any(&v371);
								if v534 {
									v558 = fla((fp as u64).wrapping_add(31232), 4);
									v626 = (fp as u64).wrapping_add(31232);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v371, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v371, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v560 = fla((fp as u64).wrapping_add(31488), 4);
									v627 = (fp as u64).wrapping_add(31488);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v371, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v371, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v562 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v563 = { let c0: R<4> = splat64(v147 as u64); let c1: R<4> = splat64(v144 as u64); ie59ede2e15235f2b(cx, fp.wrapping_add(33280), v371[0], v371[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v182[0], v182[1], v324[0], v324[1], v181[0], v181[1], v562[0], v562[1], v180[0], v180[1], true, v624, v626) };
									v564 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v565 = { let c0: R<4> = splat64(v147 as u64); let c1: R<4> = splat64(v144 as u64); ie59ede2e15235f2b(cx, fp.wrapping_add(33280), v371[0], v371[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v182[0], v182[1], v324[0], v324[1], v181[0], v181[1], v564[0], v564[1], v180[0], v180[1], false, v624, v627) };
									v566 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v567 = bsl_w(v371, v566, splat64((0i64 as i64) as u64));
									v568 = (((v331 as u64)) as *const u32).read_unaligned();
									v569 = 8u32.wrapping_mul(v568);
									v571 = add_r(add_r(v330, splat(v569 as u32)), splat(20u32 as u32));
									v573 = add64(splat64(v147 as u64), cat_w(v571, R([vdupq_n_u32(0); 2])));
									v574 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v571, 1, v371, v574);
									v576 = (((v331 as u64)) as *const u32).read_unaligned();
									v577 = 8u32.wrapping_mul(v576);
									v579 = add_r(add_r(v330, splat(v577 as u32)), splat(0u32 as u32));
									v581 = add64(splat64(v147 as u64), cat_w(v579, R([vdupq_n_u32(0); 2])));
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v579, 1, v371, (lo::<2, 4>(v356)));
									v584 = (((v331 as u64)) as *const u32).read_unaligned();
									v585 = 8u32.wrapping_mul(v584);
									v587 = add_r(add_r(v330, splat(v585 as u32)), splat(4u32 as u32));
									v589 = add64(splat64(v147 as u64), cat_w(v587, R([vdupq_n_u32(0); 2])));
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v587, 1, v371, (lo::<2, 4>(v357)));
									v592 = (((v331 as u64)) as *const u32).read_unaligned();
									v593 = 8u32.wrapping_mul(v592);
									v595 = add_r(add_r(v330, splat(v593 as u32)), splat(32u32 as u32));
									stg_u64_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v595, 1, v371, v567);
									v599 = (((v331 as u64)) as *const u32).read_unaligned();
									v600 = 8u32.wrapping_mul(v599);
									v602 = add_r(add_r(v330, splat(v600 as u32)), splat(40u32 as u32));
									v604 = add64(splat64(v147 as u64), cat_w(v602, R([vdupq_n_u32(0); 2])));
									v605 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									stg_u64_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v602, 1, v371, v605);
									v607 = (((v331 as u64)) as *const u32).read_unaligned();
									v608 = 8u32.wrapping_mul(v607);
									v610 = add_r(add_r(v330, splat(v608 as u32)), splat(24u32 as u32));
									v612 = add64(splat64(v147 as u64), cat_w(v610, R([vdupq_n_u32(0); 2])));
									v613 = (((v331 as u64)) as *const u32).read_unaligned();
									v614 = 8u32.wrapping_mul(v613);
									v616 = add_r(add_r(v330, splat(v614 as u32)), splat(24u32 as u32));
									v619 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v371, v616), 1);
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v610, 1, v371, orr_r(v619, splat(1u32 as u32)));
									(v275, v276, v277, v278) = (v356, v357, v567, v533);
									break 'b20;
								} else {
									(v275, v276, v277, v278) = (v356, v357, splat64((0i64 as i64) as u64), v533);
									break 'b20;
								}
							}
						}
					}
					v279 = i4592c0607ed6e6a2(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1]);
					v282 = add_r(v279, mul_r(splat(8u32 as u32), add_r(v180, splat(6u32 as u32))));
					v284 = add64(splat64(v144 as u64), cat_w(v282, R([vdupq_n_u32(0); 2])));
					v286 = cat_w((lo::<2, 4>(v275)), R([vdupq_n_u32(0); 2]));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v282, 1, v175, orr_r(v286, shl64(cat_w((lo::<2, 4>(v276)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)));
					v293 = i4592c0607ed6e6a2(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1]);
					v296 = add_r(v293, mul_r(splat(8u32 as u32), add_r(v180, splat(7u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v296, 1, v175, v277);
					v300 = i4592c0607ed6e6a2(cx, fp.wrapping_add(33280), v175[0], v175[1], v144, v170[0], v170[1]);
					v303 = add_r(v300, mul_r(splat(8u32 as u32), add_r(v180, splat(8u32 as u32))));
					v305 = add64(splat64(v144 as u64), cat_w(v303, R([vdupq_n_u32(0); 2])));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v303, 1, v175, cat_w(v278, R([vdupq_n_u32(0); 2])));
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

/// `wv_row_hash`, called.
pub(super) unsafe extern "C" fn i42a1b9f666ab6333(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let mut v1: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v27: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v70: u32;
	v1 = k;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24) = (v1, 0u32, v20);
	'l1: loop {
		'b6: {
			v25 = any(&v22);
			if v25 {
				v31 = add_r(a8, splat(8u32 as u32));
				v34 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v31), 1);
				v35 = if106d533df51d3ab(cx, fp.wrapping_add(11776), v22[0], v22[1], a1, a8[0], a8[1]);
				v36 = v35;
				v37 = bic_r(v22, v36);
				v41 = clt_r(splat(v23 as u32), sub_r(v34, bsl_r(v37, splat(0u32 as u32), splat(1u32 as u32))));
				v42 = and_r(v22, v41);
				v43 = any(&v42);
				if v43 {
					v46 = (fp as u64).wrapping_add(20224);
					v47 = (fp as u64).wrapping_add(57856);
					icdb71bb85820b513(cx, fp.wrapping_add(30208), v42[0], v42[1], a0, a1, a2, a3, a4, a5, a6, v46.wrapping_sub(v47));
					v50 = fla((fp as u64).wrapping_add(20224), 296);
					v51 = (l64(v50)[first(&v42) & 7] as u64);
					core::ptr::copy((v51 as u64) as *const u8, (v46 as u64) as *mut u8, 296);
					v57 = { let c0: R<2> = add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v23))) as u32)); ieba1eaf9c32e3ef1(cx, fp.wrapping_add(30208), v42[0], v42[1], v46, a7[0], a7[1], c0[0], c0[1]) };
					v58 = v57;
					v62 = bsl_r(v42, mul_r(eor_r(v24, (lo::<2, 4>(v58))), splat(2246822519u32 as u32)), v24);
					v67 = bsl_r(v42, mul_r(eor_r(v62, (lo::<2, 4>(shr64(v58, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v24);
					if v43 {
						v70 = v23.wrapping_add(1u32);
						(v22, v23, v24) = (v42, v70, v67);
						continue 'l1;
					} else {
						v27 = v67;
						break 'b6;
					}
				} else {
					v27 = v24;
					break 'b6;
				}
			} else {
				v27 = v24;
				break 'b6;
			}
		}
		return eor_r(v27, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v27.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	}
}

/// `wv_xtrace`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i42b3c1f3c8ac452a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: u32;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = 0i64;
		v33 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v40 = and_r(a2, splat(255u32 as u32));
		v42 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v44 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v46 = ceq_r(v44, splat(253u32 as u32));
		v47 = and_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = add_r(splat(4u32 as u32), v40);
			v52 = (((v35.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a1), v50)));
			v59 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v47, v56), 1);
			v61 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v59));
			v64 = ldg_u64_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v47, v61), 1);
			v65 = v64;
			(v68, v69) = (v47, v65);
			break 'b3;
		} else {
			(v68, v69) = (v11, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b8: {
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			'b9: {
				v74 = ceq_r(v44, splat(252u32 as u32));
				v75 = and_r(v70, v74);
				v76 = any(&v75);
				if v76 {
					v81 = add_r(splat(4u32 as u32), v40);
					v83 = (((v35.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v87 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v83 as u32), a1), v81)));
					v90 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v75, v87), 1);
					v92 = bsl_w(v75, cat_w(v90, R([vdupq_n_u32(0); 2])), v69);
					v93 = orr_r(v68, v75);
					(v96, v97) = (v93, v92);
					break 'b9;
				} else {
					(v96, v97) = (v68, v69);
					break 'b9;
				}
			}
			v98 = bic_r(v70, v96);
			v99 = any(&v98);
			if v99 {
				'b14: {
					v101 = v35.wrapping_add(324u64);
					v102 = (((v101 as u64)) as *const u32).read_unaligned();
					v106 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v102 as u32), a1), splat(0u32 as u32))));
					v109 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v98, v106), 1);
					v110 = ieeec6ce514dff585(cx, fp.wrapping_add(12800), v98[0], v98[1], v37, v109[0], v109[1], v40[0], v40[1]);
					v111 = add_r(v110, splat(4u32 as u32));
					v114 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v111), 1);
					v115 = i05ad92b8f2721b41(cx, fp.wrapping_add(12800), v98[0], v98[1], v39, v114[0], v114[1]);
					v116 = add_r(v110, splat(12u32 as u32));
					v118 = add64(splat64(v37 as u64), cat_w(v116, R([vdupq_n_u32(0); 2])));
					v119 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v116), 1);
					v123 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v124 = and_r(v98, v123);
					v125 = bic_r(v98, v123);
					v126 = any(&v124);
					if v126 {
						v130 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(12800), v124[0], v124[1], v39, a0.wrapping_add(200u64), v115[0], v115[1]);
						v133 = v130;
						break 'b14;
					} else {
						v133 = splat(v16 as u32);
						break 'b14;
					}
				}
				'b17: {
					v134 = bsl_r(v125, splat(4294967295u32 as u32), v133);
					v136 = cne_r(v134, splat(4294967295u32 as u32));
					v137 = and_r(v98, v136);
					v138 = any(&v137);
					if v138 {
						v140 = a0.wrapping_add(200u64);
						v141 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v140 as u64) as *const u8, (v141 as u64) as *mut u8, 56);
						v143 = (((v141 as u64)) as *const u64).read_unaligned();
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						v146 = add_r(splat(v145 as u32), v134);
						v150 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v137, v146), 4);
						v151 = if29bf7ac1a461212(cx, fp.wrapping_add(20992), v137[0], v137[1], a0, v150[0], v150[1]);
						v152 = add_r(splat(4u32 as u32), v40);
						v153 = (((v101 as u64)) as *const u32).read_unaligned();
						v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), a1), v152)));
						v160 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v137, v157), 1);
						v161 = i8cfc09f404f41556(cx, fp.wrapping_add(12800), v137[0], v137[1], v151[0], v151[1], v151[2], v151[3], v160[0], v160[1], v42[0], v42[1]);
						v162 = bsl_w(v137, v161, v97);
						v163 = orr_r(v96, v137);
						(v166, v167) = (v163, v162);
						break 'b17;
					} else {
						(v166, v167) = (v96, v97);
						break 'b17;
					}
				}
				v168 = bic_r(v98, v166);
				v169 = any(&v168);
				if v169 {
					'b22: {
						v171 = (((v101 as u64)) as *const u32).read_unaligned();
						v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v171 as u32), a1), splat(2u32 as u32))));
						v178 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v168, v175), 1);
						v179 = v178;
						v180 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v168, v116), 1);
						v183 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v180.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
						v184 = v183;
						v185 = and_r(v168, v184);
						v186 = any(&v185);
						if v186 {
							v189 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v185, v116), 1);
							v193 = bsl_r(v185, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v189.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), v183);
							v196 = v193;
							break 'b22;
						} else {
							v196 = v183;
							break 'b22;
						}
					}
					'b25: {
						v197 = v196;
						v198 = and_r(v168, v197);
						v200 = bsl_r(v198, sub_r(R([vdupq_n_u32(0); 2]), v179), v179);
						v201 = add_r(splat(4u32 as u32), v40);
						v202 = (((v101 as u64)) as *const u32).read_unaligned();
						v206 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v202 as u32), a1), v201)));
						v209 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v168, v206), 1);
						v210 = a0.wrapping_add(200u64);
						v211 = i86241acc8073d2db(cx, fp.wrapping_add(12800), v168[0], v168[1], v39, v210, v115[0], v115[1]);
						v213 = cne_r(and_r(v209, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v216 = and_r(v213, cne_r(v211, splat(4294967295u32 as u32)));
						v217 = and_r(v168, v216);
						v218 = any(&v217);
						if v218 {
							v220 = i7e632db4c6eaaab7(cx, fp.wrapping_add(12800), v217[0], v217[1], a0, v210, v211[0], v211[1], v209[0], v209[1], v42[0], v42[1]);
							v221 = bsl_w(v217, v220, v167);
							v222 = orr_r(v166, v217);
							(v225, v226) = (v222, v221);
							break 'b25;
						} else {
							(v225, v226) = (v166, v167);
							break 'b25;
						}
					}
					v227 = bic_r(v168, v225);
					v228 = any(&v227);
					if v228 {
						'b30: {
							v230 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v227, v116), 1);
							v232 = cne_r(and_r(v230, splat(536870912u32 as u32)), splat(0u32 as u32));
							v236 = and_r(v232, cne_r(and_r(v209, splat(1073741824u32 as u32)), splat(0u32 as u32)));
							v237 = and_r(v227, v236);
							v238 = any(&v237);
							if v238 {
								v241 = add_r(v110, splat(8u32 as u32));
								v244 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v237, v241), 1);
								v246 = ceq_r(v42, sub_r(v244, splat(1u32 as u32)));
								v249 = orr_r(v246, ceq_r(v209, splat(2147483647u32 as u32)));
								v250 = and_r(v237, v249);
								v251 = bsl_w(v250, splat64((0i64 as i64) as u64), v226);
								v252 = orr_r(v225, v250);
								v253 = bic_r(v237, v252);
								v255 = bsl_r(v253, sub_r(R([vdupq_n_u32(0); 2]), v200), v200);
								v257 = bsl_r(v253, and_r(v209, splat(1073741823u32 as u32)), v209);
								(v260, v261, v262, v263) = (v252, v255, v257, v251);
								break 'b30;
							} else {
								(v260, v261, v262, v263) = (v225, v200, v209, v226);
								break 'b30;
							}
						}
						v264 = bic_r(v227, v260);
						v265 = any(&v264);
						if v265 {
							v267 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v264, v116), 1);
							v270 = { let c0: R<2> = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v267.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)); i9eb6c95c85e1876d(cx, fp.wrapping_add(12800), v264[0], v264[1], a0, a1[0], a1[1], v115[0], v115[1], c0[0], c0[1], v261[0], v261[1]) };
							v271 = i9176daa2b2179cbc(cx, fp.wrapping_add(12800), v264[0], v264[1], a0, v39, v115[0], v115[1], v270[0], v270[1], v262[0], v262[1], v42[0], v42[1]);
							v272 = bsl_w(v264, v271, v263);
							v79 = v272;
							break 'b8;
						} else {
							v79 = v263;
							break 'b8;
						}
					} else {
						v79 = v226;
						break 'b8;
					}
				} else {
					v79 = v167;
					break 'b8;
				}
			} else {
				v79 = v97;
				break 'b8;
			}
		} else {
			v79 = v69;
			break 'b8;
		}
	}
	return v79;
}

/// `ic_data`, called.
#[inline]
pub(super) unsafe extern "C" fn i42c062d588453db8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `text_hex`, called.
pub(super) unsafe extern "C" fn i42e924d422c18ab2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v95: R<2>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v18);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = lda_u8(add64(a0, cat_w(v40, R([vdupq_n_u32(0); 2]))), v55);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 2]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<2, 4>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `cache_hash`, called.
pub(super) unsafe extern "C" fn i430f0037dedd57b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v39: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 2]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<2, 4>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = id8b520fa8fea28e1(cx, fp.wrapping_add(0), v4[0], v4[1], a0[0], a0[1], a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `merge_encruns_items_n`, called.
pub(super) unsafe extern "C" fn i433ea4bf787de0e9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i5e64a34832f4e649(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v2[0], v2[1], v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		if2c714872097bb09(cx, fp.wrapping_add(32768), v2[0], v2[1], v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v52 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v42 > 1u32)) {
					v56 = v42;
					break 'b6;
				} else {
					v56 = 1u32;
					break 'b6;
				}
			}
			v57 = v40.wrapping_mul(v56);
			v52 = v57;
			break 'b3;
		}
	}
	return v52;
}

/// `layer_part_rows`, called.
pub(super) unsafe extern "C" fn i433ebaddb22f51f0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	v1 = k;
	v14 = fla((fp as u64).wrapping_add(2816), 8);
	zrob((fp as u64).wrapping_add(2816), &v1, 8);
	v16 = add64(a0, splat64(44u64 as u64));
	v17 = lda_u32(v16, v1);
	stj_u32(v1, v17, |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(2820), 8);
	v20 = add64(a0, splat64(48u64 as u64));
	v21 = lda_u32(v20, v1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
	v24 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v25 = ceq_r(v24, splat(4294967295u32 as u32));
	v26 = v25;
	v27 = bic_r(v1, v26);
	v29 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v27), R([vdupq_n_u32(0); 2]));
	v31 = orr_r(v25, v29);
	v32 = and_r(v1, v31);
	v33 = fla((fp as u64).wrapping_add(4096), 8);
	v34 = add64(splat64(a2 as u64), v33);
	cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v32, 8);
	v36 = bic_r(v1, v32);
	v37 = any(&v36);
	if v37 {
		'b5: {
			v39 = id114421bb396d045(cx, fp.wrapping_add(4608), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3]);
			v41 = ceq_r(v39, splat(4294967295u32 as u32));
			v42 = and_r(v36, v41);
			v43 = any(&v42);
			if v43 {
				v46 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				stj_u32(v42, v46, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
				cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v42, 8);
				v49 = orr_r(v32, v42);
				v52 = v49;
				break 'b5;
			} else {
				v52 = v32;
				break 'b5;
			}
		}
		v53 = bic_r(v36, v52);
		v54 = any(&v53);
		if v54 {
			v56 = lda_u32(v16, v53);
			v57 = cat_w(v56, R([vdupq_n_u32(0); 2]));
			v58 = add64(a0, splat64(8u64 as u64));
			v59 = lda_u64(v58, v53);
			v60 = { let c0: R<2> = splat(4u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(6144), v53[0], v53[1], v59[0], v59[1], v59[2], v59[3], 0u32, v39[0], v39[1], c0[0], c0[1], 0u64) };
			v64 = add64(v57, cat_w((lo::<2, 4>(v60)), R([vdupq_n_u32(0); 2])));
			v65 = lda_u64(v58, v53);
			v66 = { let c0: R<2> = splat(2u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(6144), v53[0], v53[1], v65[0], v65[1], v65[2], v65[3], 0u32, v39[0], v39[1], c0[0], c0[1], 0u64) };
			v70 = add64(v64, cat_w((lo::<2, 4>(v66)), R([vdupq_n_u32(0); 2])));
			v71 = lda_u32(v20, v53);
			v74 = lt64(cat_w(v71, R([vdupq_n_u32(0); 2])), v64);
			v75 = and_r(v53, v74);
			v76 = lda_u32(v20, v75);
			v78 = bsl_w(v75, cat_w(v76, R([vdupq_n_u32(0); 2])), v64);
			v79 = lda_u32(v20, v53);
			v82 = lt64(cat_w(v79, R([vdupq_n_u32(0); 2])), v70);
			v83 = and_r(v53, v82);
			v84 = lda_u32(v20, v83);
			v86 = bsl_w(v83, cat_w(v84, R([vdupq_n_u32(0); 2])), v70);
			stj_u32(v53, (lo::<2, 4>(v78)), |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
			stj_u32(v53, (lo::<2, 4>(v86)), |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
			cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v53, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `work_of`, called.
pub(super) unsafe extern "C" fn i434a1a8a12465eae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v24: u32;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	v1 = k;
	v24 = (!63u32);
	v27 = add64(a0, splat64(((((623u32 & v24)) as u64)) as u64));
	v30 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	v31 = mul_r(splat(4u32 as u32), a1);
	v34 = and_r(add_r(add_r(splat(64u32 as u32), v31), splat(63u32 as u32)), splat(v24 as u32));
	v37 = and_r(add_r(add_r(v34, v31), splat(63u32 as u32)), splat(v24 as u32));
	v40 = and_r(add_r(add_r(v37, v31), splat(63u32 as u32)), splat(v24 as u32));
	v42 = mul_r(splat(4u32 as u32), add_r(v30, splat(1u32 as u32)));
	v45 = and_r(add_r(add_r(v40, v42), splat(63u32 as u32)), splat(v24 as u32));
	v48 = and_r(add_r(add_r(v45, v42), splat(63u32 as u32)), splat(v24 as u32));
	v51 = and_r(add_r(add_r(v48, v31), splat(63u32 as u32)), splat(v24 as u32));
	v54 = and_r(add_r(add_r(v51, v31), splat(63u32 as u32)), splat(v24 as u32));
	v57 = and_r(add_r(add_r(v54, v31), splat(63u32 as u32)), splat(v24 as u32));
	v59 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v62 = and_r(add_r(add_r(v57, v59), splat(63u32 as u32)), splat(v24 as u32));
	v65 = and_r(add_r(add_r(v62, v31), splat(63u32 as u32)), splat(v24 as u32));
	v68 = and_r(add_r(add_r(v65, v59), splat(63u32 as u32)), splat(v24 as u32));
	v69 = fla((fp as u64).wrapping_add(3072), 64);
	v70 = add64(splat64(a2 as u64), v69);
	stj_u64(v1, v27, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v30, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v34, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v37, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v40, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v45, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v48, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v54, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v57, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v62, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v65, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v68, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `merge_enckeys_items_inner`, called.
pub(super) unsafe extern "C" fn i435ac9da832701ff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v143 = ie0427ea21d491bb9(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `k0_pass_count_inner`, called.
pub(super) unsafe extern "C" fn i43694b31b7363649(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v10: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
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
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v188: u64;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v118: R<4>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v148: u32;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: u32;
	let mut v178: u32;
	let mut v182: R<2>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(54272);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(37376), v10[0], v10[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v10) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(37376), v10[0], v10[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(37376), v10[0], v10[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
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
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v106.0[r], v.0[r], o)); } }
					v111 = fla((fp as u64).wrapping_add(19968), 296);
					v112 = fla((fp as u64).wrapping_add(29440), 4);
					v188 = (fp as u64).wrapping_add(29440);
					v113 = { let c0: R<4> = splat64(v56 as u64); i78a998c952f2f4db(cx, fp.wrapping_add(37376), v106[0], v106[1], c0[0], c0[1], c0[2], c0[3], v71, v74, v97[0], v97[1], v111[0], v111[1], v111[2], v111[3], v188) };
					v114 = fla((fp as u64).wrapping_add(30208), 152);
					zrob((fp as u64).wrapping_add(30208), &v106, 152);
					zro(at((fp as u64).wrapping_add(30208), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 152)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(30244), 152);
					zro(at((fp as u64).wrapping_add(30244), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30244)).wrapping_add(j as u64 * 152)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(30280), 152);
					zro(at((fp as u64).wrapping_add(30280), iota(0), 152), &v106, 72);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(30280)).wrapping_add(j as u64 * 152)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(30352), 152);
					stj_u8(v106, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(30352)).wrapping_add(j as u64 * 152)) as *mut u8);
					v126 = fla((fp as u64).wrapping_add(30356), 152);
					stj_u32(v106, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30356)).wrapping_add(j as u64 * 152)) as *mut u8);
					v128 = ieaaade62a055d907(cx, fp.wrapping_add(37376), v106[0], v106[1], v111[0], v111[1], v111[2], v111[3], v114[0], v114[1], v114[2], v114[3], v113[0], v113[1], v109[0], v109[1], v109[2], v109[3]);
					v130 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v106[0], v106[1], v56, v130);
					v132 = (fp as u64).wrapping_add(37376);
					core::ptr::copy((v56 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
					v134 = (((v74 as u64)) as *const u64).read_unaligned();
					v136 = ifb64803d849ff25c(cx, fp.wrapping_add(44032), v106[0], v106[1], v132, ((v134 as u32)));
					v138 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v139 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v106[0], v106[1], v56, v138);
					v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v142 = (v141 as u32);
					if v107 {
						v145 = 0u32;
						'l12: loop {
							v148 = 428u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
							v152 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(v145 as u32))));
							v154 = add64(splat64(v131 as u64), cat_w(v152, R([vdupq_n_u32(0); 2])));
							v156 = ((v145 as u64)).wrapping_mul(4u64);
							v158 = ld_u32(((fp as u64).wrapping_add(30208).wrapping_add((v156 as u64))) as *const u8, iota(0), 152);
							{ let i = words2(v152); stj_u32(v106, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v107 {
								v168 = v145.wrapping_add(1u32);
								if v107 {
									if ((v168 < 9u32)) {
										v145 = v168;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v162 = cne_r(v128, splat(4294967295u32 as u32));
				v163 = and_r(v106, v162);
				v164 = any(&v163);
				if v164 {
					v178 = 428u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
					v182 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v182, 1, v163, splat(4294967295u32 as u32));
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

/// `clif_f16_parent`, called.
pub(super) unsafe extern "C" fn i4370be4ec11ce9ed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v23: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	v14 = i6b2bf42cb7e72276(cx, fp.wrapping_add(2048), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
	(v16, v17, v18, v19, v20) = (v3, v14, splat(0u32 as u32), splat(v13 as u32), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v30 = ne64(and_r(v17, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v31 = and_r(v16, v30);
				v32 = any(&v31);
				if v32 {
					v36 = cge_r(v18, splat(8u32 as u32));
					v37 = and_r(v31, v36);
					v38 = bsl_r(v37, splat(4294967295u32 as u32), v19);
					v39 = orr_r(v20, v37);
					v40 = bic_r(v31, v39);
					v41 = any(&v40);
					if v41 {
						v45 = bsl_r(v40, add_r(v18, splat(1u32 as u32)), v18);
						v47 = { let c0: R<2> = (lo::<2, 4>(v17)); i6b2bf42cb7e72276(cx, fp.wrapping_add(2048), v40[0], v40[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], c0[0], c0[1]) };
						v48 = bsl_w(v40, v47, v17);
						(v16, v17, v18, v19, v20) = (v40, v48, v45, v38, v39);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v40, v17, v18, v38, v39);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v3, v20);
		return bsl_r(v23, (lo::<2, 4>(v17)), v19);
	}
}

/// `cache_is_key`, called.
pub(super) unsafe extern "C" fn i4373aea033c39b88(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `consolidate_xpasses_inner`, called.
pub(super) unsafe extern "C" fn i43c21ec696afefae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	v56 = (fp as u64).wrapping_add(82944);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(66048), v5[0], v5[1], v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(66048), v5[0], v5[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(66048), v5[0], v5[1], v62);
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
					v110 = (fp as u64).wrapping_add(86016);
					i767a4e028e321af8(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v70, v73, true, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(69120);
					i7489e3539928ab5c(cx, fp.wrapping_add(66048), v105[0], v105[1], v117, v114[0], v114[1], v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v129);
					v132 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v133 = ifb64803d849ff25c(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v132);
					v134 = fla((fp as u64).wrapping_add(66048), 64);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79872);
					{ let c0: R<4> = splat64(v133 as u64); if90de104be2fec94(cx, fp.wrapping_add(66048), v105[0], v105[1], c0[0], c0[1], c0[2], c0[3], v108[0], v108[1], v108[2], v108[3], v138[0], v138[1], v140.wrapping_sub(v141)) };
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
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
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(66072), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(66072)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(66092), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(66092)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(68608), 16);
						stj_u64(v162, v168, |j| (((fp as u64).wrapping_add(68608).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v170, |j| (((fp as u64).wrapping_add(68608).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v172, |j| (((fp as u64).wrapping_add(68608).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(45056), 16);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(68608), &v162, 16);
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						i00945e56fc99d5e5(cx, fp.wrapping_add(66048), v162[0], v162[1], v180[0], v180[1], v180[2], v180[3], v124[0], v124[1], v124[2], v124[3], 24u32, v124[0], v124[1], v124[2], v124[3], v186, v128[0], v128[1], v185[0], v185[1], v96[0], v96[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 288);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(91136);
					{ let c0: R<4> = splat64(v130 as u64); ib624155ff5af1793(cx, fp.wrapping_add(66048), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v193.wrapping_sub(v194)) };
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(88064);
					{ let c0: R<4> = splat64(v130 as u64); iea53e4a807205d10(cx, fp.wrapping_add(66048), v163[0], v163[1], v139[0], v139[1], v139[2], v139[3], v192[0], v192[1], v192[2], v192[3], c0[0], c0[1], c0[2], c0[3], v198.wrapping_sub(v199)) };
					v202 = fla((fp as u64).wrapping_add(64000), 20);
					v203 = (fp as u64).wrapping_add(64000);
					v204 = (fp as u64).wrapping_add(75776);
					i7d9e44ef9245ee9c(cx, fp.wrapping_add(66048), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 20);
					v208 = fla((fp as u64).wrapping_add(64768), 20);
					v209 = (fp as u64).wrapping_add(64768);
					i7d9e44ef9245ee9c(cx, fp.wrapping_add(66048), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(64768).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					{ let c0: R<2> = sub_r(v96, v159); if234cdba211d1195(cx, fp.wrapping_add(66048), v163[0], v163[1], v197[0], v197[1], v197[2], v197[3], v124[0], v124[1], v124[2], v124[3], 32u32, v145[0], v145[1], v145[2], v145[3], v147[0], v147[1], v149[0], v149[1], v219[0], v219[1], c0[0], c0[1]) };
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

/// `po_joins`, called.
pub(super) unsafe extern "C" fn i43c3eab23a560e79(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v8: R<4>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i7cb47b1681b12f47(cx, fp.wrapping_add(12288), v3[0], v3[1], a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe extern "C" fn i43df3cf337b4b12a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i714a28c407b99ab6(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, a2, 3u32);
		v15 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) }); ia5e558a9d3066d08(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, a2, 4u32, c0[0], c0[1]) };
		v20 = { let c0: R<2> = mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)); id7b3e245c1b726b4(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v15[0], v15[1], c0[0], c0[1], 8u32) };
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

