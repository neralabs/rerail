//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `replace_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn i5f59eefe55aeb854(cx: Cx) {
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
	i600cef6e88f5af64(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe fn i5fa6c3b560e66dc5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: bool;
	let mut v109: u32;
	let mut v110: bool;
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
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: u32;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u64;
	let mut v208: u64;
	let mut v212: u32;
	let mut v214: R<2>;
	let mut v216: u32;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v274: R<4>;
	let mut v292: R<2>;
	let mut v293: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v294: bool;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v435: u32;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v357: R<2>;
	let mut v358: u32;
	let mut v351: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v313: u32;
	let mut v316: R<4>;
	let mut v359: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v462: u32;
	let mut v463: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v474: R<2>;
	let mut v480: R<2>;
	let mut v486: R<2>;
	let mut v492: R<2>;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v500: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v396: R<2>;
	let mut v397: u32;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: u64;
	let mut v520: R<2>;
	let mut v521: R<4>;
	let mut v523: R<4>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v383: R<4>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v361: R<2>;
	let mut v363: u32;
	let mut v365: R<4>;
	let mut v370: R<4>;
	let mut v371: i32;
	let mut v375: R<2>;
	let mut v398: bool;
	let mut v394: R<2>;
	let mut v534: R<2>;
	let mut v536: R<4>;
	let mut v541: R<2>;
	let mut v547: R<2>;
	let mut v564: R<2>;
	let mut v568: R<2>;
	let mut v569: R<4>;
	let mut v572: R<2>;
	let mut v573: u32;
	let mut v389: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v552: u32;
	let mut v553: u64;
	let mut v554: R<4>;
	let mut v556: R<2>;
	let mut v574: bool;
	let mut v418: R<4>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v400: R<2>;
	let mut v403: R<4>;
	let mut v562: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v424: u32;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v593: u32;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v615: R<2>;
	let mut v617: R<4>;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v629: u32;
	let mut v630: u64;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v646: u32;
	let mut v647: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v651: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v104 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v105 = (v104 != 0u32);
			if v105 {
				v112 = v105;
				break 'b5;
			} else {
				v109 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v110 = (v109 != 0u32);
				v112 = v110;
				break 'b5;
			}
		}
		if v112 {
			return ;
		} else {
			v117 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(8u32) as u32), a28);
			v122 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v124 = cge_r(v117, splat(v122 as u32));
			v125 = and_r(v13, v124);
			v126 = bic_r(v13, v125);
			v127 = any(&v126);
			if v127 {
				v130 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v130);
				v133 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v133);
				v136 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v136);
				v139 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v139);
				v142 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v142);
				v145 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v145);
				v147 = v143.wrapping_add(324u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v152 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v148 as u32), v117), splat(3u32 as u32))));
				v155 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v126, v152), 1);
				v158 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v155.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v159 = and_r(v126, v158);
				v160 = orr_r(v125, v159);
				v161 = bic_r(v126, v160);
				v162 = any(&v161);
				if v162 {
					v165 = (((v94 as u64)) as *const u32).read_unaligned();
					v167 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v168 = ia9db22a6a13b3315(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v161, v131, v140, v143, v117, v165);
					v169 = i977d713634d8c43f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v161, v131, v140, v143, v117, v165, v167);
					v170 = cne_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v170, cne_r(v169, splat(4294967294u32 as u32)));
					v174 = and_r(v172, cne_r(v169, splat(4294967293u32 as u32)));
					v178 = ceq_r(and_r(v174, cne_r(v169, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v179 = and_r(v161, v178);
					v180 = orr_r(v160, v179);
					v181 = bic_r(v161, v180);
					v182 = any(&v181);
					if v182 {
						'b18: {
							v185 = (((v147 as u64)) as *const u32).read_unaligned();
							v189 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v185 as u32), v117), splat(0u32 as u32))));
							v192 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v181, v189), 1);
							v193 = i32d651b54b271c86(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v131, v192, v165);
							v194 = and_r(v155, splat(268435455u32 as u32));
							v195 = add_r(v193, splat(8u32 as u32));
							v198 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v181, v195), 1);
							v199 = (cx.fp as u64).wrapping_add(23552);
							v200 = v91.wrapping_add(56u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v77, v201);
							v203 = v91.wrapping_add(60u64);
							v204 = (((v203 as u64)) as *const u32).read_unaligned();
							v205 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v77, v204);
							v206 = (cx.fp as u64).wrapping_add(25088);
							if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v91, v202, v205, 5u32, v167, 2u32);
							v208 = (cx.fp as u64).wrapping_add(35840);
							core::ptr::copy((v208 as u64) as *const u8, (v206 as u64) as *mut u8, 48);
							core::ptr::copy((v206 as u64) as *const u8, (v199 as u64) as *mut u8, 48);
							v212 = (((v206.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							v214 = add_r(splat(v167.wrapping_mul(8u32) as u32), v169);
							v216 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v219 = add_r(add_r(splat(v216 as u32), mul_r(splat(128u32 as u32), v214)), splat(8u32 as u32));
							v222 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v181, v219), 1);
							v223 = cne_r(v222, splat(0u32 as u32));
							v224 = id5c435cdbcfebec1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v131, v140, v143, v117, v165);
							v226 = cne_r(v224, splat(4294967295u32 as u32));
							v227 = and_r(v181, v226);
							v228 = any(&v227);
							if v228 {
								v231 = if18b1192546df0ef(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v227, v77, v131, v134, v137, v140, v199, v143, v146, v117, v165, v167);
								v233 = ceq_r(v231, splat(4294967295u32 as u32));
								v234 = and_r(v227, v233);
								v235 = orr_r(v180, v234);
								v236 = bic_r(v227, v235);
								v237 = any(&v236);
								if v237 {
									'b24: {
										v244 = mul_r(splat(4u32 as u32), v231);
										v247 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(2u32 as u32))));
										v250 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v247), 1);
										v251 = cat_w(v250, R([vdupq_n_u32(0); 2]));
										v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(1u32 as u32))));
										v257 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v254), 1);
										v260 = add64(v251, sx64(v257));
										v261 = cne_r(v194, splat(268435455u32 as u32));
										v264 = and_r(v261, cne_r(v194, splat(268435454u32 as u32)));
										v265 = and_r(v236, v264);
										v266 = any(&v265);
										if v266 {
											v269 = add_r(splat(5u32 as u32), v169);
											v273 = ldg_u32_o((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v265, v269), 4);
											v274 = iffd78ce768041283(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v265, v77, v273);
											(v292, v293) = (v265, 0u32);
											'l23: loop {
												'b35: {
													v294 = any(&v292);
													if v294 {
														v302 = clt_r(splat(v293 as u32), v198);
														v303 = and_r(v292, v302);
														v304 = any(&v303);
														if v304 {
															v307 = i6573bff0a7b6e86e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v77, v131, v134, v137, v140, v199, v143, v117, v193, v293);
															i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v274, v194, splat(v293 as u32), v307);
															v309 = bic_r(v303, v235);
															v310 = any(&v309);
															if v310 {
																v313 = v293.wrapping_add(1u32);
																(v292, v293) = (v309, v313);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v296 = bic_r(v265, v235);
													v297 = v223;
													v298 = and_r(v296, v297);
													v299 = any(&v298);
													if v299 {
														v316 = ic3a7f6a3f384e7fd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v298, v77, v131, v140, v199, v143, v117);
														i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v298, v274, v194, v198, v316);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v321 = eq64(v251, splat64((0i64 as i64) as u64));
												v322 = bic_r(v296, v321);
												v324 = bsl_r(v322, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v326 = lda_u64_o(add64(v274, splat64(600u64 as u64)), v296);
												v331 = add64(v274, add64(v326, cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 2]))));
												v332 = v324;
												sta_u32_o(v331, v296, v332);
												if3ce1c29734ae45b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v296, v274, v194, v332);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v279 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(3u32 as u32))));
									v282 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v279), 1);
									v283 = eq64(v251, v260);
									v286 = orr_r(v283, ceq_r(v282, splat(268435455u32 as u32)));
									v287 = and_r(v236, v286);
									v288 = orr_r(v235, v287);
									v289 = bic_r(v236, v288);
									v290 = any(&v289);
									if v290 {
										'b44: {
											v336 = ic0c5622129ece34c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v289, v131, v140, v143, v117, v165);
											v337 = add_r(splat(5u32 as u32), v336);
											v341 = ldg_u32_o((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v289, v337), 4);
											v342 = iffd78ce768041283(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v289, v77, v341);
											v344 = lt64s(splat64((0i64 as i64) as u64), v251);
											v345 = and_r(v289, v344);
											v346 = any(&v345);
											if v346 {
												(v357, v358) = (v345, 0u32);
												'l43: loop {
													'b57: {
														v359 = any(&v357);
														if v359 {
															v378 = clt_r(splat(v358 as u32), v198);
															v379 = and_r(v357, v378);
															v380 = any(&v379);
															if v380 {
																v383 = i6573bff0a7b6e86e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v379, v77, v131, v134, v137, v140, v199, v143, v117, v193, v358);
																i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v379, v342, v282, splat(v358 as u32), v383);
																v385 = bic_r(v379, v288);
																v386 = any(&v385);
																if v386 {
																	v389 = v358.wrapping_add(1u32);
																	(v357, v358) = (v385, v389);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v361 = bic_r(v345, v288);
													i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v361, v342, v282, v198, v251);
													v363 = ((-1i64 as i32) as u32);
													v365 = lda_u64(add64(v342, splat64(600u64 as u64)), v361);
													v370 = add64(v342, add64(v365, cat_w(mul_r(splat(4u32 as u32), v282), R([vdupq_n_u32(0); 2]))));
													v371 = (v363 as i32);
													sta_u32_o(v370, v361, splat(v371 as u32));
													if3ce1c29734ae45b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v361, v342, v282, splat(v371 as u32));
													v375 = bsl_r(v361, add_r(v282, splat(1u32 as u32)), v282);
													v351 = v375;
													break 'b44;
												}
											} else {
												v351 = v282;
												break 'b44;
											}
										}
										'b59: {
											v353 = lt64s(splat64((0i64 as i64) as u64), v260);
											v354 = and_r(v289, v353);
											v355 = any(&v354);
											if v355 {
												(v396, v397) = (v354, 0u32);
												'l58: loop {
													'b72: {
														v398 = any(&v396);
														if v398 {
															v413 = clt_r(splat(v397 as u32), v198);
															v414 = and_r(v396, v413);
															v415 = any(&v414);
															if v415 {
																v418 = i6573bff0a7b6e86e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v414, v77, v131, v134, v137, v140, v199, v143, v117, v193, v397);
																i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v414, v342, v351, splat(v397 as u32), v418);
																v420 = bic_r(v414, v288);
																v421 = any(&v420);
																if v421 {
																	v424 = v397.wrapping_add(1u32);
																	(v396, v397) = (v420, v424);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v400 = bic_r(v354, v288);
													i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v400, v342, v351, v198, v260);
													v403 = lda_u64(add64(v342, splat64(600u64 as u64)), v400);
													sta_u32_o(add64(v342, add64(v403, cat_w(mul_r(splat(4u32 as u32), v351), R([vdupq_n_u32(0); 2])))), v400, splat((1i64 as i32) as u32));
													if3ce1c29734ae45b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v400, v342, v351, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v394 = orr_r(v288, v289);
										v240 = v394;
										break 'b18;
									} else {
										v240 = v288;
										break 'b18;
									}
								} else {
									v240 = v235;
									break 'b18;
								}
							} else {
								v240 = v180;
								break 'b18;
							}
						}
						v241 = bic_r(v181, v240);
						v242 = any(&v241);
						if v242 {
							v428 = ceq_r(v194, splat(268435455u32 as u32));
							v429 = and_r(v241, v428);
							v430 = orr_r(v240, v429);
							v431 = bic_r(v241, v430);
							v432 = any(&v431);
							if v432 {
								'b38: {
									v435 = (((v147 as u64)) as *const u32).read_unaligned();
									v439 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v435 as u32), v117), splat(2u32 as u32))));
									v442 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v431, v439), 1);
									v444 = v442;
									v446 = and_r(v223, splat(if ((v212 != 0u32)) { u32::MAX } else { 0 }));
									v447 = v446;
									v448 = and_r(v431, v447);
									v449 = any(&v448);
									if v449 {
										v452 = fla((cx.fp as u64).wrapping_add(27392), 128);
										v453 = ifb8b89a90248a64f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v448, v77, v131, v134, v137, v140, v199, v143, v117, v193, v452);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v456 = v444;
									v458 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v459 = and_r(v431, v458);
									v460 = any(&v459);
									if v460 {
										'b60: {
											v462 = (((v200 as u64)) as *const u32).read_unaligned();
											v463 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v459, v77, v462);
											v464 = i69fc3832ae3cc9e1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v459, v77, v131, v134, v137, v140, v199, v143, v117, v193, v168);
											v465 = mul_r(splat(8u32 as u32), v194);
											v468 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v468, 1, v459, v168);
											v474 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v474, 1, v459, v464);
											v480 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v480, 1, v459, splat(0u32 as u32));
											v486 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v486, 1, v459, splat(268435455u32 as u32));
											v492 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(4u32 as u32))));
											v494 = add64(splat64(v463 as u64), cat_w(v492, R([vdupq_n_u32(0); 2])));
											v495 = and_r(v459, v447);
											v496 = bic_r(v459, v447);
											v497 = any(&v495);
											if v497 {
												v504 = mul_r(splat(8u32 as u32), v168);
												v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(2u32 as u32))));
												v510 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v495, v507), 1);
												v513 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(1u32 as u32))));
												v516 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v495, v513), 1);
												v517 = sub_r(v516, splat(1u32 as u32));
												v518 = (cx.fp as u64).wrapping_add(32768);
												core::ptr::copy((v77 as u64) as *const u8, (v518 as u64) as *mut u8, 176);
												v520 = i5922e482715fa351(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v495, v518, v510, v464);
												v521 = fla((cx.fp as u64).wrapping_add(39168), 80);
												i2a20df105a2db0ef(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v495, v518, v520);
												v523 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v495, 80);
												v525 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v495, v521, v464, v517);
												v526 = lo::<2, 4>(v525);
												v529 = v526;
												break 'b60;
											} else {
												v529 = splat(v43 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v492, 1, v459, bsl_r(v496, splat(0u32 as u32), v529));
											v534 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(5u32 as u32))));
											v536 = add64(splat64(v463 as u64), cat_w(v534, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v534, 1, v459, bsl_r(v496, splat(0u32 as u32), splat(1u32 as u32)));
											v541 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v541, 1, v459, splat(0u32 as u32));
											v547 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v547, 1, v459, splat(0u32 as u32));
											if v497 {
												v552 = (((v203 as u64)) as *const u32).read_unaligned();
												v553 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v495, v77, v552);
												v554 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v556 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i1ac37656ca1b7cdc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v495, v77, v140, v199, v553, v169, v554, v198, splat(if false { u32::MAX } else { 0 }), orr_r(v556, add_r(v194, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v562 = orr_r(v430, v459);
										v500 = v562;
										break 'b54;
									} else {
										v500 = v430;
										break 'b54;
									}
								}
								v501 = bic_r(v431, v500);
								v502 = any(&v501);
								if v502 {
									v564 = add_r(splat(5u32 as u32), v169);
									v568 = ldg_u32_o((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v501, v564), 4);
									v569 = iffd78ce768041283(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v501, v77, v568);
									(v572, v573) = (v501, 0u32);
									'l69: loop {
										'b80: {
											v574 = any(&v572);
											if v574 {
												v582 = clt_r(splat(v573 as u32), v198);
												v583 = and_r(v572, v582);
												v584 = any(&v583);
												if v584 {
													v587 = i6573bff0a7b6e86e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v583, v77, v131, v134, v137, v140, v199, v143, v117, v193, v573);
													i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v583, v569, v194, splat(v573 as u32), v587);
													v589 = bic_r(v583, v500);
													v590 = any(&v589);
													if v590 {
														v593 = v573.wrapping_add(1u32);
														(v572, v573) = (v589, v593);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v576 = v223;
											v577 = and_r(v501, v576);
											v578 = bic_r(v501, v576);
											v579 = any(&v577);
											if v579 {
												v596 = i8d8ce681c396ce27(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v577, v131, v140, v143, v117, v165, v167);
												v597 = i28d25c5cfcc89a0f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v577, v77, v131, v134, v137, v140, v199, v143, v146, v117, v193, v596, v165, v167);
												v600 = v597;
												break 'b85;
											} else {
												v600 = splat(v43 as u32);
												break 'b85;
											}
										}
										'b88: {
											v601 = bsl_r(v578, splat(4294967295u32 as u32), v600);
											if v579 {
												v606 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v601), splat(2u32 as u32))));
												v609 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v577, v606), 1);
												i9e40ceddc4728df8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v577, v569, v194, v198, cat_w(sub_r(splat(4294967295u32 as u32), v609), R([vdupq_n_u32(0); 2])));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										'b91: {
											v615 = v456;
											v617 = lda_u64_o(add64(v569, splat64(600u64 as u64)), v501);
											v622 = add64(v569, add64(v617, cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 2]))));
											v623 = v615;
											sta_u32_o(v622, v501, v623);
											if3ce1c29734ae45b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v501, v569, v194, v623);
											v626 = and_r(v501, v447);
											v627 = any(&v626);
											if v627 {
												v629 = (((v203 as u64)) as *const u32).read_unaligned();
												v630 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v77, v629);
												v631 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v632 = i69fc3832ae3cc9e1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v77, v131, v134, v137, v140, v199, v143, v117, v193, v168);
												v633 = cne_r(v632, splat(4294967295u32 as u32));
												v634 = R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i1ac37656ca1b7cdc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v77, v140, v199, v630, v169, v631, v198, v633, orr_r(v634, add_r(v194, splat(1u32 as u32))));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										v642 = and_r(v446, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v643 = and_r(v501, v642);
										v644 = any(&v643);
										if v644 {
											v646 = (((v203 as u64)) as *const u32).read_unaligned();
											v647 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, v77, v646);
											v648 = (((v200 as u64)) as *const u32).read_unaligned();
											v649 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, v77, v648);
											v651 = (((v649.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i311416a6ce811c7c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, splat64(v647 as u64), splat(v651 as u32), v169, v569, v194);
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
				return ;
			}
		}
	}
}

