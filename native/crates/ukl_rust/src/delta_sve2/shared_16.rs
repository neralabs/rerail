//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_head_window_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2b8345f874ebf429(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(33280), v17, v74.wrapping_sub(v75));
	v78 = fla((fp as u64).wrapping_add(7936), 176);
	v79 = (l64(v78)[first(&v17) & 7] as u64);
	core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v81 = ia215259217eebe44(cx, fp.wrapping_add(33280), v17, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = i6506bd37c82c5674(cx, fp.wrapping_add(33280), v17, v81);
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
				v129 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v128);
				v131 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v131);
				v134 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v134);
				v137 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v138 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v137);
				v140 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v140);
				v143 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v143);
				v146 = (((v89.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v147 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v146);
				v148 = (((v92 as u64)) as *const u32).read_unaligned();
				v150 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v152 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v155 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v154);
				v157 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v158 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v157);
				v160 = (((v89.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v161 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v124, v74, v160);
				v162 = (fp as u64).wrapping_add(22528);
				v163 = (fp as u64).wrapping_add(36864);
				i1c573199502ecbeb(cx, fp.wrapping_add(33280), v124, v89, v155, v158, 5u32, v150, 2u32, v161, v162.wrapping_sub(v163));
				v166 = fla((fp as u64).wrapping_add(22528), 56);
				v167 = (l64(v166)[first(&v124) & 7] as u64);
				core::ptr::copy((v167 as u64) as *const u8, (v162 as u64) as *mut u8, 56);
				v169 = fla((fp as u64).wrapping_add(26112), 24);
				v170 = i8b4343035ea04f63(cx, fp.wrapping_add(33280), v124, splat64(v74 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v162 as u64), splat64(v141 as u64), splat64(v144 as u64), v115, v148, v150, v169);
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
						v182 = i739db7f31ec694ef(cx, fp.wrapping_add(33280), v175, v144, v170);
						v183 = i739db7f31ec694ef(cx, fp.wrapping_add(33280), v175, v144, v170);
						v186 = add_r(v183, mul_r(splat(8u32 as u32), add_r(v180, splat(1u32 as u32))));
						v189 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v186), 1);
						v190 = v189;
						v192 = cat_w((lo::<2, 4>(v190)), R([vdupq_n_u32(0); 2]));
						v193 = icce5f73065342d9a(cx, fp.wrapping_add(33280), v175, v144, v170, 1u32);
						v196 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v193), 1);
						v199 = add64(v192, sx64(v196));
						v202 = cat_w((lo::<2, 4>(shr64(v190, (32u64 as u32) % 64))), R([vdupq_n_u32(0); 2]));
						v203 = icce5f73065342d9a(cx, fp.wrapping_add(33280), v175, v144, v170, 2u32);
						v206 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v203), 1);
						v209 = add64(v202, sx64(v206));
						v210 = i739db7f31ec694ef(cx, fp.wrapping_add(33280), v175, v144, v170);
						v213 = add_r(v210, mul_r(splat(8u32 as u32), add_r(v180, splat(5u32 as u32))));
						v216 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v213), 1);
						v218 = cat_w((lo::<2, 4>(v216)), R([vdupq_n_u32(0); 2]));
						v219 = i739db7f31ec694ef(cx, fp.wrapping_add(33280), v175, v144, v170);
						v222 = add_r(v219, mul_r(splat(8u32 as u32), add_r(v180, splat(2u32 as u32))));
						v225 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v222), 1);
						v226 = icce5f73065342d9a(cx, fp.wrapping_add(33280), v175, v144, v170, 3u32);
						v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v226), 1);
						v230 = i87bbdb05b810f19b(cx, fp.wrapping_add(33280), v175, v144, v229, v180, v181);
						v231 = icce5f73065342d9a(cx, fp.wrapping_add(33280), v175, v144, v170, 3u32);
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
								v267 = i413871207be60493(cx, fp.wrapping_add(33280), v175, v147, v144, v182, v266, v180);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v271 = and_r(v268, splat(if ((v152 == 5u32)) { u32::MAX } else { 0 }));
								v272 = and_r(v175, v271);
								v273 = any(&v272);
								if v273 {
									i7a403bbc7671e180(cx, fp.wrapping_add(33280), v272, v147, v267, (lo::<2, 4>(v225)));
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
									v320 = i35331ca46287dd31(cx, fp.wrapping_add(33280), v315, v147, v144, v182, v318, v180, (lo::<2, 4>(v225)));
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
								i6e0136715591cd3b(cx, fp.wrapping_add(33280), v175, v147, v324, v181, v325.wrapping_sub(v326));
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
									v350 = if55507c5f5b4ff23(cx, fp.wrapping_add(33280), v346, splat64(v147 as u64), v144, v182, v324, v181, v349, v180);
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
												v414 = ib770d676fbd796e7(cx, fp.wrapping_add(33280), v376, v144, v355, v180);
												v415 = lt64s(v356, v225);
												v417 = ceq_r(v415, R([vdupq_n_u32(0); 2]));
												v418 = and_r(v376, v417);
												v419 = any(&v418);
												if v419 {
													v422 = fla((fp as u64).wrapping_add(32256), 4);
													v625 = (fp as u64).wrapping_add(32256);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v418, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v418, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v424 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
													v425 = ia6563df01ff4f8d4(cx, fp.wrapping_add(33280), v418, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v424, v180, false, v624, v625);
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
														v458 = id0f7121f9f3e0c3b(cx, fp.wrapping_add(33280), v439, v147, v144, v182, v456, v180, v457);
														v459 = add_r(v458, splat(8u32 as u32));
														v460 = (((v331 as u64)) as *const u32).read_unaligned();
														v462 = 8u32.wrapping_mul(v460.wrapping_add(1u32));
														v463 = add_r(v459, splat(v462 as u32));
														v466 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v439, v463), 1);
														v469 = bsl_w(v439, add64(v357, cat_w(v466, R([vdupq_n_u32(0); 2]))), v357);
														ib57be01c09b255ed(cx, fp.wrapping_add(33280), v439, v147, v458);
														v471 = fla((fp as u64).wrapping_add(30464), 8);
														v472 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v473 = icdcf01f8f78f0ae5(cx, fp.wrapping_add(33280), v439, splat64(v147 as u64), v471, v472);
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
												v448 = id0f7121f9f3e0c3b(cx, fp.wrapping_add(33280), v376, v147, v144, v182, v446, v180, v447);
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
															v508 = i9d1f0ac7c0ba9b57(cx, fp.wrapping_add(33280), v493, splat64(v147 as u64), v505, v506, v507);
															{ let v = v508; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v493, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
															v510 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
															v511 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															ib909cf4be5977f31(cx, fp.wrapping_add(33280), v493, splat64(v147 as u64), v144, v182, v510, v180, v511, (lo::<2, 4>(v413)));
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
											i8d3b44576876aa06(cx, fp.wrapping_add(33280), v370, splat64(v147 as u64), v144, v182, v324, v181, v524, v180);
											v527 = ceq_r(v523, splat(1u32 as u32));
											v528 = and_r(v370, v527);
											v529 = bic_r(v370, v527);
											v530 = any(&v528);
											if v530 {
												i86a7334ec918a2ef(cx, fp.wrapping_add(33280), v528, v147, v324);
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
									v563 = ia6563df01ff4f8d4(cx, fp.wrapping_add(33280), v371, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v562, v180, true, v624, v626);
									v564 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v565 = ia6563df01ff4f8d4(cx, fp.wrapping_add(33280), v371, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v564, v180, false, v624, v627);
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
					v279 = i739db7f31ec694ef(cx, fp.wrapping_add(33280), v175, v144, v170);
					v282 = add_r(v279, mul_r(splat(8u32 as u32), add_r(v180, splat(6u32 as u32))));
					v284 = add64(splat64(v144 as u64), cat_w(v282, R([vdupq_n_u32(0); 2])));
					v286 = cat_w((lo::<2, 4>(v275)), R([vdupq_n_u32(0); 2]));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v282, 1, v175, orr_r(v286, shl64(cat_w((lo::<2, 4>(v276)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)));
					v293 = i739db7f31ec694ef(cx, fp.wrapping_add(33280), v175, v144, v170);
					v296 = add_r(v293, mul_r(splat(8u32 as u32), add_r(v180, splat(7u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v296, 1, v175, v277);
					v300 = i739db7f31ec694ef(cx, fp.wrapping_add(33280), v175, v144, v170);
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

/// `po_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2b9673a429ed4da8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v12 = clt_r(a2, splat(64u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v12);
		v15 = any(&v13);
		if v15 {
			v18 = lda_u64(add64(a1, splat64(16u64 as u64)), v13);
			v20 = lda_u32(add64(a1, splat64(56u64 as u64)), v13);
			v21 = add_r(v20, splat(1712u32 as u32));
			v26 = lda_u32_o(add64(v18, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v13);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v14);
		if v30 {
			v32 = lda_u64(a1, v14);
			v34 = ic3839b84e036458a(cx, fp.wrapping_add(11776), v14, a0, v32, add64(a1, splat64(72u64 as u64)), a2);
			v35 = bsl_r(v14, v34, v29);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v29;
			break 'b6;
		}
	}
	return v38;
}

/// `ch_pv_agg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2bcb2b7c90218572(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v12 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v17 = ceq_r(a3, splat(4294967294u32 as u32));
		v19 = orr_r(v17, ceq_r(a3, splat(4294967295u32 as u32)));
		v20 = v19;
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4200e37bbee83176(cx, fp.wrapping_add(9728), v21, a0, a1, a3);
			v26 = bsl_r(v21, ceq_r(v24, R([vdupq_n_u32(0); 2])), v19);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v19;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = and_r(v0, v30);
		v32 = bic_r(v0, v31);
		v33 = any(&v32);
		if v33 {
			v35 = i99e1724416cc1857(cx, fp.wrapping_add(17408), v32, a0, v16, a3, 2u32);
			v36 = i2569bb2f718c50a1(cx, fp.wrapping_add(9728), v32, a1, v12, v14, v35);
			v37 = bsl_r(v32, v36, splat(4294967295u32 as u32));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v40;
}

/// `chg_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2bf347ba9667516a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v3 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = ((a1 ^ a1.wrapping_shr(16u32 as u32))).wrapping_mul(2146121005u32);
	v19 = (v17 ^ v17.wrapping_shr(15u32 as u32));
	v20 = add64(a0, splat64(16u64 as u64));
	v21 = lda_u32(v20, v0);
	v23 = and_r(splat(v19 as u32), sub_r(v21, splat(1u32 as u32)));
	(v25, v26, v27, v28) = (v0, v23, splat(v11 as u32), v3);
	'l1: loop {
		'b4: {
			v29 = lda_u64(a0, v25);
			v30 = mul_r(splat(2u32 as u32), v26);
			v31 = add_r(v30, splat(1u32 as u32));
			v32 = add64(a0, splat64(8u64 as u64));
			v33 = lda_u32(v32, v25);
			v39 = lda_u32(add64(v29, cat_w(add_r(v33, mul_r(splat(4u32 as u32), add_r(splat(0u32 as u32), v31))), R([vdupq_n_u32(0); 2]))), v25);
			v41 = ceq_r(v39, splat(0u32 as u32));
			v42 = and_r(v25, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v27);
			v44 = orr_r(v28, v42);
			v45 = bic_r(v25, v44);
			v46 = any(&v45);
			if v46 {
				v48 = lda_u64(a0, v45);
				v49 = lda_u32(v32, v45);
				v55 = lda_u32(add64(v48, cat_w(add_r(v49, mul_r(splat(4u32 as u32), add_r(splat(0u32 as u32), v30))), R([vdupq_n_u32(0); 2]))), v45);
				v57 = ceq_r(v55, splat(a1 as u32));
				v58 = and_r(v45, v57);
				v60 = bsl_r(v58, sub_r(v39, splat(1u32 as u32)), v43);
				v61 = orr_r(v44, v58);
				(v64, v65) = (v61, v60);
				break 'b4;
			} else {
				(v64, v65) = (v44, v43);
				break 'b4;
			}
		}
		v66 = bic_r(v25, v64);
		v67 = any(&v66);
		if v67 {
			v69 = add_r(v26, splat(1u32 as u32));
			v70 = lda_u32(v20, v66);
			v72 = and_r(v69, sub_r(v70, splat(1u32 as u32)));
			if v67 {
				(v25, v26, v27, v28) = (v66, v72, v65, v64);
				continue 'l1;
			} else {
				return v65;
			}
		} else {
			return v65;
		}
	}
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2c3b2570a58c5406(cx: Cx) {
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
	i0c6f044aadaf12b8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2c7b4b67e4d882e0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_map_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2c81305fed8c8cf7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i8f9394fa71869824(cx, fp.wrapping_add(11264), v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let mut b = bits(&v45); let mut o = [0; 8]; if b != 0 { let a = l64(v43);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i0272b2186660461a(cx, fp.wrapping_add(11264), v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let mut b = bits(&v68); if b != 0 { let a = l64(v43); let xs = words2(a8);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
					continue 'l1;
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

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2c82eee40ddfd56e(cx: Cx) {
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
	i58bdc28987bd3dc1(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2cb47c007693320f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i6931f7c465917fd1(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `clif_t_hop`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2cba35bc4e34fc39(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	v0 = k;
	v10 = ceq_r(a3, splat(4294967295u32 as u32));
	v11 = bic_r(v0, v10);
	v13 = bsl_r(v11, add_r(a3, splat(1u32 as u32)), splat(4294967295u32 as u32));
	v14 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v18 = lt64(splat64(4294967295u64 as u64), add64(v14, cat_w(a4, R([vdupq_n_u32(0); 2]))));
	v19 = bic_r(v0, v18);
	v21 = bsl_r(v19, add_r(a3, a4), splat(4294967295u32 as u32));
	v23 = clt_r(v21, v13);
	v24 = bic_r(v0, v23);
	v25 = bsl_r(v24, v21, v13);
	v30 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v32 = clt_r(v25, splat(v30 as u32));
	v33 = bic_r(v0, v32);
	v34 = bsl_r(v33, splat(v30 as u32), v25);
	v36 = clt_r(v34, v13);
	v37 = bic_r(v0, v36);
	return bsl_r(v37, v34, v13);
}

/// `consolidate_ixplaces_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2d0bc9fd7d5dd45d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i96cda238d05002cd(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `work_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2d25a532137096d0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) {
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

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2dc278cf806bdd66(cx: Cx) {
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
	i99209c886fd4fe62(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2e1ae11b7b1f1fb7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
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
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v57);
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
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = (fp as u64).wrapping_add(19968);
				v105 = (fp as u64).wrapping_add(58880);
				i1823c025cb38e480(cx, fp.wrapping_add(38912), v100, v50, v65, v68, false, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v65.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v100, v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				v114 = (fp as u64).wrapping_add(35840);
				v115 = (fp as u64).wrapping_add(41984);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(38912), v100, v112, v109, v114.wrapping_sub(v115));
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v122 = (((v110 as u64)) as *const u32).read_unaligned();
				v123 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v100, v50, v122);
				v124 = ic7e6e43af4df6472(cx, fp.wrapping_add(38912), v100, v103, v109, v91);
				sta_u32_o(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v124)), R([vdupq_n_u32(0); 2]))), v100, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `intern_made_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2e56494a82ca7e92(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_xprobe`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2eae2d5da9a63e4e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v2: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: bool;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	(v17, v18, v19, v20, v21, v22, v23) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v24 = any(&v17);
			if v24 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v17);
				v42 = lda_u32(add64(v38, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v17);
				v43 = clt_r(splat(v18 as u32), v42);
				v46 = and_r(v43, clt_r(v19, splat(2u32 as u32)));
				v47 = and_r(v17, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = i4affa985f4d68392(cx, fp.wrapping_add(48640), v47, v52, a3, splat(v18 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = ica340621ce7e1d00(cx, fp.wrapping_add(48640), v56, a0, a1, a2, splat(v18 as u32));
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 2])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v19, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v20);
									v85 = i1b5832006129194c(cx, fp.wrapping_add(48640), v73, a0, a1, a2, splat(v18 as u32));
									v86 = bsl_w(v73, v85, v21);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v20, v21);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v22);
									v94 = i1b5832006129194c(cx, fp.wrapping_add(48640), v74, a0, a1, a2, splat(v18 as u32));
									v95 = bsl_w(v74, v94, v23);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v22, v23);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v19, splat(1u32 as u32)), v19);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v19, v20, v21, v22, v23);
							break 'b17;
						}
					}
					if v48 {
						v103 = v18.wrapping_add(1u32);
						(v17, v18, v19, v20, v21, v22, v23) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v26, v27, v28, v29, v30) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
					break 'b6;
				}
			} else {
				(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
				break 'b6;
			}
		}
		'b12: {
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				v106 = (fp as u64).wrapping_add(11776);
				v107 = (fp as u64).wrapping_add(67072);
				i03a8f3bba63350a2(cx, fp.wrapping_add(48640), v2, a0, a4, v106.wrapping_sub(v107));
				break 'b12;
			} else {
				v111 = (fp as u64).wrapping_add(11776);
				v112 = (fp as u64).wrapping_add(67072);
				i0fe57e9ecf0dca34(cx, fp.wrapping_add(48640), v2, v31, a4, v111.wrapping_sub(v112));
				break 'b12;
			}
		}
		v116 = fla((fp as u64).wrapping_add(12080), 384);
		stj_u32(v2, v26, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 384)) as *mut u8);
		v118 = fla((fp as u64).wrapping_add(12056), 384);
		v119 = cat_w(v27, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v119, shl64(cat_w(v28, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 384)) as *mut u8);
		v124 = fla((fp as u64).wrapping_add(12040), 384);
		stj_u64(v2, v29, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 384)) as *mut u8);
		v126 = fla((fp as u64).wrapping_add(12048), 384);
		stj_u64(v2, v30, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 384)) as *mut u8);
		v128 = fla((fp as u64).wrapping_add(11776), 384);
		v129 = fla((fp as u64).wrapping_add(36352), 384);
		cpyb((fp as u64).wrapping_add(36352).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(11776), &v2, 384);
		return ;
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2ebc8dd64660c3f8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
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
			v21 = lda_u32_o(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32_o(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i903a88d204c4038d(cx, fp.wrapping_add(0), v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `sk_register`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2ed3d9523217ab37(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v33: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = a0.wrapping_add(51536u64);
			v19 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), splat(v13 as u32)), splat(1u32 as u32));
			v23 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v19.0[r], v12.0[r]); r += 1; } R(_o) };
			v25 = cgt_r(v23, splat(0u32 as u32));
			v26 = and_r(v12, v25);
			v28 = bsl_r(v26, splat(((v13 as u8)) as u32), v14);
			v29 = orr_r(v15, v26);
			v30 = bic_r(v12, v29);
			v31 = any(&v30);
			if v31 {
				v36 = v13.wrapping_sub(1u32);
				if v31 {
					if ((v36 > 0u32)) {
						(v12, v13, v14, v15) = (v30, v36, v28, v29);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = bic_r(v1, v29);
		return bsl_r(v33, splat(0u8 as u32), v28);
	}
}

/// `src_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2ef2f944f0165310(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<4>;
	let mut v28: R<4>;
	let mut v16: R<4>;
	let mut v43: u64;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i22e3f1dab6bcb690(cx, fp.wrapping_add(13824), v1, v9, a1, a2);
			v28 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7424), 4);
				v43 = (fp as u64).wrapping_add(7424);
				v17 = fla((fp as u64).wrapping_add(7680), 1);
				v18 = (fp as u64).wrapping_add(7936);
				v19 = (fp as u64).wrapping_add(30208);
				ib0ed004b5ed395a3(cx, fp.wrapping_add(13824), v1, splat64(a0 as u64), a1, v43, v17, v18.wrapping_sub(v19));
				v22 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v23 = v22;
				v24 = and_r(v1, v23);
				v25 = bic_r(v1, v23);
				v26 = any(&v24);
				if v26 {
					v30 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v31 = icec9e021feeb19c0(cx, fp.wrapping_add(13824), v24, a0, v11, v30, a2);
					v34 = v31;
					break 'b6;
				} else {
					v34 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v35 = any(&v25);
			if v35 {
				v37 = fla((fp as u64).wrapping_add(7936), 80);
				v38 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v39 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(13824), v25, v37, v38, a2);
				v40 = bsl_w(v25, v39, v34);
				v28 = v40;
				break 'b3;
			} else {
				v28 = v34;
				break 'b3;
			}
		}
	}
	return v28;
}

/// `span_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2f1fbdff4a0ad4cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `wave_head_room`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2f48cbe473c8d979(cx: Cx) {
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
	iaacd6585c23da5ee(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2f8743990bd31510(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v95: bool;
	let mut v102: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v100: R<2>;
	let mut v123: bool;
	let mut v128: R<2>;
	'b5: {
		v6 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v28 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = ia57da42c6cf9bd27(cx, fp.wrapping_add(6144), v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32_o(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 2]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32_o(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 2]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<2, 4>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 2]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<2, 4>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i6f623b3de7173914(cx, fp.wrapping_add(7680), v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v109 = bsl_r(v64, ceq_r((lo::<2, 4>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i6f623b3de7173914(cx, fp.wrapping_add(7680), v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let mut b = bits(&v39); if b != 0 { let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

