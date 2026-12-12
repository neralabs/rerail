//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_window_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i317d8114f8ef2667(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v17: R<1>;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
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
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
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
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: bool;
	let mut v241: bool;
	let mut v239: bool;
	let mut v246: bool;
	let mut v244: bool;
	let mut v249: R<1>;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v263: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v305: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: u64;
	let mut v326: u64;
	let mut v329: R<2>;
	let mut v624: u64;
	let mut v330: R<1>;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v383: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v395: R<2>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<2>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v360: u32;
	let mut v361: u32;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v422: R<2>;
	let mut v625: u64;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v533: R<1>;
	let mut v456: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v462: u32;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<2>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v534: bool;
	let mut v479: R<1>;
	let mut v480: u32;
	let mut v482: u32;
	let mut v483: R<1>;
	let mut v485: R<2>;
	let mut v539: bool;
	let mut v558: R<2>;
	let mut v626: u64;
	let mut v560: R<2>;
	let mut v627: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: u32;
	let mut v569: u32;
	let mut v571: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v576: u32;
	let mut v577: u32;
	let mut v579: R<1>;
	let mut v581: R<2>;
	let mut v584: u32;
	let mut v585: u32;
	let mut v587: R<1>;
	let mut v589: R<2>;
	let mut v592: u32;
	let mut v593: u32;
	let mut v595: R<1>;
	let mut v599: u32;
	let mut v600: u32;
	let mut v602: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v607: u32;
	let mut v608: u32;
	let mut v610: R<1>;
	let mut v612: R<2>;
	let mut v613: u32;
	let mut v614: u32;
	let mut v616: R<1>;
	let mut v619: R<1>;
	let mut v490: bool;
	let mut v541: u32;
	let mut v542: u32;
	let mut v544: R<1>;
	let mut v548: u32;
	let mut v549: u32;
	let mut v551: R<1>;
	let mut v553: R<2>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v498: R<2>;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v517: R<2>;
	v17 = k;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (fp as u64).wrapping_add(7936);
	v75 = (fp as u64).wrapping_add(50176);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(33280), v17, v74.wrapping_sub(v75));
	v78 = fla((fp as u64).wrapping_add(7936), 176);
	v79 = (l64(v78)[first(&v17) & 7] as u64);
	core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v81 = i1589d6829c219f01(cx, fp.wrapping_add(33280), v17, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = i31c96e1c255d59d3(cx, fp.wrapping_add(33280), v17, v81);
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
				v129 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v128);
				v131 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v131);
				v134 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v134);
				v137 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v137);
				v140 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v140);
				v143 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v143);
				v146 = (((v89.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v147 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v146);
				v148 = (((v92 as u64)) as *const u32).read_unaligned();
				v150 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v152 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v155 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v154);
				v157 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v158 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v157);
				v160 = (((v89.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v161 = i3da52405010071fc(cx, fp.wrapping_add(33280), v124, v74, v160);
				v162 = (fp as u64).wrapping_add(22528);
				v163 = (fp as u64).wrapping_add(36864);
				i457f0031d8d30ec0(cx, fp.wrapping_add(33280), v124, v89, v155, v158, 5u32, v150, 2u32, v161, v162.wrapping_sub(v163));
				v166 = fla((fp as u64).wrapping_add(22528), 56);
				v167 = (l64(v166)[first(&v124) & 7] as u64);
				core::ptr::copy((v167 as u64) as *const u8, (v162 as u64) as *mut u8, 56);
				v169 = fla((fp as u64).wrapping_add(26112), 24);
				v170 = i40eb73da19420cfd(cx, fp.wrapping_add(33280), v124, splat64(v74 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v162 as u64), splat64(v141 as u64), splat64(v144 as u64), v115, v148, v150, v169);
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
						v182 = i26e04a302bdbed28(cx, fp.wrapping_add(33280), v175, v144, v170);
						v183 = i26e04a302bdbed28(cx, fp.wrapping_add(33280), v175, v144, v170);
						v186 = add_r(v183, mul_r(splat(8u32 as u32), add_r(v180, splat(1u32 as u32))));
						v189 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v186), 1);
						v190 = v189;
						v192 = cat_w((lo::<1, 2>(v190)), R([vdupq_n_u32(0); 1]));
						v193 = i880dff7f0b7596bd(cx, fp.wrapping_add(33280), v175, v144, v170, 1u32);
						v196 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v193), 1);
						v199 = add64(v192, sx64(v196));
						v202 = cat_w((lo::<1, 2>(shr64(v190, (32u64 as u32) % 64))), R([vdupq_n_u32(0); 1]));
						v203 = i880dff7f0b7596bd(cx, fp.wrapping_add(33280), v175, v144, v170, 2u32);
						v206 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v203), 1);
						v209 = add64(v202, sx64(v206));
						v210 = i26e04a302bdbed28(cx, fp.wrapping_add(33280), v175, v144, v170);
						v213 = add_r(v210, mul_r(splat(8u32 as u32), add_r(v180, splat(5u32 as u32))));
						v216 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v213), 1);
						v218 = cat_w((lo::<1, 2>(v216)), R([vdupq_n_u32(0); 1]));
						v219 = i26e04a302bdbed28(cx, fp.wrapping_add(33280), v175, v144, v170);
						v222 = add_r(v219, mul_r(splat(8u32 as u32), add_r(v180, splat(2u32 as u32))));
						v225 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v222), 1);
						v226 = i880dff7f0b7596bd(cx, fp.wrapping_add(33280), v175, v144, v170, 3u32);
						v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v226), 1);
						v230 = ie9025f2433f7c13d(cx, fp.wrapping_add(33280), v175, v144, v229, v180, v181);
						v231 = i880dff7f0b7596bd(cx, fp.wrapping_add(33280), v175, v144, v170, 3u32);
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
								v267 = ie9ea12af6cd7fd3a(cx, fp.wrapping_add(33280), v175, v147, v144, v182, v266, v180);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v271 = and_r(v268, splat(if ((v152 == 5u32)) { u32::MAX } else { 0 }));
								v272 = and_r(v175, v271);
								v273 = any(&v272);
								if v273 {
									ia14cd9041b29deba(cx, fp.wrapping_add(33280), v272, v147, v267, (lo::<1, 2>(v225)));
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
									v320 = i878e1c101a4f3853(cx, fp.wrapping_add(33280), v315, v147, v144, v182, v318, v180, (lo::<1, 2>(v225)));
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
								i90ec9d2c8287e219(cx, fp.wrapping_add(33280), v175, v147, v324, v181, v325.wrapping_sub(v326));
								v329 = fla((fp as u64).wrapping_add(30976), 4);
								v624 = (fp as u64).wrapping_add(30976);
								v330 = add_r(v324, splat(8u32 as u32));
								v331 = v147.wrapping_add(384u64);
								v332 = (((v331 as u64)) as *const u32).read_unaligned();
								v333 = 8u32.wrapping_mul(v332);
								v335 = add_r(add_r(v330, splat(v333 as u32)), splat(20u32 as u32));
								v338 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v175, v335), 1);
								{ let v = v338; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v175, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v340 = sub64(v199, v218);
								v341 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v345 = lt64s(v340, sub64(cat_w(v341, R([vdupq_n_u32(0); 1])), v340));
								v346 = and_r(v175, v345);
								v347 = any(&v346);
								if v347 {
									v349 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v350 = iecda8980766bb0ee(cx, fp.wrapping_add(33280), v346, splat64(v147 as u64), v144, v182, v324, v181, v349, v180);
									{ let v = v350; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v346, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
												{ let v: R<2> = v395; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v376, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v376, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
												v397 = mul_r(splat(4u32 as u32), v381);
												v400 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32))));
												v403 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v400), 1);
												v404 = cat_w(v403, R([vdupq_n_u32(0); 1]));
												v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(1u32 as u32))));
												v410 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v407), 1);
												v413 = add64(v404, sx64(v410));
												v414 = i9d950ad87cdac007(cx, fp.wrapping_add(33280), v376, v144, v355, v180);
												v415 = lt64s(v356, v225);
												v417 = ceq_r(v415, R([vdupq_n_u32(0); 1]));
												v418 = and_r(v376, v417);
												v419 = any(&v418);
												if v419 {
													v422 = fla((fp as u64).wrapping_add(32256), 4);
													v625 = (fp as u64).wrapping_add(32256);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v418, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v418, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
													v424 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
													v425 = i140a17076a4d8334(cx, fp.wrapping_add(33280), v418, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v424, v180, false, v624, v625);
													v426 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v427 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v429 = ceq_r(v181, splat(3u32 as u32));
													v430 = bic_r(v418, v429);
													v432 = and_r(lt64s(v426, v427), splat(1));
													v437 = bsl_r(v418, cne_r(bsl_r(v430, and_r(lt64s(v427, v426), splat(1)), v432), R([vdupq_n_u32(0); 1])), v415);
													v438 = v437;
													v439 = and_r(v418, v438);
													v440 = any(&v439);
													if v440 {
														v456 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
														v457 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
														v458 = i6cf34975014ca0da(cx, fp.wrapping_add(33280), v439, v147, v144, v182, v456, v180, v457);
														v459 = add_r(v458, splat(8u32 as u32));
														v460 = (((v331 as u64)) as *const u32).read_unaligned();
														v462 = 8u32.wrapping_mul(v460.wrapping_add(1u32));
														v463 = add_r(v459, splat(v462 as u32));
														v466 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v439, v463), 1);
														v469 = bsl_w(v439, add64(v357, cat_w(v466, R([vdupq_n_u32(0); 1]))), v357);
														i615a02bdb549af17(cx, fp.wrapping_add(33280), v439, v147, v458);
														v471 = fla((fp as u64).wrapping_add(30464), 8);
														v472 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														v473 = ib3c8d55e39be1a27(cx, fp.wrapping_add(33280), v439, splat64(v147 as u64), v471, v472);
														{ let v = v473; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v439, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
												v447 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
												v448 = i6cf34975014ca0da(cx, fp.wrapping_add(33280), v376, v147, v144, v182, v446, v180, v447);
												v451 = and_r(v443, cne_r(v448, splat(4294967295u32 as u32)));
												v452 = and_r(v376, v451);
												v453 = bic_r(v376, v451);
												v454 = any(&v452);
												if v454 {
													v479 = add_r(v448, splat(8u32 as u32));
													v480 = (((v331 as u64)) as *const u32).read_unaligned();
													v482 = 8u32.wrapping_mul(v480.wrapping_add(1u32));
													v483 = add_r(v479, splat(v482 as u32));
													v485 = add64(splat64(v147 as u64), cat_w(v483, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v483); stj_u32(v452, (lo::<1, 2>(v413)), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
															v506 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]);
															v507 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															v508 = ic961a940f06ec964(cx, fp.wrapping_add(33280), v493, splat64(v147 as u64), v505, v506, v507);
															{ let v = v508; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v493, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
															v510 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
															v511 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															i8552b0d900e3648f(cx, fp.wrapping_add(33280), v493, splat64(v147 as u64), v144, v182, v510, v180, v511, (lo::<1, 2>(v413)));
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
									v365 = add64(splat64(v147 as u64), cat_w(v363, R([vdupq_n_u32(0); 1])));
									v366 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]);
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
											i167a7628bd0aa4a2(cx, fp.wrapping_add(33280), v370, splat64(v147 as u64), v144, v182, v324, v181, v524, v180);
											v527 = ceq_r(v523, splat(1u32 as u32));
											v528 = and_r(v370, v527);
											v529 = bic_r(v370, v527);
											v530 = any(&v528);
											if v530 {
												i8a10136d71664948(cx, fp.wrapping_add(33280), v528, v147, v324);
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
											v553 = add64(splat64(v147 as u64), cat_w(v551, R([vdupq_n_u32(0); 1])));
											stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v551, 1, v529, (lo::<1, 2>(v357)));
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
									{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v371, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v371, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
									v560 = fla((fp as u64).wrapping_add(31488), 4);
									v627 = (fp as u64).wrapping_add(31488);
									{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v371, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v371, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
									v562 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v563 = i140a17076a4d8334(cx, fp.wrapping_add(33280), v371, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v562, v180, true, v624, v626);
									v564 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v565 = i140a17076a4d8334(cx, fp.wrapping_add(33280), v371, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v564, v180, false, v624, v627);
									v566 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v567 = bsl_w(v371, v566, splat64((0i64 as i64) as u64));
									v568 = (((v331 as u64)) as *const u32).read_unaligned();
									v569 = 8u32.wrapping_mul(v568);
									v571 = add_r(add_r(v330, splat(v569 as u32)), splat(20u32 as u32));
									v573 = add64(splat64(v147 as u64), cat_w(v571, R([vdupq_n_u32(0); 1])));
									v574 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v571, 1, v371, v574);
									v576 = (((v331 as u64)) as *const u32).read_unaligned();
									v577 = 8u32.wrapping_mul(v576);
									v579 = add_r(add_r(v330, splat(v577 as u32)), splat(0u32 as u32));
									v581 = add64(splat64(v147 as u64), cat_w(v579, R([vdupq_n_u32(0); 1])));
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v579, 1, v371, (lo::<1, 2>(v356)));
									v584 = (((v331 as u64)) as *const u32).read_unaligned();
									v585 = 8u32.wrapping_mul(v584);
									v587 = add_r(add_r(v330, splat(v585 as u32)), splat(4u32 as u32));
									v589 = add64(splat64(v147 as u64), cat_w(v587, R([vdupq_n_u32(0); 1])));
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v587, 1, v371, (lo::<1, 2>(v357)));
									v592 = (((v331 as u64)) as *const u32).read_unaligned();
									v593 = 8u32.wrapping_mul(v592);
									v595 = add_r(add_r(v330, splat(v593 as u32)), splat(32u32 as u32));
									stg_u64_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v595, 1, v371, v567);
									v599 = (((v331 as u64)) as *const u32).read_unaligned();
									v600 = 8u32.wrapping_mul(v599);
									v602 = add_r(add_r(v330, splat(v600 as u32)), splat(40u32 as u32));
									v604 = add64(splat64(v147 as u64), cat_w(v602, R([vdupq_n_u32(0); 1])));
									v605 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									stg_u64_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v602, 1, v371, v605);
									v607 = (((v331 as u64)) as *const u32).read_unaligned();
									v608 = 8u32.wrapping_mul(v607);
									v610 = add_r(add_r(v330, splat(v608 as u32)), splat(24u32 as u32));
									v612 = add64(splat64(v147 as u64), cat_w(v610, R([vdupq_n_u32(0); 1])));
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
					v279 = i26e04a302bdbed28(cx, fp.wrapping_add(33280), v175, v144, v170);
					v282 = add_r(v279, mul_r(splat(8u32 as u32), add_r(v180, splat(6u32 as u32))));
					v284 = add64(splat64(v144 as u64), cat_w(v282, R([vdupq_n_u32(0); 1])));
					v286 = cat_w((lo::<1, 2>(v275)), R([vdupq_n_u32(0); 1]));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v282, 1, v175, orr_r(v286, shl64(cat_w((lo::<1, 2>(v276)), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)));
					v293 = i26e04a302bdbed28(cx, fp.wrapping_add(33280), v175, v144, v170);
					v296 = add_r(v293, mul_r(splat(8u32 as u32), add_r(v180, splat(7u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v296, 1, v175, v277);
					v300 = i26e04a302bdbed28(cx, fp.wrapping_add(33280), v175, v144, v170);
					v303 = add_r(v300, mul_r(splat(8u32 as u32), add_r(v180, splat(8u32 as u32))));
					v305 = add64(splat64(v144 as u64), cat_w(v303, R([vdupq_n_u32(0); 1])));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v303, 1, v175, cat_w(v278, R([vdupq_n_u32(0); 1])));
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

/// `delta_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31c96e1c255d59d3(cx: &Cx, fp: *mut u8, k: R<1>, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `sk_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31dcce03328b5163(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v98: i64;
	let mut v100: u64;
	let mut v103: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: u64;
	let mut v117: u32;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v118: u64;
	let mut v127: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v222: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: i64;
	let mut v175: u32;
	let mut v227: u32;
	let mut v154: u64;
	let mut v155: i64;
	let mut v177: u64;
	let mut v178: u8;
	let mut v228: u64;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v159: i64;
	let mut v160: i64;
	let mut v187: u32;
	let mut v236: u32;
	let mut v246: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v165: u32;
	let mut v263: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v168: u64;
	let mut v169: u64;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v299: R<1>;
	let mut v286: u32;
	let mut v271: i64;
	let mut v302: bool;
	let mut v277: bool;
	let mut v280: i64;
	let mut v307: u32;
	let mut v309: u64;
	let mut v310: u8;
	let mut v319: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = i020a3a000bdafbcf(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
		v40 = lo::<1, 2>(shr64(v38, (56u64 as u32) % 64));
		v42 = orr_r(shl64(v38, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v44, v45, v46) = (v11, v42, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v47 = any(&v44);
				if v47 {
					v62 = eq64(and_r(v45, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v63 = and_r(v44, v62);
					v64 = any(&v63);
					if v64 {
						v68 = bsl_w(v63, shl64(v45, (1u64 as u32) % 64), v45);
						v70 = bsl_r(v63, add_r(v46, splat(1u32 as u32)), v46);
						(v44, v45, v46) = (v63, v68, v70);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v49 = add_r(v46, splat(1u32 as u32));
				v50 = a0.wrapping_add(80u64);
				v52 = add64(splat64(v50 as u64), cat_w(v40, R([vdupq_n_u32(0); 1])));
				v53 = ld_u8((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v11, v40), 1);
				v56 = cgt_r(v49, v53);
				v57 = and_r(v11, v56);
				v58 = any(&v57);
				if v58 {
					{ let i = words1(v40); stj_u8(v57, and_r(v49, splat(0xff)), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v77 = a0.wrapping_add(8u64);
				v78 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v78 == 3u64)) {
					v81 = a0.wrapping_add(51536u64);
					v82 = mul_r(v40, splat(32u32 as u32));
					v84 = clt_r(v49, splat(32u32 as u32));
					v85 = bic_r(v11, v84);
					v88 = sub_r(add_r(v82, bsl_r(v85, splat(32u32 as u32), v49)), splat(1u32 as u32));
					v91 = add64(splat64(v81 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v92 = (a2 as u32);
					v93 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v81 as u64))) as *const u32, v88.0[r], v11.0[r]) }]);
					{ let i = words1(v88); stj_u32(v11, add_r(v93, splat(v92 as u32)), |j| ((0u64.wrapping_add((v81 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v98 = (a2 as i64);
			i3e50a8bdaef9376f(cx, fp.wrapping_add(3072), v11, a0, v38, v98);
			v100 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v100.wrapping_add(a2));
			v103 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v103 == 2u64)) {
				v106 = ib4989d12c4473453(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
				v107 = v106;
				v108 = and_r(v11, v107);
				v109 = bic_r(v11, v108);
				v110 = any(&v109);
				if v110 {
					'b28: {
						if v110 {
							v117 = 0u32;
							'l27: loop {
								v118 = a0.wrapping_add(51536u64);
								(((v118.wrapping_add((((v117 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v110 {
									v127 = v117.wrapping_add(1u32);
									if v110 {
										if ((v127 < 8192u32)) {
											v117 = v127;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v110 {
							v146 = a0.wrapping_add(48u64);
							v147 = (((v146 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v147)) {
								v135 = 0u32;
								'l47: loop {
									'b62: {
										v136 = a0.wrapping_add(18768u64);
										v139 = v136.wrapping_add((((v135 as u64)).wrapping_mul(16u64)));
										v140 = v139.wrapping_add(0u64);
										v141 = (((v140 as u64)) as *const i64).read_unaligned();
										if ((v141 != (-1i64 as i64))) {
											v154 = v139.wrapping_add(8u64);
											v155 = (((v154 as u64)) as *const i64).read_unaligned();
											if ((v155 > (0i64 as i64))) {
												v159 = (((v140 as u64)) as *const i64).read_unaligned();
												v160 = (((v154 as u64)) as *const i64).read_unaligned();
												ic90b0f01c0ce8480(cx, fp.wrapping_add(3072), v109, a0, v159, ((v160 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v110 {
										v165 = v135.wrapping_add(1u32);
										if v110 {
											v168 = (v165 as u64);
											v169 = (((v146 as u64)) as *const u64).read_unaligned();
											if ((v168 < v169)) {
												v135 = v165;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						if0e305a69b85395c(cx, fp.wrapping_add(3072), v109, a0, a1, a2);
						if v110 {
							v175 = 0u32;
							'l55: loop {
								v177 = v50.wrapping_add(((v175 as u64)));
								v178 = id477045bfe6b41d1(cx, fp.wrapping_add(4096), v109, a0, v175);
								(((v177 as u64)) as *mut u8).write_unaligned(v178);
								if v110 {
									v187 = v175.wrapping_add(1u32);
									if v110 {
										if ((v187 < 256u32)) {
											v175 = v187;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					(((v77 as u64)) as *mut u64).write_unaligned(3u64);
					(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v112 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v112 == 1u64)) {
					v195 = i4852d2f9b594ef61(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
					v196 = v195;
					v197 = and_r(v11, v196);
					v198 = bic_r(v11, v197);
					v199 = any(&v198);
					if v199 {
						'b37: {
							v204 = ge64s(a1, splat64((0i64 as i64) as u64));
							v206 = and_r(v204, lt64(v37, splat64(4294967296u64 as u64)));
							v207 = v206;
							v208 = and_r(v198, v207);
							v210 = (((base_on(&v208, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v213 = and_r(v206, splat(if ((v210 < 1024u64)) { u32::MAX } else { 0 }));
							v214 = and_r(v198, v213);
							v215 = bic_r(v198, v213);
							v216 = any(&v214);
							if v216 {
								i04c34db089ef8fd6(cx, fp.wrapping_add(3072), v214, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v222 = any(&v215);
							if v222 {
								if v222 {
									v227 = 0u32;
									'l57: loop {
										v228 = a0.wrapping_add(51536u64);
										(((v228.wrapping_add((((v227 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v222 {
											v236 = v227.wrapping_add(1u32);
											if v222 {
												if ((v236 < 8192u32)) {
													v227 = v236;
													continue 'l57;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v199 {
								(v244, v245) = (v198, 0u32);
								'l67: loop {
									'b85: {
										v246 = a0.wrapping_add(2384u64);
										v250 = (((base_on(&v244, (v246.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v251 = (v250 as u64);
										if ((v251 == 0u64)) {
											break 'b85;
										} else {
											v263 = any(&v244);
											if v263 {
												'b99: {
													v265 = and_r(v244, v213);
													v266 = bic_r(v244, v213);
													v267 = any(&v265);
													if v267 {
														v271 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														i40a2cc387650efb4(cx, fp.wrapping_add(3072), v265, a0, v271.wrapping_add(((v245 as i64))), v251);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v277 = any(&v266);
												if v277 {
													v280 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													ic90b0f01c0ce8480(cx, fp.wrapping_add(3072), v266, a0, v280.wrapping_add(((v245 as i64))), v251);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v259 = bic_r(v244, v197);
									v260 = any(&v259);
									if v260 {
										v286 = v245.wrapping_add(1u32);
										if v260 {
											if ((v286 < 4096u32)) {
												(v244, v245) = (v259, v286);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v254 = bic_r(v198, v197);
						v255 = any(&v254);
						if v255 {
							'b96: {
								v294 = and_r(v254, v213);
								v295 = bic_r(v254, v213);
								v296 = any(&v294);
								if v296 {
									v299 = ib4989d12c4473453(cx, fp.wrapping_add(3072), v294, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v302 = any(&v295);
							if v302 {
								'b109: {
									if0e305a69b85395c(cx, fp.wrapping_add(3072), v295, a0, a1, a2);
									if v302 {
										v307 = 0u32;
										'l108: loop {
											v309 = v50.wrapping_add(((v307 as u64)));
											v310 = id477045bfe6b41d1(cx, fp.wrapping_add(4096), v295, a0, v307);
											(((v309 as u64)) as *mut u8).write_unaligned(v310);
											if v302 {
												v319 = v307.wrapping_add(1u32);
												if v302 {
													if ((v319 < 256u32)) {
														v307 = v319;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								(((v77 as u64)) as *mut u64).write_unaligned(3u64);
								(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
				} else {
					v201 = (((v77 as u64)) as *const u64).read_unaligned();
					if ((v201 == 0u64)) {
						v327 = i17d6349f83e61d62(cx, fp.wrapping_add(3072), v11, a0, a1, v98);
						v329 = ceq_r(v327, R([vdupq_n_u32(0); 1]));
						v330 = and_r(v11, v329);
						v331 = any(&v330);
						if v331 {
							id3f1de48c29ecffa(cx, fp.wrapping_add(3072), v330, a0, a1, a2);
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
	}
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i325d9e6a28881778(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32_o(add64(a0, cat_w(add_r(add_r(a1, R([{ let r = 0usize; vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = id7877f4a81529438(cx, fp.wrapping_add(0), v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i328af7c82a001e09(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v28: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v28 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 384);
			v18 = (fp as u64).wrapping_add(20480);
			v19 = (fp as u64).wrapping_add(65536);
			ia4ded9d5d286bccc(cx, fp.wrapping_add(33792), v0, a0, v13, 0u32, a1, 1u32, a2, v18.wrapping_sub(v19));
			v22 = fla((fp as u64).wrapping_add(20480), 384);
			v23 = (l64(v22)[first(&v0) & 7] as u64);
			core::ptr::copy((v23 as u64) as *const u8, (v18 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 384), [(v18 as u64); 8], &v0, 384);
			v26 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(33792), v0, v17);
			(v30, v31, v32) = (v0, v26, splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v30);
				if v33 {
					v36 = cne_r(v31, splat(4294967295u32 as u32));
					v37 = and_r(v30, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i39a77b21ccc7692f(cx, fp.wrapping_add(33792), v37, a0, splat(v13 as u32), v31, splat(2u32 as u32));
							v42 = eq64(v41, a3);
							v43 = v42;
							v44 = and_r(v37, v43);
							v45 = any(&v44);
							if v45 {
								v48 = i39a77b21ccc7692f(cx, fp.wrapping_add(33792), v44, a0, splat(v13 as u32), v31, splat(3u32 as u32));
								v50 = bsl_r(v44, eq64(v48, a4), v42);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v42;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = and_r(v37, v54);
						v57 = bsl_r(v55, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v59 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(33792), v37, v17);
							(v30, v31, v32) = (v37, v59, v57);
							continue 'l4;
						} else {
							v28 = v57;
							break 'b3;
						}
					} else {
						v28 = v32;
						break 'b3;
					}
				} else {
					v28 = v32;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `st_grouped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33084e78f8138e49(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v26: bool;
	'b5: {
		v0 = k;
		v12 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v14 = ((v12 & 234881024u32)).wrapping_shr(25u32 as u32);
		v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 == 6u32);
		if v18 {
			v20 = (v14 == 1u32);
			if v20 {
				v23 = v20;
				break 'b5;
			} else {
				v26 = (v14 == 2u32);
				v23 = v26;
				break 'b5;
			}
		} else {
			v23 = v18;
			break 'b5;
		}
	}
	return v23;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3366ae87bd1ac35b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i338b509fb0d6967f(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i338dafe3658f2e6d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v46: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u32;
	'b6: {
		'b5: {
			v1 = k;
			v19 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v25 = (v24 as u64);
			if ((v25 != 0u64)) {
				v28 = (v19 as u64);
				if ((v28.wrapping_add(((a3 as u64))).wrapping_add(1u64) > v25)) {
					v46 = 0u32;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v37 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(2560), v1, a0, v19, a3, 1u32);
		v38 = (v37 as u32);
		v43 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v38 < v43)) {
			v46 = v38;
			break 'b6;
		} else {
			v49 = v38.wrapping_sub(v43);
			v54 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v56 = v43.wrapping_add(v49.wrapping_mul(v54));
			v57 = i29128facd1e65433(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32, a3);
			v58 = v56.wrapping_add(v57);
			v46 = v58;
			break 'b6;
		}
	}
	return v46;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33d636523d9fc5cf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v60: u32;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v88: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v90: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: u64;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v125: u32;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v143: R<2>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v157: bool;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v183: u32;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v159: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v180: u32;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i1a9b9e697edaab4d(cx, fp.wrapping_add(4096), v8, a0, a1);
			v30 = add64(v29, splat64(432u64 as u64));
			v32 = lda_u32(add64(v30, splat64(24u64 as u64)), v8);
			v34 = cgt_r(v32, splat(4u32 as u32));
			v35 = and_r(v8, v34);
			v36 = bsl_r(v35, splat(4u32 as u32), v32);
			(v42, v43, v44, v45) = (v8, 0u32, v11, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v46 = any(&v42);
					if v46 {
						v54 = clt_r(splat(v43 as u32), v36);
						v55 = and_r(v42, v54);
						v56 = any(&v55);
						if v56 {
							v60 = 64u32.wrapping_add(v43.wrapping_mul(16u32));
							v64 = lda_u32(add64(v30, splat64(((v60.wrapping_add(4u32) as u64)) as u64)), v55);
							v69 = lda_u64(add64(v29, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v43)) as u64)) as u64)), v55);
							v72 = lda_u32(add64(v30, splat64(((v60 as u64)) as u64)), v55);
							v74 = cne_r(and_r(v72, splat(16u32 as u32)), splat(0u32 as u32));
							v75 = v74;
							v76 = and_r(v55, v75);
							v77 = add64(a0, splat64(304u64 as u64));
							v78 = lda_u32(v77, v76);
							v80 = and_r(v74, ceq_r(v64, v78));
							v82 = and_r(v80, ne64(v69, splat64(0u64 as u64)));
							(v85, v86, v87) = (v55, 0u32, v82);
							'l10: loop {
								'b15: {
									v88 = any(&v85);
									if v88 {
										v101 = and_r(clt_r(splat(v86 as u32), v64), v87);
										v102 = and_r(v85, v101);
										v103 = any(&v102);
										if v103 {
											v110 = lda_u8(add64(v30, splat64(((v60.wrapping_add(8u32).wrapping_add(v86) as u64)) as u64)), v102);
											v111 = v110;
											v113 = lda_u64(add64(a0, splat64(280u64 as u64)), v102);
											v115 = (4u32.wrapping_mul(v86) as u64);
											v120 = bsl_r(v102, ceq_r(v111, and_r((lo::<1, 2>(shr64(v113, (v115 as u32) % 64))), splat(15u32 as u32))), v87);
											v121 = bic_r(v102, v44);
											v122 = any(&v121);
											if v122 {
												v125 = v86.wrapping_add(1u32);
												(v85, v86, v87) = (v121, v125, v120);
												continue 'l10;
											} else {
												v90 = v120;
												break 'b15;
											}
										} else {
											v90 = v87;
											break 'b15;
										}
									} else {
										v90 = v87;
										break 'b15;
									}
								}
								'b22: {
									v91 = bic_r(v55, v44);
									v93 = ceq_r(v90, R([vdupq_n_u32(0); 1]));
									v94 = and_r(v91, v93);
									v95 = bic_r(v91, v94);
									v96 = bic_r(v95, v44);
									v97 = any(&v96);
									if v97 {
										'b24: {
											v128 = i86f112cfa8ee7676(cx, fp.wrapping_add(4096), v96, a0, 0u32);
											v129 = lda_u32(v77, v96);
											v131 = cgt_r(v129, splat(1u32 as u32));
											v132 = and_r(v96, v131);
											v133 = any(&v132);
											if v133 {
												(v154, v155, v156) = (v132, 0u32, splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v157 = any(&v154);
														if v157 {
															v165 = lda_u32(v77, v154);
															v167 = clt_r(splat(v155 as u32), v165);
															v168 = and_r(v154, v167);
															v169 = any(&v168);
															if v169 {
																v172 = i86f112cfa8ee7676(cx, fp.wrapping_add(4096), v168, a0, v155);
																v174 = i6d9471bc24792f2c(cx, fp.wrapping_add(4096), v168, 0u64, 0u32, v156, v172);
																v175 = bsl_w(v168, v174, v156);
																v176 = bic_r(v168, v44);
																v177 = any(&v176);
																if v177 {
																	v180 = v155.wrapping_add(1u32);
																	(v154, v155, v156) = (v176, v180, v175);
																	continue 'l23;
																} else {
																	v159 = v175;
																	break 'b31;
																}
															} else {
																v159 = v156;
																break 'b31;
															}
														} else {
															v159 = v156;
															break 'b31;
														}
													}
													v160 = bic_r(v132, v44);
													v161 = i86097075667e1903(cx, fp.wrapping_add(4096), v160, 0u64, 0u32, v159, 24301u64);
													v163 = bsl_w(v160, v161, v128);
													v143 = v163;
													break 'b24;
												}
											} else {
												v143 = v128;
												break 'b24;
											}
										}
										v144 = lo::<1, 2>(v69);
										v146 = i020a3a000bdafbcf(cx, fp.wrapping_add(4096), v96, 0u64, 0u32, v143);
										v147 = ia8fc585a9cc3e313(cx, fp.wrapping_add(4096), v96, v29, v144, v146);
										v149 = ceq_r(v147, splat(0u32 as u32));
										v150 = and_r(v96, v149);
										v151 = bsl_r(v150, splat(if false { u32::MAX } else { 0 }), v45);
										v152 = orr_r(v44, v150);
										(v136, v137) = (v152, v151);
										break 'b22;
									} else {
										(v136, v137) = (v44, v45);
										break 'b22;
									}
								}
								v138 = bic_r(v55, v136);
								v139 = any(&v138);
								if v139 {
									v183 = v43.wrapping_add(1u32);
									(v42, v43, v44, v45) = (v138, v183, v136, v137);
									continue 'l3;
								} else {
									(v48, v49) = (v136, v137);
									break 'b9;
								}
							}
						} else {
							(v48, v49) = (v44, v45);
							break 'b9;
						}
					} else {
						(v48, v49) = (v44, v45);
						break 'b9;
					}
				}
				v50 = bic_r(v8, v48);
				v51 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), v49);
				v40 = v51;
				break 'b4;
			}
		} else {
			v38 = ie3f57219729fb3ad(cx, fp.wrapping_add(0), v8, v23, a1);
			v40 = v38;
			break 'b4;
		}
	}
	return v40;
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33ea9423b309c048(cx: Cx) {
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
	i4f0320bd725fbda1(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3405549dae2b05c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
	stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v19, 1, v2, splat(((v20 as u8)) as u32));
	return v21;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3437d6a9cb808ee9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	'b5: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u32_o(add64(a0, splat64(0u64 as u64)), v3);
			v17 = ib617dd8545fa088d(cx, fp.wrapping_add(1536), v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v15, splat(0u32 as u32));
			v21 = orr_r(v18, cge_r(v15, splat(64u32 as u32)));
			v22 = bic_r(v3, v21);
			v23 = any(&v22);
			if v23 {
				v29 = v17;
				v31 = shlv64(v29, and_r(lo::<1, 2>(cat_w(v15, R([vdupq_n_u32(0); 1]))), splat(63)));
				v33 = ib617dd8545fa088d(cx, fp.wrapping_add(1536), v22, add64(a0, splat64(72u64 as u64)), a1);
				v37 = bsl_w(v22, orr_r(v31, v33), v17);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v17;
				break 'b5;
			}
		} else {
			v25 = iad1601979c523e9f(cx, fp.wrapping_add(0), v3, v8, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `square_map_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34669a62d295fd45(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v144 = (v143 as u32);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v149);
						if v59 {
							v152 = v79.wrapping_add(1u32);
							if v59 {
								if ((v152 < v45)) {
									v79 = v152;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i346e5be758de316c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v30 = a2;
			break 'b3;
		} else {
			v22 = ceq_r(a2, splat(0u32 as u32));
			v23 = bic_r(v0, v22);
			v25 = ceq_r(a2, splat(1u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = bsl_r(v23, bsl_r(v26, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34891e3cf4c065f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: bool;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(40u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = i8e998933417315dc(cx, fp.wrapping_add(3072), v1, v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b9: {
						v25 = i0077fa3ead2bd8d7(cx, fp.wrapping_add(2048), v1, a0, v16);
						if v25 {
							v27 = v17.wrapping_add((1i64 as i64));
							v30 = v27;
							break 'b9;
						} else {
							v30 = v17;
							break 'b9;
						}
					}
					v31 = any(&v1);
					if v31 {
						v33 = i43156d175a962321(cx, fp.wrapping_add(2048), v1, a0, a1, v16);
						if v31 {
							if ((v33 != 4294967295u32)) {
								(v16, v17) = (v33, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

/// `wv_proposer`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34ad41b27b9a4be5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v72: R<1>;
	let mut v78: bool;
	let mut v83: bool;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v81: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v144: u32;
	'b3: {
		v0 = k;
		v147 = fla((fp as u64).wrapping_add(0), 4);
		v148 = (fp as u64).wrapping_add(0);
		v149 = a3.wrapping_sub(v148);
		v150 = add64(v147, splat64(v149 as u64));
		v17 = i67e23ff50890d97f(cx, fp.wrapping_add(31232), v0, a0, a1, a2);
		{ let v = v17; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		sta_u32(a4, v0, splat(0u32 as u32));
		v20 = add64(a0, splat64(176u64 as u64));
		v21 = lda_u64(v20, v0);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		v27 = R([{ let r = 0usize; vshlq_u32(and_r(v25, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))) }]);
		v28 = lda_u64(v20, v0);
		v31 = lda_u32_o(add64(v28, cat_w(a2, R([vdupq_n_u32(0); 1]))), v0);
		v32 = cne_r(v31, splat(2u32 as u32));
		v34 = orr_r(v32, ceq_r(v27, splat(0u32 as u32)));
		v35 = v34;
		v36 = bic_r(v0, v35);
		v37 = any(&v36);
		if v37 {
			v39 = ie167ad3a1ffb39fc(cx, fp.wrapping_add(31232), v36, a0, a1, a2);
			v40 = bsl_r(v36, v39, v34);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v34;
			break 'b3;
		}
	}
	'b7: {
		v44 = v43;
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u64(v20, v46);
			v53 = lda_u32_o(add64(v49, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
			v54 = fla((fp as u64).wrapping_add(31232), 296);
			cpy(at((fp as u64).wrapping_add(31232), iota(0), 296), l64(a0), &v46, 296);
			v56 = fla((fp as u64).wrapping_add(31488), 296);
			stj_u32(v46, v53, |j| (((fp as u64).wrapping_add(31488)).wrapping_add(j as u64 * 296)) as *mut u8);
			v58 = fla((fp as u64).wrapping_add(31492), 296);
			stj_u32(v46, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(j as u64 * 296)) as *mut u8);
			v60 = fla((fp as u64).wrapping_add(31496), 296);
			stj_u32(v46, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(j as u64 * 296)) as *mut u8);
			v62 = fla((fp as u64).wrapping_add(31500), 296);
			stj_u32(v46, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31500)).wrapping_add(j as u64 * 296)) as *mut u8);
			v64 = fla((fp as u64).wrapping_add(31504), 296);
			stj_u32(v46, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31504)).wrapping_add(j as u64 * 296)) as *mut u8);
			v66 = fla((fp as u64).wrapping_add(31508), 296);
			stj_u32(v46, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(31508)).wrapping_add(j as u64 * 296)) as *mut u8);
			v68 = fla((fp as u64).wrapping_add(11264), 296);
			cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(31232), &v46, 296);
			(v74, v75, v76, v77) = (v46, 0u32, a2, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v78 = any(&v74);
					if v78 {
						'b13: {
							v83 = (v75 < 8u32);
							if v83 {
								v88 = bsl_r(v74, cne_r(R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((v75 as u32) % 32) as i32))) }]), splat(0u32 as u32)), splat(if v83 { u32::MAX } else { 0 }));
								v91 = v88;
								break 'b13;
							} else {
								v91 = splat(if v83 { u32::MAX } else { 0 });
								break 'b13;
							}
						}
						v92 = v91;
						v93 = and_r(v74, v92);
						v94 = any(&v93);
						if v94 {
							'b18: {
								v96 = lda_u64(v20, v93);
								v100 = lda_u32(add64(v96, cat_w(add_r(v76, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v93);
								v105 = bsl_r(v93, add_r(v76, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v100)))), v76);
								v108 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((v75 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v109 = v108;
								v110 = bic_r(v93, v109);
								v111 = any(&v110);
								if v111 {
									v114 = ie167ad3a1ffb39fc(cx, fp.wrapping_add(31232), v110, a0, a1, v105);
									v115 = bsl_r(v110, v114, v108);
									v118 = v115;
									break 'b18;
								} else {
									v118 = v108;
									break 'b18;
								}
							}
							'b23: {
								v119 = v118;
								v120 = and_r(v93, v119);
								v121 = bic_r(v93, v120);
								v122 = bic_r(v121, v45);
								v123 = any(&v122);
								if v123 {
									v125 = lda_u32(a4, v122);
									sta_u32(a4, v122, add_r(v125, splat(1u32 as u32)));
									v128 = i67e23ff50890d97f(cx, fp.wrapping_add(31232), v122, v68, a1, v105);
									v129 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v131 = clt_r(v128, v129);
									v132 = and_r(v122, v131);
									v133 = any(&v132);
									if v133 {
										{ let v = v128; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v141 = bsl_r(v132, v105, v77);
										v136 = v141;
										break 'b23;
									} else {
										v136 = v77;
										break 'b23;
									}
								} else {
									v136 = v77;
									break 'b23;
								}
							}
							v137 = bic_r(v93, v45);
							v138 = any(&v137);
							if v138 {
								v144 = v75.wrapping_add(1u32);
								(v74, v75, v76, v77) = (v137, v144, v105, v136);
								continue 'l6;
							} else {
								v80 = v136;
								break 'b12;
							}
						} else {
							v80 = v77;
							break 'b12;
						}
					} else {
						v80 = v77;
						break 'b12;
					}
				}
				v81 = bsl_r(v46, v80, splat(4294967295u32 as u32));
				v72 = v81;
				break 'b7;
			}
		} else {
			v72 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v72;
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34c9ef060c5481a7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<2>;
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
	let mut v111: u64;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v120: R<2>;
	let mut v121: u64;
	let mut v125: R<1>;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u64;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: u32;
	let mut v227: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v267: R<1>;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u64;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u64;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v307: R<1>;
	v13 = k;
	v55 = 0u32;
	v57 = 0u64;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(44032);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27136), v13, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v13) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v13, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v13, v71);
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
			v105 = i3da52405010071fc(cx, fp.wrapping_add(27136), v13, v64, v104);
			v107 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v108 = i3da52405010071fc(cx, fp.wrapping_add(27136), v13, v64, v107);
			v110 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v111 = v82.wrapping_add(8u64);
			v112 = (((v111 as u64)) as *const u32).read_unaligned();
			v114 = (((v79.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v115 = i3da52405010071fc(cx, fp.wrapping_add(27136), v13, v64, v114);
			v116 = (fp as u64).wrapping_add(19712);
			v117 = (fp as u64).wrapping_add(30720);
			i457f0031d8d30ec0(cx, fp.wrapping_add(27136), v13, v79, v105, v108, 8u32, v110, v112, v115, v116.wrapping_sub(v117));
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
				v139 = i3da52405010071fc(cx, fp.wrapping_add(27136), v134, v64, v138);
				v141 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = i3da52405010071fc(cx, fp.wrapping_add(27136), v134, v64, v141);
				v144 = (((v142.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v148 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v144 as u32), v125), splat(3u32 as u32))));
				v151 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v134, v148), 1);
				v152 = (((v82 as u64)) as *const u32).read_unaligned();
				v155 = cne_r(R([{ let r = 0usize; vshlq_u32(v151.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(1u32 as u32));
				v156 = and_r(v134, v155);
				v157 = orr_r(v133, v156);
				v158 = bic_r(v134, v157);
				v159 = any(&v158);
				if v159 {
					v162 = v79.wrapping_add(20u64);
					v163 = (((v162 as u64)) as *const u32).read_unaligned();
					v164 = i3da52405010071fc(cx, fp.wrapping_add(27136), v158, v64, v163);
					v165 = (((v111 as u64)) as *const u32).read_unaligned();
					v166 = i4b902f51de5eab81(cx, fp.wrapping_add(27136), v158, v139, v164, v142, v125, v152, 1u32, v165);
					v168 = ceq_r(v166, splat(4294967295u32 as u32));
					v169 = and_r(v158, v168);
					v170 = orr_r(v157, v169);
					v171 = bic_r(v158, v170);
					v172 = any(&v171);
					if v172 {
						'b16: {
							v175 = i1a19615b75f67318(cx, fp.wrapping_add(27136), v171, v139, v142, v125, v152);
							v176 = v175;
							v177 = and_r(v171, v176);
							v178 = bic_r(v171, v176);
							v179 = any(&v177);
							if v179 {
								v183 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v184 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v64, v183);
								v187 = v184;
								break 'b16;
							} else {
								v187 = v57;
								break 'b16;
							}
						}
						'b19: {
							v188 = any(&v178);
							if v188 {
								v191 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v192 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v64, v191);
								v193 = bsl_w(v178, splat64(v192 as u64), splat64(v187 as u64));
								v196 = v193;
								break 'b19;
							} else {
								v196 = splat64(v187 as u64);
								break 'b19;
							}
						}
						'b22: {
							v197 = and_r(v151, splat(268435455u32 as u32));
							v198 = v79.wrapping_add(8u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = i3da52405010071fc(cx, fp.wrapping_add(27136), v171, v64, v199);
							v201 = v79.wrapping_add(12u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i3da52405010071fc(cx, fp.wrapping_add(27136), v171, v64, v202);
							v204 = (((v162 as u64)) as *const u32).read_unaligned();
							v205 = i3da52405010071fc(cx, fp.wrapping_add(27136), v171, v64, v204);
							v206 = (((v103 as u64)) as *const u32).read_unaligned();
							v207 = i3da52405010071fc(cx, fp.wrapping_add(27136), v171, v64, v206);
							v208 = i141dc73ba73d7d22(cx, fp.wrapping_add(27136), v171, v64, v139, v200, v203, v205, v207, v116, v142, v125, v166, 1u32);
							if v179 {
								v210 = (((v198 as u64)) as *const u32).read_unaligned();
								v211 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v64, v210);
								v212 = (((v201 as u64)) as *const u32).read_unaligned();
								v213 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v64, v212);
								v214 = (((v162 as u64)) as *const u32).read_unaligned();
								v215 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v64, v214);
								v216 = (((v103 as u64)) as *const u32).read_unaligned();
								v217 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v64, v216);
								v219 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v220 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v64, v219);
								v221 = i8aa6dc171c2a8926(cx, fp.wrapping_add(27136), v177, v64, v139, v211, v213, v215, v217, v116, v142, v125, v166, 1u32, v220, v197);
								v224 = v221;
								break 'b22;
							} else {
								v224 = splat(v55 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v188 {
								v226 = (((v198 as u64)) as *const u32).read_unaligned();
								v227 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v64, v226);
								v228 = (((v201 as u64)) as *const u32).read_unaligned();
								v229 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v64, v228);
								v230 = (((v162 as u64)) as *const u32).read_unaligned();
								v231 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v64, v230);
								v232 = (((v103 as u64)) as *const u32).read_unaligned();
								v233 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v64, v232);
								v235 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v236 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v64, v235);
								v237 = i8aa6dc171c2a8926(cx, fp.wrapping_add(27136), v178, v64, v139, v227, v229, v231, v233, v116, v142, v125, v166, 1u32, v236, v197);
								v238 = bsl_r(v178, v237, v224);
								v241 = v238;
								break 'b25;
							} else {
								v241 = v224;
								break 'b25;
							}
						}
						v242 = add_r(v197, v241);
						(v244, v245) = (v171, v242);
						'l26: loop {
							'b31: {
								v246 = any(&v244);
								if v246 {
									v257 = clt_r(v245, add_r(v197, v208));
									v258 = and_r(v244, v257);
									v259 = any(&v258);
									if v259 {
										i761f321b1fe3059d(cx, fp.wrapping_add(27136), v258, v196, v245);
										v263 = bic_r(v258, v170);
										v264 = any(&v263);
										if v264 {
											v267 = add_r(v245, splat(1u32 as u32));
											(v244, v245) = (v263, v267);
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
								v248 = ceq_r(v175, R([vdupq_n_u32(0); 1]));
								v250 = and_r(v248, cne_r(v241, splat(0u32 as u32)));
								v251 = v250;
								v252 = and_r(v171, v251);
								v253 = any(&v252);
								if v253 {
									v270 = (((v103 as u64)) as *const u32).read_unaligned();
									v271 = i3da52405010071fc(cx, fp.wrapping_add(27136), v252, v64, v270);
									v272 = v271.wrapping_add(328u64);
									v273 = { let mut b = bits(&v252); let mut o = [0; 8]; if b != 0 { let a = [(v272 as u64); 8]; let xs = words1(v241);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v276 = clt_r(add_r(v273, v241), v273);
									v277 = and_r(v252, v276);
									v278 = any(&v277);
									if v278 {
										{ let b = bits(&v277); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v272.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v253 {
									v286 = iad41b16f0d0acaf4(cx, fp.wrapping_add(27136), v252, v139, v166);
									v287 = bsl_r(v252, v286, v250);
									v290 = v287;
									break 'b41;
								} else {
									v290 = v250;
									break 'b41;
								}
							}
							v291 = v290;
							v292 = and_r(v171, v291);
							v293 = any(&v292);
							if v293 {
								v295 = (((v103 as u64)) as *const u32).read_unaligned();
								v296 = i3da52405010071fc(cx, fp.wrapping_add(27136), v292, v64, v295);
								v297 = v296.wrapping_add(376u64);
								v298 = { let mut b = bits(&v292); let mut o = [0; 8]; if b != 0 { let a = [(v297 as u64); 8]; let xs = words1(v241);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v301 = clt_r(add_r(v298, v241), v298);
								v302 = and_r(v292, v301);
								v303 = any(&v302);
								if v303 {
									{ let b = bits(&v302); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v297.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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