/// `merge_enc_inner`, called.
pub(super) unsafe fn i5fc595c9c1784bc1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (cx.fp as u64).wrapping_add(19968);
				v102 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v63, v66, false);
				v104 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (cx.fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v111);
				v113 = (cx.fp as u64).wrapping_add(35328);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v112, v108);
				v115 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v118);
				v120 = (cx.fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v122);
				v124 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (cx.fp as u64).wrapping_add(40960);
				if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v123, v101, v128);
				v131 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (cx.fp as u64).wrapping_add(44288);
				ifad3c780efe13f73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v101, v109, v119, v120);
				v136 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				ib597ab76a0b05d02(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `replace_rows_clear_items_inner`, called.
pub(super) unsafe fn i600cef6e88f5af64(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i38ea60f592ff8f1c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i6076b6cd8933ffe8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe fn i608a6bcb7616946d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `seq_val`, called.
pub(super) unsafe fn i6096134118df0c8c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v4: i64;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	'b3: {
		v0 = k;
		v4 = 0i64;
		v8 = ic8177f35ead7fca1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		v9 = lda_u32(a1, v0);
		v11 = ceq_r(v9, splat(0u32 as u32));
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v11);
		v14 = any(&v12);
		if v14 {
			v16 = add64(a1, splat64(8u64 as u64));
			v17 = lda_u32(v16, v12);
			v18 = lda_u32(v16, v12);
			v20 = i9d4b93a045db2bd1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, a0, a1, a2, cge_r(v18, splat(3u32 as u32)));
			v21 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, v17, v8, v20);
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat64(v4 as u64);
			break 'b3;
		}
	}
	return bsl_w(v13, v8, v24);
}

