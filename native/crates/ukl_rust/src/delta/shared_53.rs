//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_encwords_items`'s chunk of every lane.
pub(super) unsafe fn ib3b9c2013ab75029(cx: Cx) {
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
	i11de55d04bf9b766(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_get`, called.
pub(super) unsafe fn ib3bc82a388e06b00(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v30: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v30 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla((cx.fp as u64).wrapping_add(7936), 80);
				v17 = fla((cx.fp as u64).wrapping_add(7424), 4);
				v18 = fla((cx.fp as u64).wrapping_add(7680), 1);
				v19 = fla((cx.fp as u64).wrapping_add(10496), 80);
				ic7bd6a0b383620dd(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), splat(a1 as u32), v17, v18);
				v21 = fla((cx.fp as u64).wrapping_add(30208), 80);
				cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
					v33 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v11, v32);
					v34 = fla((cx.fp as u64).wrapping_add(20224), 80);
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(32256), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v26, 80);
					v38 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, v34, v32, splat(a2 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
				v45 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v27, v16, v44, splat(a2 as u32));
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `k0_pass_count_items_n`, called.
pub(super) unsafe fn ib3c49887246f0c23(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `wave_retract_clear_inner`, called.
pub(super) unsafe fn ib3c4efe761b1daa7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<2>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<2>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<2>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<2>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<2>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<2>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<2>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			'b13: {
				v121 = v79.wrapping_add(20u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v129 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
					v132 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = 320u32.wrapping_add(v132);
					v135 = (((v130.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = v133.wrapping_sub(v135).checked_div(4u32).unwrap_or(0);
					v140 = v137;
					break 'b13;
				} else {
					v140 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v142 = clt_r(v90, splat(v140 as u32));
				v143 = and_r(v109, v142);
				v144 = any(&v143);
				if v144 {
					v146 = v76.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
					v169 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = 320u32.wrapping_add(v169);
					v172 = (((v167.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v174 = v170.wrapping_sub(v172).checked_div(4u32).unwrap_or(0);
					v177 = v174;
					break 'b19;
				} else {
					v177 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v179 = clt_r(v90, splat(v177 as u32));
				v180 = and_r(v109, v179);
				v181 = any(&v180);
				if v181 {
					v183 = v76.wrapping_add(12u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = 320u32.wrapping_add(v206);
					v209 = (((v204.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v211 = v207.wrapping_sub(v209).checked_div(4u32).unwrap_or(0);
					v214 = v211;
					break 'b25;
				} else {
					v214 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v216 = clt_r(v90, splat(v214 as u32));
				v217 = and_r(v109, v216);
				v218 = any(&v217);
				if v218 {
					v220 = v76.wrapping_add(16u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
					v243 = (((v241.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v244 = 320u32.wrapping_add(v243);
					v246 = (((v241.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v248 = v244.wrapping_sub(v246).checked_div(4u32).unwrap_or(0);
					v251 = v248;
					break 'b31;
				} else {
					v251 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v253 = clt_r(v90, splat(v251 as u32));
				v254 = and_r(v109, v253);
				v255 = any(&v254);
				if v255 {
					v257 = v76.wrapping_add(20u64);
					v258 = (((v257 as u64)) as *const u32).read_unaligned();
					v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
					v280 = (((v278.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v281 = 320u32.wrapping_add(v280);
					v283 = (((v278.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v285 = v281.wrapping_sub(v283).checked_div(4u32).unwrap_or(0);
					v288 = v285;
					break 'b37;
				} else {
					v288 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v290 = clt_r(v90, splat(v288 as u32));
				v291 = and_r(v109, v290);
				v292 = any(&v291);
				if v292 {
					v294 = v76.wrapping_add(24u64);
					v295 = (((v294 as u64)) as *const u32).read_unaligned();
					v296 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
					v317 = (((v315.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v318 = 320u32.wrapping_add(v317);
					v320 = (((v315.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v322 = v318.wrapping_sub(v320).checked_div(4u32).unwrap_or(0);
					v325 = v322;
					break 'b43;
				} else {
					v325 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v327 = clt_r(v90, splat(v325 as u32));
				v328 = and_r(v109, v327);
				v329 = any(&v328);
				if v329 {
					v331 = v76.wrapping_add(28u64);
					v332 = (((v331 as u64)) as *const u32).read_unaligned();
					v333 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
					v354 = (((v352.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v355 = 320u32.wrapping_add(v354);
					v357 = (((v352.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v359 = v355.wrapping_sub(v357).checked_div(4u32).unwrap_or(0);
					v362 = v359;
					break 'b49;
				} else {
					v362 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v364 = clt_r(v90, splat(v362 as u32));
				v365 = and_r(v109, v364);
				v366 = any(&v365);
				if v366 {
					v368 = v76.wrapping_add(32u64);
					v369 = (((v368 as u64)) as *const u32).read_unaligned();
					v370 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
					v391 = (((v389.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v392 = 320u32.wrapping_add(v391);
					v394 = (((v389.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v396 = v392.wrapping_sub(v394).checked_div(4u32).unwrap_or(0);
					v399 = v396;
					break 'b55;
				} else {
					v399 = 0u32;
					break 'b55;
				}
			}
			v401 = clt_r(v90, splat(v399 as u32));
			v402 = and_r(v109, v401);
			v403 = any(&v402);
			if v403 {
				v405 = v76.wrapping_add(36u64);
				v406 = (((v405 as u64)) as *const u32).read_unaligned();
				v407 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words2(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cache_commit_commit_items_inner`, called.
pub(super) unsafe fn ib3cd43196f961eae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `one_level`, called.
pub(super) unsafe fn ib42fd7091ccf9b94(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v66: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v103: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v96: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v135: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v147: R<2>;
	let mut v153: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v177: bool;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v179: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v30 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v31 = v30.wrapping_sub(1u32);
	v33 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
	v36 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v3, v33), 1);
	v37 = add_r(a2, splat(1u32 as u32));
	v38 = i051497f9665e3d26(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v19, v31);
	(v40, v41) = (v3, a2);
	'l1: loop {
		'b6: {
			v42 = any(&v40);
			if v42 {
				'b7: {
					v44 = cgt_r(v41, splat(0u32 as u32));
					v45 = v44;
					v46 = and_r(v40, v45);
					v47 = any(&v46);
					if v47 {
						v52 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), sub_r(v41, splat(1u32 as u32))));
						v55 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v46, v52), 1);
						v56 = i281e41c2fa208785(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v46, a0, v38, v31, v55, v36);
						v57 = bsl_r(v46, v56, v44);
						v60 = v57;
						break 'b7;
					} else {
						v60 = v44;
						break 'b7;
					}
				}
				v61 = v60;
				v62 = and_r(v40, v61);
				v63 = any(&v62);
				if v63 {
					v66 = bsl_r(v62, sub_r(v41, splat(1u32 as u32)), v41);
					(v40, v41) = (v62, v66);
					continue 'l1;
				} else {
					(v69, v70) = (v3, v37);
					break 'b6;
				}
			} else {
				(v69, v70) = (v3, v37);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v71 = any(&v69);
				if v71 {
					'b15: {
						v74 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v75 = clt_r(v70, splat(v74 as u32));
						v76 = v75;
						v77 = and_r(v69, v76);
						v78 = any(&v77);
						if v78 {
							v82 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), v70));
							v85 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v77, v82), 1);
							v86 = i281e41c2fa208785(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v77, a0, v38, v31, v85, v36);
							v87 = bsl_r(v77, v86, v75);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v75;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v69, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v70);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v120 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v100));
							v123 = ld_u32(base_on(&v118, 0u64.wrapping_add((v20 as u64))), ix_on(v118, v120), 1);
							v126 = and_r(v116, ceq_r(v123, splat(1u32 as u32)));
							v127 = and_r(v112, v126);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v101);
							v129 = orr_r(v102, v127);
							v130 = bic_r(v112, v129);
							v131 = any(&v130);
							if v131 {
								v135 = bsl_r(v130, add_r(v100, splat(1u32 as u32)), v100);
								(v99, v100, v101, v102) = (v130, v135, v128, v129);
								continue 'l14;
							} else {
								(v105, v106) = (v129, v128);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b28: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						v138 = fla((cx.fp as u64).wrapping_add(10496), 368);
						v139 = fla((cx.fp as u64).wrapping_add(22272), 368);
						i0b79773035184901(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v107, a0, v26, v28, v36, v38, v31);
						v141 = fla((cx.fp as u64).wrapping_add(66560), 368);
						cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(66560), &v107, 368);
						cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(22272), &v107, 368);
						v144 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v107, v138);
						(v149, v150, v151, v152) = (v107, v144, v105, v106);
						'l27: loop {
							'b33: {
								v153 = any(&v149);
								if v153 {
									v161 = cne_r(v150, splat(4294967295u32 as u32));
									v162 = and_r(v149, v161);
									v163 = any(&v162);
									if v163 {
										v166 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v162, a0, v26, v150);
										v167 = fla((cx.fp as u64).wrapping_add(42240), 80);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v162, a0, v166);
										v169 = fla((cx.fp as u64).wrapping_add(54272), 80);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v162, 80);
										v171 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v162, v167, v150, splat(v31 as u32));
										(v174, v175, v176) = (v162, v41, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v177 = any(&v174);
												if v177 {
													v189 = clt_r(v175, v70);
													v192 = and_r(v189, ceq_r(v176, R([vdupq_n_u32(0); 2])));
													v193 = and_r(v174, v192);
													v194 = any(&v193);
													if v194 {
														'b44: {
															v197 = mul_r(splat(4u32 as u32), v175);
															v198 = add_r(splat(v24 as u32), v197);
															v201 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v193, v198), 1);
															v202 = cne_r(v201, splat(1u32 as u32));
															v203 = v202;
															v204 = and_r(v193, v203);
															v205 = any(&v204);
															if v205 {
																v208 = add_r(splat(v22 as u32), v197);
																v211 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v204, v208), 1);
																v212 = i4704ce96438e6424(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v204, a0, v211, v31);
																v214 = bsl_r(v204, eq64(v212, v171), v202);
																v217 = v214;
																break 'b44;
															} else {
																v217 = v202;
																break 'b44;
															}
														}
														v218 = bsl_r(v193, v217, v176);
														v219 = bic_r(v193, v151);
														v220 = any(&v219);
														if v220 {
															v223 = bsl_r(v219, add_r(v175, splat(1u32 as u32)), v175);
															(v174, v175, v176) = (v219, v223, v218);
															continue 'l34;
														} else {
															v179 = v218;
															break 'b39;
														}
													} else {
														v179 = v176;
														break 'b39;
													}
												} else {
													v179 = v176;
													break 'b39;
												}
											}
											v180 = bic_r(v162, v151);
											v182 = ceq_r(v179, R([vdupq_n_u32(0); 2]));
											v183 = and_r(v180, v182);
											v184 = bsl_r(v183, splat(if false { u32::MAX } else { 0 }), v152);
											v185 = orr_r(v151, v183);
											v186 = bic_r(v162, v185);
											v187 = any(&v186);
											if v187 {
												v226 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v186, v138);
												v227 = bsl_r(v186, v226, v150);
												(v149, v150, v151, v152) = (v186, v227, v185, v184);
												continue 'l27;
											} else {
												(v155, v156) = (v185, v184);
												break 'b33;
											}
										}
									} else {
										(v155, v156) = (v151, v152);
										break 'b33;
									}
								} else {
									(v155, v156) = (v151, v152);
									break 'b33;
								}
							}
							v157 = bic_r(v107, v155);
							v158 = bsl_r(v157, splat(if true { u32::MAX } else { 0 }), v156);
							v147 = v158;
							break 'b28;
						}
					} else {
						v147 = v106;
						break 'b28;
					}
				}
				return v147;
			}
		}
	}
}

