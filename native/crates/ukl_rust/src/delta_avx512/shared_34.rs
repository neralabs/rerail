//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fb8b6bf9bef84ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ie41821192160e1fb(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ic4aeae647983f5ca(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ff9f78a34630b88(cx: Cx) {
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
	i68abd570a5e6d10d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_measure`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7001bcc50a9bc3ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v7: R<1>;
	let mut v18: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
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
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v185: i64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v148: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v182: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v236: R<2>;
	let mut v473: u64;
	let mut v237: R<2>;
	let mut v474: u64;
	let mut v238: R<2>;
	let mut v475: u64;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v286: bool;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v307: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v463: u32;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v321: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v329: R<2>;
	let mut v476: u64;
	let mut v330: R<2>;
	let mut v477: u64;
	let mut v331: R<2>;
	let mut v478: u64;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v367: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v455: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	v7 = k;
	v18 = R([vdupq_n_u32(0); 1]);
	v38 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v40 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v42 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), a2));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = add_r(v42, splat(4u32 as u32));
	v48 = add64(splat64(a1 as u64), cat_w(v46, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v46); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = add_r(v42, splat(8u32 as u32));
	v52 = add64(splat64(a1 as u64), cat_w(v50, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v50); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v54 = add_r(v42, splat(12u32 as u32));
	v56 = add64(splat64(a1 as u64), cat_w(v54, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v54); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v58 = ic41b41945f0d1da5(cx, fp.wrapping_add(17408), v7, a0, a2);
	v60 = ceq_r(v58, splat(4294967295u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		v65 = ib1c45eee33ebe147(cx, fp.wrapping_add(17408), v62, a0, v38, a2, 0u32);
		v66 = ib1c45eee33ebe147(cx, fp.wrapping_add(17408), v62, a0, v38, a2, 1u32);
		v67 = i3faadc3ccd4b8809(cx, fp.wrapping_add(17408), v62, a0, a1, v65, v66);
		v68 = id4d026170d5ed210(cx, fp.wrapping_add(17408), v62, a0, v65, v66, true, (0i64 as i64), (0i64 as i64));
		(v71, v72, v73, v74, v75, v76, v77) = (v62, v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v78 = any(&v71);
				if v78 {
					v84 = cne_r(v72, splat(4294967295u32 as u32));
					v85 = and_r(v71, v84);
					v86 = any(&v85);
					if v86 {
						'b13: {
							v89 = i5784cd38968006d9(cx, fp.wrapping_add(25088), v85, a0, splat(v40 as u32), v72, splat(2u32 as u32));
							v90 = bsl_w(v85, v89, v73);
							v91 = i5784cd38968006d9(cx, fp.wrapping_add(25088), v85, a0, splat(v40 as u32), v72, splat(3u32 as u32));
							v92 = bsl_w(v85, v91, v74);
							v93 = bsl_r(v85, splat(if false { u32::MAX } else { 0 }), v75);
							v94 = ibf29c35abedc7812(cx, fp.wrapping_add(17408), v85, a0, v65, v66, v90, v92);
							v95 = i5784cd38968006d9(cx, fp.wrapping_add(17408), v85, a0, splat(v40 as u32), v72, splat(4u32 as u32));
							v97 = bsl_r(v85, add_r(v76, splat(1u32 as u32)), v76);
							v98 = cgt_r(v94, splat(16u32 as u32));
							v101 = and_r(v98, ceq_r(v77, splat(0u32 as u32)));
							v102 = and_r(v85, v101);
							v103 = bsl_r(v102, splat(2u32 as u32), v77);
							v105 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
							v108 = eq64(v95, splat64(((v105 as i64)) as u64));
							v109 = and_r(v85, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i5784cd38968006d9(cx, fp.wrapping_add(17408), v109, a0, splat(v40 as u32), v72, splat(5u32 as u32));
								v115 = ceq_r(v94, splat(0u32 as u32));
								v116 = bic_r(v109, v115);
								v119 = i8b7a13829fcd1287(cx, fp.wrapping_add(17408), v109, a1, v113, bsl_r(v116, sub_r(v94, splat(1u32 as u32)), splat(0u32 as u32)));
								v120 = ceq_r(v119, splat(4294967295u32 as u32));
								v123 = and_r(v120, ceq_r(v103, splat(0u32 as u32)));
								v124 = and_r(v109, v123);
								v125 = bsl_r(v124, splat(10u32 as u32), v103);
								(v128, v129) = (v109, v125);
								break 'b13;
							} else {
								(v128, v129) = (v18, v103);
								break 'b13;
							}
						}
						'b21: {
							v130 = bic_r(v85, v128);
							v131 = bic_r(v130, v61);
							v132 = any(&v131);
							if v132 {
								'b24: {
									v135 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
									v137 = eq64(v95, splat64(((v135 as i64)) as u64));
									v138 = v137;
									v139 = bic_r(v131, v138);
									v140 = any(&v139);
									if v140 {
										v148 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
										v151 = bsl_r(v139, eq64(v95, splat64(((v148 as i64)) as u64)), v137);
										v154 = v151;
										break 'b24;
									} else {
										v154 = v137;
										break 'b24;
									}
								}
								v155 = v154;
								v156 = and_r(v131, v155);
								v157 = orr_r(v128, v156);
								v158 = bic_r(v131, v157);
								v159 = bic_r(v158, v61);
								v160 = any(&v159);
								if v160 {
									v162 = fla((fp as u64).wrapping_add(10496), 4);
									v163 = i5784cd38968006d9(cx, fp.wrapping_add(17408), v159, a0, splat(v40 as u32), v72, splat(5u32 as u32));
									v164 = i83af6818abe595aa(cx, fp.wrapping_add(17408), v159, a1, v163, v94);
									{ let v = v164; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v159, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v166 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v167 = cne_r(v166, splat(4294967295u32 as u32));
									v169 = and_r(v167, ceq_r(v67, R([vdupq_n_u32(0); 1])));
									v170 = v169;
									v171 = and_r(v159, v170);
									v172 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v174 = and_r(v169, cne_r(v172, splat(6u32 as u32)));
									v177 = and_r(v174, ceq_r(v129, splat(0u32 as u32)));
									v178 = and_r(v159, v177);
									v179 = bsl_r(v178, splat(3u32 as u32), v129);
									v143 = v179;
									break 'b21;
								} else {
									v143 = v129;
									break 'b21;
								}
							} else {
								v143 = v129;
								break 'b21;
							}
						}
						v144 = bic_r(v85, v61);
						v145 = any(&v144);
						if v145 {
							v182 = i176712f726286e84(cx, fp.wrapping_add(17408), v144, a0, v65, v66, v93, v90, v92);
							(v71, v72, v73, v74, v75, v76, v77) = (v144, v182, v90, v92, v93, v97, v143);
							continue 'l3;
						} else {
							(v80, v81) = (v97, v143);
							break 'b8;
						}
					} else {
						(v80, v81) = (v76, v77);
						break 'b8;
					}
				} else {
					(v80, v81) = (v76, v77);
					break 'b8;
				}
			}
			if v63 {
				'b18: {
					v185 = ((-1i64 as i32) as i64);
					v186 = ie058641407d52686(cx, fp.wrapping_add(17408), v62, a0, v65, v66, v185, v185);
					v187 = add_r(v42, splat(16u32 as u32));
					v190 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v62, v187), 1);
					v192 = (((a1.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(v42, splat(20u32 as u32));
					v196 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v62, v193), 1);
					v198 = add_r(splat(v192 as u32), mul_r(splat(184u32 as u32), v196));
					v200 = cgt_r(v80, splat(64u32 as u32));
					v201 = and_r(v62, v200);
					v202 = bic_r(v62, v200);
					v203 = bsl_r(v201, splat(1u32 as u32), v81);
					v204 = cgt_r(v186, splat(16u32 as u32));
					v207 = and_r(v204, ceq_r(v203, splat(0u32 as u32)));
					v208 = and_r(v202, v207);
					v209 = bsl_r(v208, splat(2u32 as u32), v203);
					v210 = ceq_r(v209, splat(0u32 as u32));
					v213 = and_r(v210, cgt_r(v190, splat(0u32 as u32)));
					v214 = and_r(v62, v213);
					v215 = any(&v214);
					if v215 {
						v218 = ib68c01ff0f27ef44(cx, fp.wrapping_add(17408), v214, a0, a1, v198, v190, v65, v66, v67);
						v219 = bsl_r(v214, v218, v209);
						v222 = v219;
						break 'b18;
					} else {
						v222 = v209;
						break 'b18;
					}
				}
				'b27: {
					v224 = cne_r(v222, splat(0u32 as u32));
					v225 = and_r(v62, v224);
					v226 = any(&v225);
					if v226 {
						{ let i = words1(v54); stj_u32(v225, v222, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v229 = orr_r(v61, v225);
						v232 = v229;
						break 'b27;
					} else {
						v232 = v61;
						break 'b27;
					}
				}
				v233 = bic_r(v62, v232);
				v234 = any(&v233);
				if v234 {
					v236 = fla((fp as u64).wrapping_add(10496), 4);
					v473 = (fp as u64).wrapping_add(10496);
					v237 = fla((fp as u64).wrapping_add(10752), 4);
					v474 = (fp as u64).wrapping_add(10752);
					v238 = fla((fp as u64).wrapping_add(11008), 4);
					v475 = (fp as u64).wrapping_add(11008);
					v239 = ie5e5113bf03cfacc(cx, fp.wrapping_add(17408), v233, splat64(a0 as u64), splat64(a1 as u64), v65, v66, 0u32, splat(0u32 as u32), v198, v190, v473, v474, v475);
					v240 = v67;
					v241 = bic_r(v233, v240);
					v243 = add_r(v239, bsl_r(v241, splat(1u32 as u32), splat(0u32 as u32)));
					v244 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v247 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v243, splat(1u32 as u32))));
					v250 = add_r(v247, mul_r(splat(4u32 as u32), add_r(v244, v186)));
					v251 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v253 = bsl_r(v241, add_r(splat(2u32 as u32), v251), splat(1u32 as u32));
					v254 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					(v257, v258, v259, v260, v261, v262) = (v233, 0u32, v250, v243, v254, v253);
					'l32: loop {
						'b37: {
							v263 = any(&v257);
							if v263 {
								v271 = clt_r(splat(v258 as u32), v190);
								v272 = and_r(v257, v271);
								v273 = any(&v272);
								if v273 {
									'b43: {
										v276 = 184u32.wrapping_mul(v258);
										v277 = add_r(v198, splat(v276 as u32));
										if v273 {
											(v280, v281, v282, v283, v284, v285) = (v272, 1u32, v259, v260, v261, v262);
											'l42: loop {
												'b48: {
													v286 = (v281 == 1u32);
													if v286 {
														v297 = add_r(v277, splat(32u32 as u32));
														v300 = ld_u32(base_on(&v280, 0u64.wrapping_add((a1 as u64))), ix_on(v280, v297), 1);
														v307 = v300;
														break 'b48;
													} else {
														v302 = add_r(v277, splat(36u32 as u32));
														v305 = ld_u32(base_on(&v280, 0u64.wrapping_add((a1 as u64))), ix_on(v280, v302), 1);
														v307 = v305;
														break 'b48;
													}
												}
												'b51: {
													if v286 {
														v309 = add_r(v277, splat(16u32 as u32));
														v312 = ld_u32(base_on(&v280, 0u64.wrapping_add((a1 as u64))), ix_on(v280, v309), 1);
														v313 = R([{ let r = 0usize; vpopcntq_u32(v312.0[r]) }]);
														v321 = v313;
														break 'b51;
													} else {
														v315 = add_r(v277, splat(12u32 as u32));
														v318 = ld_u32(base_on(&v280, 0u64.wrapping_add((a1 as u64))), ix_on(v280, v315), 1);
														v319 = add_r(v318, splat(1u32 as u32));
														v321 = v319;
														break 'b51;
													}
												}
												'b56: {
													v323 = ceq_r(v307, splat(0u32 as u32));
													v324 = and_r(v280, v323);
													v325 = bic_r(v280, v324);
													v326 = bic_r(v325, v232);
													v327 = any(&v326);
													if v327 {
														'b57: {
															v329 = fla((fp as u64).wrapping_add(14080), 4);
															v476 = (fp as u64).wrapping_add(14080);
															v330 = fla((fp as u64).wrapping_add(14336), 4);
															v477 = (fp as u64).wrapping_add(14336);
															v331 = fla((fp as u64).wrapping_add(14592), 4);
															v478 = (fp as u64).wrapping_add(14592);
															v332 = ie5e5113bf03cfacc(cx, fp.wrapping_add(17408), v326, splat64(a0 as u64), splat64(a1 as u64), v65, v66, v281, v277, v198, v190, v476, v477, v478);
															v333 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]);
															v334 = add_r(v332, splat(1u32 as u32));
															v336 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), v334));
															v339 = add_r(v336, mul_r(splat(4u32 as u32), add_r(v333, v321)));
															v341 = cgt_r(v339, v282);
															v342 = and_r(v326, v341);
															v343 = bsl_r(v342, v339, v282);
															v345 = cgt_r(v332, v283);
															v346 = and_r(v326, v345);
															v347 = bsl_r(v346, v332, v283);
															v348 = add_r(v277, splat(4u32 as u32));
															v351 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v326, v348), 1);
															v352 = (v281 == 2u32);
															if v352 {
																v363 = bsl_r(v326, ceq_r(v67, R([vdupq_n_u32(0); 1])), splat(if v352 { u32::MAX } else { 0 }));
																v366 = v363;
																break 'b57;
															} else {
																v366 = splat(if v352 { u32::MAX } else { 0 });
																break 'b57;
															}
														}
														'b64: {
															v367 = ceq_r(v351, splat(3u32 as u32));
															v371 = and_r(v366, orr_r(v367, ceq_r(v351, splat(4u32 as u32))));
															v372 = and_r(v326, v371);
															v373 = any(&v372);
															if v373 {
																v375 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																v376 = add_r(v277, splat(12u32 as u32));
																v379 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v372, v376), 1);
																v381 = add_r(add_r(v375, v379), splat(1u32 as u32));
																v384 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v334, splat(1u32 as u32))));
																v387 = add_r(v384, mul_r(splat(4u32 as u32), add_r(v381, v321)));
																v389 = cgt_r(v387, v343);
																v390 = and_r(v372, v389);
																v391 = bsl_r(v390, v387, v343);
																v393 = cgt_r(v334, v347);
																v394 = and_r(v372, v393);
																v395 = bsl_r(v394, v334, v347);
																(v398, v399) = (v391, v395);
																break 'b64;
															} else {
																(v398, v399) = (v343, v347);
																break 'b64;
															}
														}
														'b69: {
															v400 = add_r(v277, splat(44u32 as u32));
															v403 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v326, v400), 1);
															if v352 {
																v407 = bsl_r(v326, cne_r(and_r(v403, splat(7u32 as u32)), splat(0u32 as u32)), splat(if v352 { u32::MAX } else { 0 }));
																v410 = v407;
																break 'b69;
															} else {
																v410 = splat(if v352 { u32::MAX } else { 0 });
																break 'b69;
															}
														}
														'b72: {
															v411 = v410;
															v412 = and_r(v326, v411);
															v413 = any(&v412);
															if v413 {
																v415 = add_r(v277, splat(12u32 as u32));
																v418 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v412, v415), 1);
																v419 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																v424 = add_r(v336, mul_r(splat(4u32 as u32), add_r(v419, R([{ let r = 0usize; vshlq_u32(and_r(v403, splat(16711680u32 as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]))));
																v425 = mul_r(splat(2u32 as u32), v418);
																v429 = add_r(splat(36u32 as u32), mul_r(splat(4u32 as u32), add_r(v425, add_r(v418, splat(1u32 as u32)))));
																v431 = cgt_r(v424, v398);
																v432 = and_r(v412, v431);
																v433 = bsl_r(v432, v424, v398);
																v435 = cgt_r(v429, v433);
																v436 = and_r(v412, v435);
																v437 = bsl_r(v436, v429, v433);
																v439 = cgt_r(splat(2u32 as u32), v399);
																v440 = and_r(v412, v439);
																v441 = bsl_r(v440, splat(2u32 as u32), v399);
																(v444, v445) = (v437, v441);
																break 'b72;
															} else {
																(v444, v445) = (v398, v399);
																break 'b72;
															}
														}
														v446 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v448 = cgt_r(v446, v284);
														v449 = and_r(v326, v448);
														v450 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v451 = bsl_r(v449, v450, v284);
														v453 = bsl_r(v326, add_r(v285, v307), v285);
														(v355, v356, v357, v358) = (v444, v445, v451, v453);
														break 'b56;
													} else {
														(v355, v356, v357, v358) = (v282, v283, v284, v285);
														break 'b56;
													}
												}
												v359 = bic_r(v280, v232);
												v360 = any(&v359);
												if v360 {
													v455 = v281.wrapping_add(1u32);
													if v360 {
														if ((v455 <= 2u32)) {
															(v280, v281, v282, v283, v284, v285) = (v359, v455, v355, v356, v357, v358);
															continue 'l42;
														} else {
															(v288, v289, v290, v291) = (v355, v356, v357, v358);
															break 'b43;
														}
													} else {
														(v288, v289, v290, v291) = (v355, v356, v357, v358);
														break 'b43;
													}
												} else {
													(v288, v289, v290, v291) = (v355, v356, v357, v358);
													break 'b43;
												}
											}
										} else {
											(v288, v289, v290, v291) = (v259, v260, v261, v262);
											break 'b43;
										}
									}
									v292 = bic_r(v272, v232);
									v293 = any(&v292);
									if v293 {
										v463 = v258.wrapping_add(1u32);
										(v257, v258, v259, v260, v261, v262) = (v292, v463, v288, v289, v290, v291);
										continue 'l32;
									} else {
										(v265, v266, v267, v268) = (v288, v291, v289, v290);
										break 'b37;
									}
								} else {
									(v265, v266, v267, v268) = (v259, v262, v260, v261);
									break 'b37;
								}
							} else {
								(v265, v266, v267, v268) = (v259, v262, v260, v261);
								break 'b37;
							}
						}
						if v234 {
							{ let i = words1(v42); stj_u32(v233, v265, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words1(v46); stj_u32(v233, v266, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words1(v50); stj_u32(v233, orr_r(v267, R([{ let r = 0usize; vshlq_u32(v268.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `wv_xtrace`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7018af92a663e88a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: u32;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v17 = 0i64;
		v33 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v40 = and_r(a2, splat(255u32 as u32));
		v42 = and_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v44 = and_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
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
					v92 = bsl_w(v75, cat_w(v90, R([vdupq_n_u32(0); 1])), v69);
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
					v110 = if8df80e4d7e18b99(cx, fp.wrapping_add(12800), v98, v37, v109, v40);
					v111 = add_r(v110, splat(4u32 as u32));
					v114 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v111), 1);
					v115 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(12800), v98, v39, v114);
					v116 = add_r(v110, splat(12u32 as u32));
					v118 = add64(splat64(v37 as u64), cat_w(v116, R([vdupq_n_u32(0); 1])));
					v119 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v116), 1);
					v123 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
					v124 = and_r(v98, v123);
					v125 = bic_r(v98, v123);
					v126 = any(&v124);
					if v126 {
						v130 = ie625f28ae00be32c(cx, fp.wrapping_add(12800), v124, v39, a0.wrapping_add(200u64), v115);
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
						v150 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v143 as u64))) as *const u32, v146.0[r], v137.0[r]) }]);
						v151 = i7a377461558249a5(cx, fp.wrapping_add(20992), v137, a0, v150);
						v152 = add_r(splat(4u32 as u32), v40);
						v153 = (((v101 as u64)) as *const u32).read_unaligned();
						v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), a1), v152)));
						v160 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v137, v157), 1);
						v161 = ia3d6463adae6f619(cx, fp.wrapping_add(12800), v137, v151, v160, v42);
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
						v183 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v180.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
						v184 = v183;
						v185 = and_r(v168, v184);
						v186 = any(&v185);
						if v186 {
							v189 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v185, v116), 1);
							v193 = bsl_r(v185, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v189.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), v183);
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
						v200 = bsl_r(v198, sub_r(R([vdupq_n_u32(0); 1]), v179), v179);
						v201 = add_r(splat(4u32 as u32), v40);
						v202 = (((v101 as u64)) as *const u32).read_unaligned();
						v206 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v202 as u32), a1), v201)));
						v209 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v168, v206), 1);
						v210 = a0.wrapping_add(200u64);
						v211 = id7f0179b6aeeb19b(cx, fp.wrapping_add(12800), v168, v39, v210, v115);
						v213 = cne_r(and_r(v209, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v216 = and_r(v213, cne_r(v211, splat(4294967295u32 as u32)));
						v217 = and_r(v168, v216);
						v218 = any(&v217);
						if v218 {
							v220 = ib035c3067478ba9b(cx, fp.wrapping_add(12800), v217, a0, v210, v211, v209, v42);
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
								v255 = bsl_r(v253, sub_r(R([vdupq_n_u32(0); 1]), v200), v200);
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
							v270 = i6ecc327aca2e85f6(cx, fp.wrapping_add(12800), v264, a0, a1, v115, and_r(R([{ let r = 0usize; vshlq_u32(v267.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), v261);
							v271 = ide8d86897436bd34(cx, fp.wrapping_add(12800), v264, a0, v39, v115, v270, v262, v42);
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