/// `ukl_tg_min`, called.
pub(super) unsafe fn i60af10a2c7564e46(cx: Cx, k: R<2>, a0: u32, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v24: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v40: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v41: u32;
	let mut v64: R<2>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v11 = and_r(a1, splat(7));
		v12 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v13 = a2.checked_div(8u32).unwrap_or(0);
		if ((v13 <= 1u32)) {
			v16 = { let v = words2(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v24 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = { let v = words2(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v20 = ceq_r(v11, splat(0u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v12, 4, v21, splat(v18 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v34, v35, v36, v37) = (v0, v11, splat(4294967295u32 as u32), splat(v6 as u32));
			'l7: loop {
				'b12: {
					v38 = any(&v34);
					if v38 {
						v45 = clt_r(v35, splat(v13 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							v52 = add64(splat64(a3 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v53 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v46, v35), 4);
							v55 = clt_r(v53, v36);
							v56 = and_r(v46, v55);
							v57 = bic_r(v46, v55);
							v58 = ld_u32(base_on(&v56, 0u64.wrapping_add((a3 as u64))), ix_on(v56, v35), 4);
							v60 = bsl_r(v57, v36, bsl_r(v56, v58, v37));
							v61 = bsl_r(v46, v60, v36);
							if v47 {
								v64 = add_r(v35, splat(8u32 as u32));
								(v34, v35, v36, v37) = (v46, v64, v61, v60);
								continue 'l7;
							} else {
								v40 = v61;
								break 'b12;
							}
						} else {
							v40 = v36;
							break 'b12;
						}
					} else {
						v40 = v36;
						break 'b12;
					}
				}
				v41 = { let v = words2(v40); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v24 = v41;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `ix_less`, called.
pub(super) unsafe fn i60d71ee2f4ed96eb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v87: R<2>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v99: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(v19); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(v21); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = ie13b45569180941e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i65566fb07ea46b6a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v45, bsl_r(v34, { let w0 = words2(a1); let w1 = words2(v46); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i65566fb07ea46b6a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v45, bsl_r(v34, { let w0 = words2(a2); let w1 = words2(v49); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 2])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i65566fb07ea46b6a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v123, bsl_r(v110, { let w0 = words2(a1); let w1 = words2(v124); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i65566fb07ea46b6a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v123, bsl_r(v110, { let w0 = words2(a2); let w1 = words2(v127); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v92);
					v151 = lo::<2, 4>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
					v162 = lo::<2, 4>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `consolidate_ranges_items`'s chunk of every lane.
pub(super) unsafe fn i60e0fce41f318aed(cx: Cx) {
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
	i9f118da47b86999b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe fn i60f3072a8ec8b8a7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u64;
	let mut v141: u64;
	let mut v143: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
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
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = cne_r(v88, splat(0u32 as u32));
				v102 = and_r(v97, v101);
				v103 = orr_r(v96, v102);
				v104 = bic_r(v97, v103);
				v105 = any(&v104);
				if v105 {
					v108 = (cx.fp as u64).wrapping_add(19968);
					v109 = (cx.fp as u64).wrapping_add(26624);
					i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v62, v65, true);
					v111 = (cx.fp as u64).wrapping_add(75776);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v116 = (cx.fp as u64).wrapping_add(33280);
					v117 = v62.wrapping_add(4u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v118);
					v120 = (cx.fp as u64).wrapping_add(35328);
					i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v119, v115);
					v122 = (cx.fp as u64).wrapping_add(59392);
					core::ptr::copy((v122 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
					core::ptr::copy((v120 as u64) as *const u8, (v116 as u64) as *mut u8, 64);
					v125 = (((v117 as u64)) as *const u32).read_unaligned();
					v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v125);
					v127 = (cx.fp as u64).wrapping_add(37632);
					v129 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v129);
					v131 = (cx.fp as u64).wrapping_add(56320);
					core::ptr::copy((v116 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v133 = (((v131 as u64)) as *const u64).read_unaligned();
					v135 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v136 = (cx.fp as u64).wrapping_add(40960);
					if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v130, v108, v135);
					v138 = (cx.fp as u64).wrapping_add(81920);
					core::ptr::copy((v138 as u64) as *const u8, (v136 as u64) as *mut u8, 104);
					core::ptr::copy((v136 as u64) as *const u8, (v127 as u64) as *mut u8, 104);
					v141 = (cx.fp as u64).wrapping_add(44288);
					ifad3c780efe13f73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v108, v116, v126, v127);
					v143 = (cx.fp as u64).wrapping_add(87552);
					core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 352);
					ic24eac2f2e27f384(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v141, v126, v73);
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

/// `wv_value`, called.
pub(super) unsafe fn i611f9af9ffd55e5e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64, a3: u64, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v25: R<4>;
	let mut v23: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v44: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v42: u32;
	let mut v45: R<4>;
	'b3: {
		v1 = k;
		v15 = (a5 & 255u32);
		v17 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v19 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v17 == 255u32)) {
			v25 = splat64(a2 as u64);
			break 'b3;
		} else {
			'b6: {
				v23 = (v17 == 6u32);
				if v23 {
					v30 = v23;
					break 'b6;
				} else {
					v28 = (v15 == 255u32);
					v30 = v28;
					break 'b6;
				}
			}
			'b9: {
				if v30 {
					v44 = 0u32;
					break 'b9;
				} else {
					v33 = 4u32.wrapping_add(v15);
					v35 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(a4).wrapping_add(v33))) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = v42;
					break 'b9;
				}
			}
			v45 = i86f0184f9441e7de(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v17, v44, v19);
			v25 = v45;
			break 'b3;
		}
	}
	return v25;
}

/// `merge_xpasses_more`, called.
pub(super) unsafe fn i6125e73e80663cd1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v53: bool;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: bool;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: bool;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v92: bool;
	'b3: {
		v5 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v5, a0, a1, a2, false);
		v19 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v23 = (((v17.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v24 = (cx.fp as u64).wrapping_add(20736);
		v25 = a1.wrapping_add(4u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v5, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v5, v27, v23);
		v30 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		core::ptr::copy((v28 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v34 = (((v28.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v35 = (((v25 as u64)) as *const u32).read_unaligned();
		v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v5, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v53 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = v34.wrapping_add(24u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				if ((v50 >= v48)) {
					v64 = false;
					break 'b6;
				} else {
					v56 = 16u32.wrapping_mul(v50);
					(((v49 as u64)) as *mut u32).write_unaligned(v56);
					v58 = v34.wrapping_add(28u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					(((v58 as u64)) as *mut u32).write_unaligned(((v59 ^ 1u32)));
					v62 = (v56 < v48);
					v64 = v62;
					break 'b6;
				}
			}
			'b9: {
				v65 = (cx.fp as u64).wrapping_add(25600);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v5, v16);
				v67 = (cx.fp as u64).wrapping_add(55296);
				core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 216);
				v69 = (((v65 as u64)) as *const u32).read_unaligned();
				v70 = (cx.fp as u64).wrapping_add(32512);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v5, v16);
				core::ptr::copy((v67 as u64) as *const u8, (v70 as u64) as *mut u8, 216);
				v74 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v75 = v69.wrapping_add(v74);
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v77 = (((v37 as u64)) as *const u64).read_unaligned();
				v79 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v80 = v75.wrapping_mul(v79);
				v81 = v34.wrapping_add(32u64);
				v82 = (((v81 as u64)) as *const u32).read_unaligned();
				if ((v82 >= v80)) {
					v94 = false;
					break 'b9;
				} else {
					v86 = 16u32.wrapping_mul(v82);
					(((v81 as u64)) as *mut u32).write_unaligned(v86);
					v88 = v34.wrapping_add(36u64);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					(((v88 as u64)) as *mut u32).write_unaligned(((v89 ^ 1u32)));
					v92 = (v86 < v80);
					v94 = v92;
					break 'b9;
				}
			}
			if v64 {
				v53 = v64;
				break 'b3;
			} else {
				v53 = v94;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `change_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i612b24a12c464a97(cx: Cx) {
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
	if2d8fd80c50241b7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords_inner`, called.
pub(super) unsafe fn i613b9df7aaedb749(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (cx.fp as u64).wrapping_add(19968);
				v102 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v63, v66, false);
				v104 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (cx.fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v111);
				v113 = (cx.fp as u64).wrapping_add(35328);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v112, v108);
				v115 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v118);
				v120 = (cx.fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v122);
				v124 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (cx.fp as u64).wrapping_add(40960);
				if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v123, v101, v128);
				v131 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (cx.fp as u64).wrapping_add(44288);
				ifad3c780efe13f73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v101, v109, v119, v120);
				v136 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				i735c364f5e14e046(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v134, v119, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i613ed4d25202ba0b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = id123cdc133d1b1bd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i3179615a9bd59c4d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `consolidate_sort_items_n`, called.
pub(super) unsafe fn i6197517cdb1c9669(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u32;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(7424);
	v9 = (cx.fp as u64).wrapping_add(14080);
	i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
	v11 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
	core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v15 = (((v9.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(20736);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v18);
	v20 = (cx.fp as u64).wrapping_add(22784);
	i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v19, v15);
	v22 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
	core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
	v25 = (((v17 as u64)) as *const u32).read_unaligned();
	v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v25);
	v27 = ia7cab78970294f36(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v8, v16, a5);
	return v27;
}

/// `consolidate_encsum`'s chunk of every lane.
pub(super) unsafe fn i61c07fd284025cd6(cx: Cx) {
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
	i4ba3bfa8c5db9986(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_join`, called.
pub(super) unsafe fn i61e07e1575935656(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v42: i64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: i64;
	let mut v66: i64;
	let mut v67: i64;
	let mut v68: bool;
	let mut v75: i64;
	let mut v76: i64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: i64;
	let mut v80: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v81: bool;
	let mut v87: u32;
	let mut v187: i64;
	let mut v185: i64;
	let mut v90: i64;
	let mut v94: i64;
	let mut v95: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: i64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: i64;
	let mut v122: u32;
	let mut v135: i64;
	let mut v194: i64;
	let mut v191: i64;
	let mut v192: i64;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: i64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v252: u64;
	let mut v140: i64;
	let mut v256: u32;
	let mut v145: i64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v166: u64;
	let mut v172: bool;
	let mut v170: bool;
	let mut v173: bool;
	let mut v175: u32;
	'b4: {
		v4 = k;
		v35 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v42 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v43 = (cx.fp as u64).wrapping_add(12800);
		v44 = v43.wrapping_add(40u64);
		v45 = (!0u64);
		v46 = (cx.fp as u64).wrapping_add(21504);
		v47 = v46.wrapping_add(0u64);
		(((v47 as u64)) as *mut u64).write_unaligned(v45);
		v49 = v46.wrapping_add(8u64);
		(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v51 = (cx.fp as u64).wrapping_add(15616);
		core::ptr::copy((v46 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
		core::ptr::copy((v51 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
		v54 = v43.wrapping_add(56u64);
		(((v47 as u64)) as *mut u64).write_unaligned(0u64);
		(((v49 as u64)) as *mut i64).write_unaligned(v42);
		v57 = (cx.fp as u64).wrapping_add(16128);
		core::ptr::copy((v46 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		if ((0u32 < v37)) {
			(v62, v63, v64, v65, v66, v67, v68) = (0u32, 0u64, 0u32, (9223372036854775807i64 as i64), v42, v42, false);
			'l3: loop {
				'b9: {
					v70 = v39.wrapping_add(v62.wrapping_mul(v41));
					v72 = v37.wrapping_sub(v62.wrapping_mul(128u32));
					if ((128u32 < v72)) {
						v87 = 128u32;
						break 'b9;
					} else {
						v87 = v72;
						break 'b9;
					}
				}
				'b15: {
					v90 = (((v35.wrapping_add(((v70 as u64))) as u64)) as *const i64).read_unaligned();
					v94 = (((v35.wrapping_add(((v70.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v95 = (cx.fp as u64).wrapping_add(18176);
					v99 = (((v35.wrapping_add(((v70.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v95 as u64)) as *mut u64).write_unaligned(v99);
					v101 = (cx.fp as u64).wrapping_add(18184);
					v105 = (((v35.wrapping_add(((v70.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v101 as u64)) as *mut i64).write_unaligned(v105);
					v107 = (cx.fp as u64).wrapping_add(18688);
					v111 = (((v35.wrapping_add(((v70.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v107 as u64)) as *mut u64).write_unaligned(v111);
					v113 = (cx.fp as u64).wrapping_add(18696);
					v117 = (((v35.wrapping_add(((v70.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v113 as u64)) as *mut i64).write_unaligned(v117);
					v122 = (((v35.wrapping_add(((v70.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((v35.wrapping_add(((v70.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v63);
					(((v35.wrapping_add(((v70.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v64);
					if ((v90 < v65)) {
						v135 = v90;
						break 'b15;
					} else {
						v135 = v65;
						break 'b15;
					}
				}
				'b21: {
					if ((v94 > v66)) {
						v140 = v94;
						break 'b21;
					} else {
						v140 = v66;
						break 'b21;
					}
				}
				'b25: {
					if ((v90 > v67)) {
						v145 = v90;
						break 'b25;
					} else {
						v145 = v67;
						break 'b25;
					}
				}
				'b28: {
					v146 = (cx.fp as u64).wrapping_add(19456);
					i0bff1cd8209a24ed(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v44, v95);
					v148 = (cx.fp as u64).wrapping_add(22528);
					core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 16);
					core::ptr::copy((v146 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
					v151 = (cx.fp as u64).wrapping_add(19968);
					ibda879da03b85e9f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v54, v107);
					core::ptr::copy((v148 as u64) as *const u8, (v151 as u64) as *mut u8, 16);
					core::ptr::copy((v151 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
					v156 = v64.wrapping_add(((v122 & 65535u32)));
					v157 = (v87 as u64);
					v158 = (v94 as u64);
					v161 = (v158.wrapping_sub(((v90 as u64))).leading_zeros() as u64);
					v166 = v63.wrapping_add(v157.wrapping_mul(((64u32.wrapping_sub(((v161 as u32))) as u64))));
					if v68 {
						v172 = v68;
						break 'b28;
					} else {
						v170 = (v122.wrapping_shr(16u32 as u32) != 0u32);
						v172 = v170;
						break 'b28;
					}
				}
				v173 = any(&v4);
				if v173 {
					v175 = v62.wrapping_add(1u32);
					if v173 {
						if ((v175.wrapping_mul(128u32) < v37)) {
							(v62, v63, v64, v65, v66, v67, v68) = (v175, v166, v156, v135, v140, v145, v172);
							continue 'l3;
						} else {
							(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
							break 'b4;
						}
					} else {
						(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
						break 'b4;
					}
				} else {
					(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
					break 'b4;
				}
			}
		} else {
			(v75, v76, v77, v78, v79, v80) = ((9223372036854775807i64 as i64), v42, 0u64, 0u32, v42, false);
			break 'b4;
		}
	}
	'b10: {
		v81 = (v37 == 0u32);
		if v81 {
			v187 = (0i64 as i64);
			break 'b10;
		} else {
			v185 = i49d29d09765bedd6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, 0u32);
			v187 = v185;
			break 'b10;
		}
	}
	'b16: {
		if v81 {
			v194 = (0i64 as i64);
			break 'b16;
		} else {
			v191 = i49d29d09765bedd6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, v37.wrapping_sub(1u32));
			v192 = i9cd34b62026962ad(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v187, v191, v37);
			v194 = v192;
			break 'b16;
		}
	}
	'b22: {
		(((v35.wrapping_add(((a2 as u64))) as u64)) as *mut i64).write_unaligned(v75);
		(((v35.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned(v76);
		v204 = v35.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v205 = (cx.fp as u64).wrapping_add(12840);
		v206 = (((v205 as u64)) as *const u64).read_unaligned();
		(((v204 as u64)) as *mut u64).write_unaligned(v206);
		v210 = v35.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v211 = (cx.fp as u64).wrapping_add(12848);
		v212 = (((v211 as u64)) as *const i64).read_unaligned();
		(((v210 as u64)) as *mut i64).write_unaligned(v212);
		v216 = v35.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v217 = (cx.fp as u64).wrapping_add(12856);
		v218 = (((v217 as u64)) as *const u64).read_unaligned();
		(((v216 as u64)) as *mut u64).write_unaligned(v218);
		v222 = v35.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v223 = (cx.fp as u64).wrapping_add(12864);
		v224 = (((v223 as u64)) as *const i64).read_unaligned();
		(((v222 as u64)) as *mut i64).write_unaligned(v224);
		(((v35.wrapping_add(((a2.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v77);
		(((v35.wrapping_add(((a2.wrapping_add(56u32) as u64))) as u64)) as *mut u32).write_unaligned(v78);
		(((v35.wrapping_add(((a2.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((v35.wrapping_add(((a2.wrapping_add(64u32) as u64))) as u64)) as *mut i64).write_unaligned(v79);
		(((v35.wrapping_add(((a2.wrapping_add(72u32) as u64))) as u64)) as *mut i64).write_unaligned(v187);
		(((v35.wrapping_add(((a2.wrapping_add(80u32) as u64))) as u64)) as *mut i64).write_unaligned(v194);
		v252 = v35.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v80 {
			v256 = 1u32;
			break 'b22;
		} else {
			v256 = 0u32;
			break 'b22;
		}
	}
	(((v252 as u64)) as *mut u32).write_unaligned(v256);
	return ;
}

/// `src_item`, called.
pub(super) unsafe fn i623baaf2f4a2ea62(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: R<4>) {
	let mut v2: R<2>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: i64;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	v2 = k;
	v129 = fla((cx.fp as u64).wrapping_add(0), 4);
	v130 = (cx.fp as u64).wrapping_add(0);
	v131 = a2.wrapping_sub(v130);
	v132 = add64(v129, splat64(v131 as u64));
	v12 = 0u32;
	v14 = R([vdupq_n_u32(0); 2]);
	v17 = 0i64;
	v18 = fla((cx.fp as u64).wrapping_add(7424), 80);
	v20 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
	v21 = fla((cx.fp as u64).wrapping_add(9984), 80);
	i20e84aa10109a482(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v20);
	v23 = fla((cx.fp as u64).wrapping_add(27136), 80);
	cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v2, 80);
	v27 = ld_u64(((cx.fp as u64).wrapping_add(9984).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v29 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v33 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45) = (v2, v31, v29, a1, 0u32, v27, splat(v12 as u32), splat64(v17 as u64), splat(v12 as u32), v14, v33);
	'l1: loop {
		'b6: {
			v46 = sub_r(v36, v37);
			v47 = if804fffb506e0af0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v35, v18);
			v48 = add_r(v46, v47);
			v49 = clt_r(v38, v48);
			v50 = v49;
			v51 = bic_r(v35, v50);
			v52 = v39.wrapping_add(1u32);
			v54 = lda_u32(add64(a0, splat64(196u64 as u64)), v51);
			v57 = orr_r(v49, ceq_r(splat(v52 as u32), v54));
			v58 = and_r(v35, v57);
			v59 = any(&v58);
			if v59 {
				'b7: {
					sta_u8(a3, v58, and_r(cge_r(v38, v46), splat(1)));
					v63 = cne_r(lda_u8(a3, v58), R([vdupq_n_u32(0); 2]));
					v64 = v63;
					v65 = and_r(v58, v64);
					v66 = bic_r(v58, v64);
					v67 = any(&v65);
					if v67 {
						v78 = lda_u32(add64(v40, splat64(8u64 as u64)), v65);
						v79 = bsl_r(v65, v78, v41);
						v82 = i72569ecd878ae903(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v65, v40, 0u32, sub_r(add_r(v79, v38), v46), splat(1u32 as u32), 0u64);
						v84 = bsl_w(v65, v82, v42);
						v86 = bsl_r(v65, (lo::<2, 4>(v84)), v43);
						(v89, v90, v91) = (v86, v79, v84);
						break 'b7;
					} else {
						(v89, v90, v91) = (v43, v41, v42);
						break 'b7;
					}
				}
				v93 = bsl_r(v66, add_r(v37, v38), v89);
				{ let v = v93; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v58, v, o); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v95 = fla((cx.fp as u64).wrapping_add(15872), 80);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(7424), &v58, 80);
				v97 = orr_r(v44, v58);
				(v70, v71, v72, v73) = (v97, v90, v91, v93);
				break 'b6;
			} else {
				(v70, v71, v72, v73) = (v44, v41, v42, v43);
				break 'b6;
			}
		}
		'b10: {
			v74 = bic_r(v35, v70);
			v75 = any(&v74);
			if v75 {
				v100 = bsl_r(v74, sub_r(v38, v48), v38);
				v101 = fla((cx.fp as u64).wrapping_add(13312), 80);
				i20e84aa10109a482(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v74, a0, v45);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v74, 80);
				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(13312), &v74, 80);
				v106 = ld_u64(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v108 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v110 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v112 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v113 = bsl_w(v74, v106, v40);
				v114 = bsl_r(v74, v108, v37);
				v115 = bsl_r(v74, v110, v36);
				v116 = bsl_r(v74, v112, v45);
				(v119, v120, v121, v122, v123) = (v115, v114, v100, v113, v116);
				break 'b10;
			} else {
				(v119, v120, v121, v122, v123) = (v36, v37, v38, v40, v45);
				break 'b10;
			}
		}
		if v75 {
			if v75 {
				(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45) = (v74, v119, v120, v121, v52, v122, v71, v72, v73, v70, v123);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_header_items_inner`, called.
pub(super) unsafe fn i624cd5c84e147663(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words2(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enckeys`'s chunk of every lane.
pub(super) unsafe fn i626821bebb83ce68(cx: Cx) {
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
	if0e9a3398e59ca89(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