/// `enc_cost`, called.
pub(super) unsafe fn ib4327c30f88ac589(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `wave_head_header`'s chunk of every lane.
pub(super) unsafe fn ib437cb2757622fc4(cx: Cx) {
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
	i46c12c18e25f1c2f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_passes_more`, called.
pub(super) unsafe fn ib4b1825e79c3a574(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v1 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 144);
		v10 = fla((cx.fp as u64).wrapping_add(12032), 144);
		i3d72772757c8c659(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v12 = fla((cx.fp as u64).wrapping_add(31744), 144);
		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(31744), &v1, 144);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(12032), &v1, 144);
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v16);
		v18 = fla((cx.fp as u64).wrapping_add(7552), 144);
		v19 = ld_u32(((cx.fp as u64).wrapping_add(7552)) as *const u8, iota(0), 144);
		v20 = fla((cx.fp as u64).wrapping_add(7532), 144);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7532)) as *const u8, iota(0), 144);
		v23 = add64(splat64(v17 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v19), 1);
		v26 = cge_r(v24, v21);
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = mul_r(splat(16u32 as u32), v24);
			{ let i = words2(v19); stj_u32(v28, v31, |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v33 = add_r(v19, splat(4u32 as u32));
			v35 = add64(splat64(v17 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
			v36 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v28, v33), 1);
			{ let i = words2(v33); stj_u32(v28, eor_r(v36, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v40 = bsl_r(v28, clt_r(v31, v21), splat(if false { u32::MAX } else { 0 }));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v43;
}

/// `merge_encplan_items`'s chunk of every lane.
pub(super) unsafe fn ib4d1a74204293f5c(cx: Cx) {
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
	ic93d93b0216869dd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `room_add`, called.
pub(super) unsafe fn ib4dad7ec84f54620(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	v0 = k;
	v12 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (cx.fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (cx.fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i1ae7be271019adb6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, splat(0u32 as u32));
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(v35, v31);
				v41 = and_r(v38, clt_r(v35, splat(9u32 as u32)));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a2, mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v49 = add_r(v21, splat(32u32 as u32));
					v51 = add_r(v49, mul_r(splat(4u32 as u32), v35));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = lda_u32(v48, v42);
					sta_u32(v48, v42, add_r(v55, v54));
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35) = (v58, v63);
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

/// `text_utf8`, called.
pub(super) unsafe fn ib4e53be7f67813ad(cx: Cx, k: R<2>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn ib4ebafba008fb934(cx: Cx) {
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
	ie5952bf3a3b74b52(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_lines_list_inner`, called.
pub(super) unsafe fn ib51a6356da9f5c73(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v126: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v10, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v10, v95);
		v97 = bic_r(v10, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v111 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v110);
			v113 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v114 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v113);
			v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
			v118 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
			(v121, v122, v123) = (v97, splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v124 = any(&v121);
					if v124 {
						v135 = clt_r(v122, splat(v116 as u32));
						v136 = and_r(v121, v135);
						v137 = any(&v136);
						if v137 {
							'b19: {
								v142 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v122)), splat(416u32 as u32));
								v145 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v136, v142), 1);
								v147 = cne_r(v145, splat(0u32 as u32));
								v148 = and_r(v136, v147);
								v149 = any(&v148);
								if v149 {
									v153 = add_r(splat(v118 as u32), mul_r(splat(4u32 as u32), v123));
									{ let i = words2(v153); stj_u32(v148, v122, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v158 = bsl_r(v148, add_r(v123, splat(1u32 as u32)), v123);
									v161 = v158;
									break 'b19;
								} else {
									v161 = v123;
									break 'b19;
								}
							}
							v162 = bic_r(v136, v96);
							v163 = any(&v162);
							if v163 {
								v166 = bsl_r(v162, add_r(v122, splat(1u32 as u32)), v122);
								(v121, v122, v123) = (v162, v166, v161);
								continue 'l11;
							} else {
								v126 = v161;
								break 'b16;
							}
						} else {
							v126 = v123;
							break 'b16;
						}
					} else {
						v126 = v123;
						break 'b16;
					}
				}
				(((v114.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v126)[last(&v97)] as u32));
				(((v114.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v114.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v116);
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_t_ld`, called.
pub(super) unsafe fn ib52e7911f7a7e42a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `probe_of_words`, called.
pub(super) unsafe fn ib53096856c09dd40(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v26: R<4>;
	let mut v46: R<2>;
	v0 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6656), 368);
	v10 = fla((cx.fp as u64).wrapping_add(18432), 368);
	ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v12 = fla((cx.fp as u64).wrapping_add(60416), 368);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v15 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v22, v23) = (v0, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v22);
			if v24 {
				v30 = clt_r(v23, a4);
				v31 = and_r(v22, v30);
				v32 = any(&v31);
				if v32 {
					v35 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v36 = cat_w(v23, R([vdupq_n_u32(0); 2]));
					v39 = shlv64(v36, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v23), R([vdupq_n_u32(0); 2]))), splat(63)));
					v40 = ld_u64(((cx.fp as u64).wrapping_add(6936)) as *const u8, iota(0), 368);
					{ let i = words2(iota(0)); stj_u64(v31, orr_r(v40, v39), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v32 {
						v46 = bsl_r(v31, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23) = (v31, v46);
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
		v26 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `po_walk`, called.
pub(super) unsafe fn ib5ba483ef56df907(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<4>, a7: bool, a8: R<4>) -> R<2> {
	let mut v7: R<2>;
	let mut v21: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<4>;
	let mut v50: u32;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v56: R<2>;
	let mut v62: bool;
	let mut v81: bool;
	let mut v64: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v102: bool;
	let mut v636: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v645: u32;
	let mut v646: R<2>;
	let mut v643: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v647: u64;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v273: R<2>;
	let mut v660: R<4>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v255: R<2>;
	let mut v294: bool;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v296: R<2>;
	let mut v669: u32;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v346: bool;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v222: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v223: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v337: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<4>;
	let mut v588: R<4>;
	let mut v590: R<4>;
	let mut v591: R<4>;
	let mut v594: R<4>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v595: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v551: R<2>;
	let mut v600: R<4>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v608: R<4>;
	let mut v609: R<4>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v620: R<4>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: u64;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v626: R<4>;
	let mut v628: R<4>;
	let mut v630: R<4>;
	let mut v632: R<2>;
	let mut v438: R<4>;
	let mut v442: R<4>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v486: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v496: R<2>;
	let mut v487: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<4>;
	let mut v531: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v539: R<4>;
	let mut v540: R<4>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v500: R<4>;
	let mut v502: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v498: R<2>;
	let mut v525: R<2>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 2]);
		v34 = false;
		v36 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v37 = add64(a1, splat64(52u64 as u64));
		v38 = lda_u32(v37, v7);
		v40 = ceq_r(v38, splat(64u32 as u32));
		v41 = bic_r(v7, v40);
		v42 = lda_u32(v37, v41);
		v46 = bsl_w(v41, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v50 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), splat(v50 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v56 = add_r(v36, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v56, splat(4u32.wrapping_mul(v50) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v62 = any(&v7);
				if v62 {
					v64 = v50.wrapping_add(1u32);
					if v62 {
						if ((v64 < 64u32)) {
							v50 = v64;
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v81 = any(&v72);
			if v81 {
				v87 = ne64(v73, v46);
				v88 = and_r(v72, v87);
				v89 = any(&v88);
				if v89 {
					(v94, v95, v96, v97, v98, v99, v100, v101) = (v88, splat(0u32 as u32), v73, v74, v75, v76, v77, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v102 = any(&v94);
							if v102 {
								v113 = lda_u32(v37, v94);
								v115 = clt_r(v95, v113);
								v116 = and_r(v94, v115);
								v117 = any(&v116);
								if v117 {
									'b37: {
										v120 = cat_w(v95, R([vdupq_n_u32(0); 2]));
										v124 = ne64(and_r(shrv64(v96, and_r(lo::<2, 4>(v120), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v125 = and_r(v116, v124);
										v126 = bic_r(v116, v125);
										v127 = bic_r(v126, v97);
										v128 = any(&v127);
										if v128 {
											'b43: {
												v131 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v132 = icb69691d8f70bde7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v127, a0, a1, v95, v96, v131);
												v133 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(4 * r))));
												v134 = ceq_r(v133, splat(0u32 as u32));
												v135 = v134;
												v136 = bic_r(v127, v135);
												v137 = any(&v136);
												if v137 {
													v149 = i281b6e42bc39eff7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v136, a0, a1, v95, v96);
													v151 = bsl_r(v136, ceq_r(v149, R([vdupq_n_u32(0); 2])), v134);
													v154 = v151;
													break 'b43;
												} else {
													v154 = v134;
													break 'b43;
												}
											}
											v155 = v154;
											v156 = and_r(v127, v155);
											v157 = orr_r(v125, v156);
											v158 = bic_r(v127, v157);
											v159 = bic_r(v158, v97);
											v160 = any(&v159);
											if v160 {
												'b61: {
													v162 = fla((cx.fp as u64).wrapping_add(13312), 48);
													v163 = fla((cx.fp as u64).wrapping_add(14848), 48);
													v164 = (l64(a0)[first(&v159) & 7] as u64);
													v166 = eq64(a0, splat64(v164 as u64));
													v167 = bic_r(v159, v166);
													v168 = (l64(a1)[first(&v159) & 7] as u64);
													v170 = eq64(a1, splat64(v168 as u64));
													v171 = bic_r(v159, v170);
													v172 = orr_r(v167, v171);
													v173 = any(&v172);
													if v173 {
														i7eb2837c83779046(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, a0, a1, v95, v96);
														v177 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													} else {
														i57219f37406a56c2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, v164, v168, v95, v96);
														v181 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v159, 48);
												v185 = fla((cx.fp as u64).wrapping_add(13356), 48);
												v186 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
												v188 = ceq_r(v186, splat(0u32 as u32));
												v189 = and_r(v159, v188);
												v190 = bsl_r(v189, splat(if false { u32::MAX } else { 0 }), v98);
												v191 = orr_r(v97, v189);
												v192 = bic_r(v159, v157);
												v193 = bic_r(v192, v191);
												v194 = any(&v193);
												if v194 {
													'b79: {
														v196 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v193, v162, v99, v100);
														v197 = bsl_w(v193, v196, v99);
														v198 = fla((cx.fp as u64).wrapping_add(13320), 48);
														v199 = ld_u64(((cx.fp as u64).wrapping_add(13320)) as *const u8, iota(0), 48);
														v200 = ge64(splat64(4294967295u64 as u64), v100);
														v203 = and_r(v200, ge64(splat64(4294967295u64 as u64), v199));
														v204 = and_r(v193, v203);
														v206 = shr64(mul64(v100, v199), (16u64 as u32) % 64);
														v207 = bic_r(v193, v157);
														v208 = bic_r(v207, v204);
														v209 = any(&v208);
														if v209 {
															v213 = ge64(v100, v199);
															v214 = bic_r(v208, v213);
															v215 = bsl_w(v214, v199, v100);
															v216 = bsl_w(v214, v100, v199);
															v218 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v208, shr64(v215, (16u64 as u32) % 64), v216);
															v219 = bsl_w(v208, v218, v206);
															v222 = v219;
															break 'b79;
														} else {
															v222 = v206;
															break 'b79;
														}
													}
													'b92: {
														v223 = bsl_w(v193, v222, v100);
														if a7 {
															v228 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v95), R([vdupq_n_u32(0); 2])));
															v229 = fla((cx.fp as u64).wrapping_add(13352), 48);
															v230 = ld_u32(((cx.fp as u64).wrapping_add(13352)) as *const u8, iota(0), 48);
															sta_u8(v228, v193, and_r(v230, splat(0xff)));
															v233 = add_r(v36, splat(152u32 as u32));
															v237 = add64(a6, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v95)), R([vdupq_n_u32(0); 2])));
															v238 = fla((cx.fp as u64).wrapping_add(13336), 48);
															v239 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															v241 = lt64(splat64(4294967295u64 as u64), v239);
															v242 = bic_r(v193, v241);
															v243 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															sta_u32(v237, v193, bsl_r(v242, (lo::<2, 4>(v243)), splat(4294967295u32 as u32)));
															break 'b92;
														} else {
															break 'b92;
														}
													}
													v251 = bsl_w(v193, orr_r(v96, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v120), splat(63)))), v96);
													v252 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v101);
													(v140, v141, v142, v143, v144, v145) = (v191, v251, v190, v197, v223, v252);
													break 'b37;
												} else {
													(v140, v141, v142, v143, v144, v145) = (v191, v96, v190, v99, v100, v101);
													break 'b37;
												}
											} else {
												(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
												break 'b37;
											}
										} else {
											(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
											break 'b37;
										}
									}
									v146 = bic_r(v116, v140);
									v147 = any(&v146);
									if v147 {
										v255 = bsl_r(v146, add_r(v95, splat(1u32 as u32)), v95);
										(v94, v95, v96, v97, v98, v99, v100, v101) = (v146, v255, v141, v140, v142, v143, v144, v145);
										continue 'l16;
									} else {
										(v104, v105, v106, v107, v108, v109) = (v140, v145, v141, v142, v143, v144);
										break 'b26;
									}
								} else {
									(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
									break 'b26;
								}
							} else {
								(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
								break 'b26;
							}
						}
						'b40: {
							v110 = bic_r(v88, v104);
							v111 = any(&v110);
							if v111 {
								v258 = v105;
								v259 = and_r(v110, v258);
								v260 = bic_r(v110, v259);
								v261 = bic_r(v260, v104);
								v262 = any(&v261);
								if v262 {
									v275 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v279 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v281 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v283 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v285 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words2(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v287 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words2(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v291, v292, v293) = (v261, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v294 = any(&v291);
											if v294 {
												v298 = lda_u32(v37, v291);
												v299 = clt_r(v292, v298);
												v302 = and_r(v299, ceq_r(v293, R([vdupq_n_u32(0); 2])));
												v303 = and_r(v291, v302);
												v304 = any(&v303);
												if v304 {
													'b69: {
														v310 = eq64(and_r(shrv64(v106, and_r(lo::<2, 4>(cat_w(v292, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v311 = v310;
														v312 = and_r(v303, v311);
														v313 = any(&v312);
														if v313 {
															v316 = i34ac2c1bb3d0fc26(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v312, a0, a1, v292);
															v317 = bsl_r(v312, v316, v310);
															v320 = v317;
															break 'b69;
														} else {
															v320 = v310;
															break 'b69;
														}
													}
													'b80: {
														v321 = v320;
														v322 = and_r(v303, v321);
														v323 = any(&v322);
														if v323 {
															v325 = i281b6e42bc39eff7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v322, a0, a1, v292, v106);
															v326 = bsl_r(v322, v325, v320);
															v329 = v326;
															break 'b80;
														} else {
															v329 = v320;
															break 'b80;
														}
													}
													v330 = v329;
													v331 = and_r(v303, v330);
													v332 = bsl_r(v331, splat(if true { u32::MAX } else { 0 }), v293);
													v333 = bic_r(v303, v104);
													v334 = any(&v333);
													if v334 {
														v337 = bsl_r(v333, add_r(v292, splat(1u32 as u32)), v292);
														(v291, v292, v293) = (v333, v337, v332);
														continue 'l46;
													} else {
														v296 = v332;
														break 'b58;
													}
												} else {
													v296 = v293;
													break 'b58;
												}
											} else {
												v296 = v293;
												break 'b58;
											}
										}
										(v340, v341, v342, v343, v344, v345) = (v261, splat(0u32 as u32), v104, v107, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
										'l64: loop {
											'b78: {
												v346 = any(&v340);
												if v346 {
													v356 = clt_r(v341, splat(64u32 as u32));
													v357 = and_r(v340, v356);
													v358 = any(&v357);
													if v358 {
														'b89: {
															v362 = ceq_r(a3, splat(2u32 as u32));
															v363 = and_r(v357, v362);
															v364 = bic_r(v357, v362);
															v366 = lda_u64(add64(a1, splat64(16u64 as u64)), v363);
															v371 = lda_u8(add64(v366, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v341), R([vdupq_n_u32(0); 2]))), v363);
															v373 = bsl_r(v364, v341, v371);
															v374 = lda_u32(v37, v357);
															v375 = cge_r(v373, v374);
															v380 = orr_r(v375, ne64(and_r(shrv64(v106, and_r(lo::<2, 4>(cat_w(v373, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v381 = v380;
															v382 = bic_r(v357, v381);
															v383 = any(&v382);
															if v383 {
																v386 = i34ac2c1bb3d0fc26(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v382, a0, a1, v373);
																v388 = bsl_r(v382, ceq_r(v386, R([vdupq_n_u32(0); 2])), v380);
																v391 = v388;
																break 'b89;
															} else {
																v391 = v380;
																break 'b89;
															}
														}
														'b99: {
															v392 = v391;
															v393 = and_r(v357, v392);
															v394 = bic_r(v357, v393);
															v395 = bic_r(v394, v342);
															v396 = any(&v395);
															if v396 {
																'b101: {
																	v398 = v296;
																	v399 = and_r(v395, v398);
																	v400 = any(&v399);
																	if v400 {
																		v410 = i281b6e42bc39eff7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v399, a0, a1, v373, v106);
																		v412 = bsl_r(v399, ceq_r(v410, R([vdupq_n_u32(0); 2])), v296);
																		v415 = v412;
																		break 'b101;
																	} else {
																		v415 = v296;
																		break 'b101;
																	}
																}
																v416 = v415;
																v417 = and_r(v395, v416);
																v418 = orr_r(v393, v417);
																v419 = bic_r(v395, v418);
																v420 = bic_r(v419, v342);
																v421 = any(&v420);
																if v421 {
																	'b111: {
																		v423 = fla((cx.fp as u64).wrapping_add(15616), 48);
																		v424 = fla((cx.fp as u64).wrapping_add(17152), 48);
																		v425 = (l64(a0)[first(&v420) & 7] as u64);
																		v427 = eq64(a0, splat64(v425 as u64));
																		v428 = bic_r(v420, v427);
																		v429 = (l64(a1)[first(&v420) & 7] as u64);
																		v431 = eq64(a1, splat64(v429 as u64));
																		v432 = bic_r(v420, v431);
																		v433 = orr_r(v428, v432);
																		v434 = any(&v433);
																		if v434 {
																			i7eb2837c83779046(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, a0, a1, v373, v106);
																			v438 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		} else {
																			i57219f37406a56c2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, v425, v429, v373, v106);
																			v442 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v420, 48);
																	v446 = fla((cx.fp as u64).wrapping_add(15660), 48);
																	v447 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																	v449 = ceq_r(v447, splat(0u32 as u32));
																	v450 = and_r(v420, v449);
																	v451 = bsl_r(v450, splat(if false { u32::MAX } else { 0 }), v343);
																	v452 = orr_r(v342, v450);
																	v453 = bic_r(v420, v418);
																	v454 = bic_r(v453, v452);
																	v455 = any(&v454);
																	if v455 {
																		'b118: {
																			v457 = fla((cx.fp as u64).wrapping_add(18688), 4);
																			v458 = icb69691d8f70bde7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v373, v106, v457);
																			v459 = cne_r(v458, splat(0u32 as u32));
																			v460 = and_r(v459, splat(1));
																			v462 = ceq_r(v344, splat(4294967295u32 as u32));
																			v463 = bic_r(v454, v462);
																			v464 = any(&v463);
																			if v464 {
																				'b121: {
																					v468 = cne_r(a3, splat(1u32 as u32));
																					v469 = bic_r(v463, v468);
																					v470 = any(&v469);
																					if v470 {
																						'b126: {
																							v480 = and_r(v459, ceq_r(v345, R([vdupq_n_u32(0); 2])));
																							v481 = v480;
																							v482 = bic_r(v469, v481);
																							v483 = any(&v482);
																							if v483 {
																								'b127: {
																									v490 = ceq_r(v460, and_r(v345, splat(1)));
																									v491 = v490;
																									v492 = and_r(v482, v491);
																									v493 = any(&v492);
																									if v493 {
																										v500 = fla((cx.fp as u64).wrapping_add(19968), 48);
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v492, 48);
																										v502 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v503 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v502, 65536u64);
																										v504 = fla((cx.fp as u64).wrapping_add(19976), 48);
																										v505 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v506 = add64(v503, v505);
																										v508 = lt64(v506, v503);
																										v509 = bic_r(v492, v508);
																										v510 = bsl_w(v509, v506, splat64(18446744073709551615u64 as u64));
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v492, 48);
																										v512 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v513 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v512, 65536u64);
																										v514 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v515 = add64(v513, v514);
																										v517 = lt64(v515, v513);
																										v518 = bic_r(v492, v517);
																										v521 = bsl_r(v492, lt64(v510, bsl_w(v518, v515, splat64(18446744073709551615u64 as u64))), v490);
																										v524 = v521;
																										break 'b127;
																									} else {
																										v524 = v490;
																										break 'b127;
																									}
																								}
																								v525 = bsl_r(v482, v524, v480);
																								v496 = v525;
																								break 'b126;
																							} else {
																								v496 = v480;
																								break 'b126;
																							}
																						}
																						v498 = bsl_r(v469, and_r(v496, splat(1)), splat((0i64 as i32) as u32));
																						v486 = v498;
																						break 'b121;
																					} else {
																						v486 = splat((0i64 as i32) as u32);
																						break 'b121;
																					}
																				}
																				v487 = bsl_r(v463, v486, splat((1i64 as i32) as u32));
																				v473 = v487;
																				break 'b118;
																			} else {
																				v473 = splat((1i64 as i32) as u32);
																				break 'b118;
																			}
																		}
																		v475 = cne_r(v473, R([vdupq_n_u32(0); 2]));
																		v476 = and_r(v454, v475);
																		v477 = any(&v476);
																		if v477 {
																			v527 = bsl_r(v476, v373, v344);
																			v528 = ld_u64(((cx.fp as u64).wrapping_add(15616)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v528, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v530 = fla((cx.fp as u64).wrapping_add(15624), 48);
																			v531 = ld_u64(((cx.fp as u64).wrapping_add(15624)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v531, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v533 = fla((cx.fp as u64).wrapping_add(15632), 48);
																			v534 = ld_u64(((cx.fp as u64).wrapping_add(15632)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v534, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v536 = fla((cx.fp as u64).wrapping_add(15640), 48);
																			v537 = ld_u64(((cx.fp as u64).wrapping_add(15640)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v537, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v539 = fla((cx.fp as u64).wrapping_add(15648), 48);
																			v540 = ld_u64(((cx.fp as u64).wrapping_add(15648)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v540, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v542 = fla((cx.fp as u64).wrapping_add(15656), 48);
																			v543 = ld_u32(((cx.fp as u64).wrapping_add(15656)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v476, v543, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v545 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v476, v545, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v547 = bsl_r(v476, v459, v345);
																			(v403, v404, v405, v406) = (v452, v451, v527, v547);
																			break 'b99;
																		} else {
																			(v403, v404, v405, v406) = (v452, v451, v344, v345);
																			break 'b99;
																		}
																	} else {
																		(v403, v404, v405, v406) = (v452, v451, v344, v345);
																		break 'b99;
																	}
																} else {
																	(v403, v404, v405, v406) = (v342, v343, v344, v345);
																	break 'b99;
																}
															} else {
																(v403, v404, v405, v406) = (v342, v343, v344, v345);
																break 'b99;
															}
														}
														v407 = bic_r(v357, v403);
														v408 = any(&v407);
														if v408 {
															v551 = bsl_r(v407, add_r(v341, splat(1u32 as u32)), v341);
															(v340, v341, v342, v343, v344, v345) = (v407, v551, v403, v404, v405, v406);
															continue 'l64;
														} else {
															(v348, v349, v350, v351) = (v403, v405, v404, v406);
															break 'b78;
														}
													} else {
														(v348, v349, v350, v351) = (v342, v344, v343, v345);
														break 'b78;
													}
												} else {
													(v348, v349, v350, v351) = (v342, v344, v343, v345);
													break 'b78;
												}
											}
											v352 = bic_r(v261, v348);
											v353 = any(&v352);
											if v353 {
												v555 = ceq_r(v349, splat(4294967295u32 as u32));
												v556 = and_r(v352, v555);
												v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v350);
												v558 = orr_r(v348, v556);
												v559 = bic_r(v352, v259);
												v560 = bic_r(v559, v558);
												v561 = any(&v560);
												if v561 {
													'b100: {
														v565 = ceq_r(v351, R([vdupq_n_u32(0); 2]));
														v566 = and_r(v560, v565);
														v568 = bsl_r(v566, add_r(v78, splat(1u32 as u32)), v78);
														v569 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, v275, v108, v109);
														v570 = bsl_w(v560, v569, v108);
														v571 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 48);
														v572 = ge64(splat64(4294967295u64 as u64), v109);
														v575 = and_r(v572, ge64(splat64(4294967295u64 as u64), v571));
														v576 = and_r(v560, v575);
														v578 = shr64(mul64(v109, v571), (16u64 as u32) % 64);
														v579 = bic_r(v560, v259);
														v580 = bic_r(v579, v576);
														v581 = any(&v580);
														if v581 {
															v585 = ge64(v109, v571);
															v586 = bic_r(v580, v585);
															v587 = bsl_w(v586, v571, v109);
															v588 = bsl_w(v586, v109, v571);
															v590 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v580, shr64(v587, (16u64 as u32) % 64), v588);
															v591 = bsl_w(v580, v590, v578);
															v594 = v591;
															break 'b100;
														} else {
															v594 = v578;
															break 'b100;
														}
													}
													'b108: {
														v595 = bsl_w(v560, v594, v109);
														if a7 {
															v600 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v349), R([vdupq_n_u32(0); 2])));
															v601 = ld_u32(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 48);
															sta_u8(v600, v560, and_r(v601, splat(0xff)));
															v604 = add_r(v36, splat(152u32 as u32));
															v608 = add64(a6, cat_w(add_r(v604, mul_r(splat(4u32 as u32), v349)), R([vdupq_n_u32(0); 2])));
															v609 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															v611 = lt64(splat64(4294967295u64 as u64), v609);
															v612 = bic_r(v560, v611);
															v613 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															sta_u32(v608, v560, bsl_r(v612, (lo::<2, 4>(v613)), splat(4294967295u32 as u32)));
															v620 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v79), R([vdupq_n_u32(0); 2])));
															sta_u8(v620, v560, and_r(v349, splat(0xff)));
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v626 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v349, R([vdupq_n_u32(0); 2]))), splat(63)));
													v628 = bsl_w(v560, orr_r(v80, v626), v80);
													v630 = bsl_w(v560, orr_r(v106, v626), v106);
													v632 = bsl_r(v560, add_r(v79, splat(1u32 as u32)), v79);
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v630, v557, v570, v595, v568, v632, v628);
													break 'b40;
												} else {
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v106, v557, v108, v109, v78, v79, v80);
													break 'b40;
												}
											} else {
												(v265, v266, v267, v268, v269, v270, v271, v272) = (v348, v106, v350, v108, v109, v78, v79, v80);
												break 'b40;
											}
										}
									}
								} else {
									(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
									break 'b40;
								}
							} else {
								(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
								break 'b40;
							}
						}
						v273 = bic_r(v88, v265);
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v273, v266, v265, v267, v268, v269, v270, v271, v272);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v83 = bic_r(v7, v74);
			v84 = any(&v83);
			if v84 {
				'b29: {
					if a7 {
						if v84 {
							(v645, v646) = (0u32, v79);
							'l34: loop {
								'b47: {
									v647 = (v645 as u64);
									v651 = eq64(and_r(shr64(v80, (v647 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v652 = and_r(v83, v651);
									v653 = any(&v652);
									if v653 {
										v660 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v646), R([vdupq_n_u32(0); 2])));
										sta_u8(v660, v652, splat(((v645 as u8)) as u32));
										v664 = bsl_r(v652, add_r(v646, splat(1u32 as u32)), v646);
										v667 = v664;
										break 'b47;
									} else {
										v667 = v646;
										break 'b47;
									}
								}
								if v84 {
									v669 = v645.wrapping_add(1u32);
									if v84 {
										if ((v669 < 64u32)) {
											(v645, v646) = (v669, v667);
											continue 'l34;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				sta_u64(a4, v83, v76);
				sta_u32(a5, v83, v78);
				sta_u32(a8, v83, v79);
				v643 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v75);
				v636 = v643;
				break 'b23;
			} else {
				v636 = v75;
				break 'b23;
			}
		}
		return v636;
	}
}

/// `ukl_tg_exclusive_sum`, called.
pub(super) unsafe fn ib5e14868b376fb4b(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v17 = i46e55ffe6c09d230(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words2(v17); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
		{ let i = words2(iota(0)); stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words2(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
		{ let i = words2(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i46e55ffe6c09d230(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let i = words2(iota(0)); stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i46e55ffe6c09d230(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words2(v56); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				{ let i = words2(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

