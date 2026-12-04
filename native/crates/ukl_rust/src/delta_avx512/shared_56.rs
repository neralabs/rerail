//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b1c5f850110b8b0(cx: Cx) {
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
	ib105e27d90099a88(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b3bbe3be7a49a12(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = iaeae9c1d7fadb819(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b51f32837c35548(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37888);
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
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
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = cne_r(v78, splat(0u32 as u32));
			v111 = and_r(v97, v110);
			v112 = orr_r(v96, v111);
			v113 = bic_r(v97, v112);
			v114 = any(&v113);
			if v114 {
				v118 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v50, v118);
				v120 = v119.wrapping_add(328u64);
				v121 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v120 as u64)) as *mut u64).write_unaligned(v121);
				(((v119.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b5d1754c49a1761(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<1>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 37376);
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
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
					v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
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
					v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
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
					v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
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
					v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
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
					v259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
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
					v296 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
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
					v333 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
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
					v370 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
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
				v407 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words1(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_xpasses_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b69153e1dff11a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i582d790bf250a520(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		iff684ca1f7afda73(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba26117c9b00cc9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v37: R<1>;
	let mut v40: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v71: R<1>;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 2304, 4);
			{ let i = words1(iota(0)); stj_u32(v30, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v39 = v30;
			'l3: loop {
				'b9: {
					v40 = any(&v39);
					if v40 {
						v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
						v57 = clt_r(v55, splat(v25 as u32));
						v58 = and_r(v39, v57);
						v59 = any(&v58);
						if v59 {
							v62 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
							v63 = add_r(v26, v62);
							{ let i = words1(v63); stj_u64(v58, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v67 = bic_r(v58, v29);
							v68 = any(&v67);
							if v68 {
								v71 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
								{ let i = words1(iota(0)); stj_u32(v67, add_r(v71, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v39 = v67;
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b14: {
					v42 = add_r(v26, splat(0u32 as u32));
					{ let i = words1(v42); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v46 = add_r(v26, splat(208u32 as u32));
					{ let i = words1(v46); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v52 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
					v53 = (a5 == 4294967295u32);
					if v53 {
						v78 = 0u32;
						break 'b14;
					} else {
						v78 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words1(v26); stj_u16(v30, splat(((v78 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v81 = add_r(v26, splat(32u32 as u32));
					v83 = add64(splat64(a0 as u64), cat_w(v81, R([vdupq_n_u32(0); 1])));
					if v53 {
						v87 = 0u32;
						break 'b17;
					} else {
						v87 = 1u32;
						break 'b17;
					}
				}
				{ let i = words1(v81); stj_u32(v30, splat(v87 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v89 = add_r(v26, splat(40u32 as u32));
				v90 = add_r(v26, splat(256u32 as u32));
				v91 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v89, v90, a3, a4, v91);
				zrob((cx.fp as u64 + 2304), &v30, 4);
				{ let i = words1(iota(0)); stj_u32(v30, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v95 = add_r(v26, splat(72u32 as u32));
				i5175c62cfe49746e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v95, add_r(v90, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v99 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v99;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba99f21aef96ae9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v197: R<2>;
	let mut v201: u64;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v207: R<2>;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v222: u64;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v251: R<2>;
	let mut v255: u64;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 99840);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla(cx.fp as u64 + 19968, 208);
				v111 = fla(cx.fp as u64 + 26624, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v65, v68, false);
				v113 = fla(cx.fp as u64 + 102400, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 102400), &v98, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v98, 208);
				v116 = fla(cx.fp as u64 + 33280, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v118);
				v120 = fla(cx.fp as u64 + 20172, 208);
				v121 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v122 = fla(cx.fp as u64 + 35328, 64);
				v124 = splat(if ((v119 == v119)) { u32::MAX } else { 0 });
				v125 = bic_r(v98, v124);
				v126 = any(&v125);
				if v126 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, splat64(v119 as u64), v121);
					v130 = fla(cx.fp as u64 + 86016, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v98, 64);
					break 'b13;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v119, v121);
					v134 = fla(cx.fp as u64 + 86016, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v98, 64);
				v138 = (((v117 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v138);
				v140 = fla(cx.fp as u64 + 37632, 104);
				v142 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v142);
				v144 = fla(cx.fp as u64 + 82944, 64);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v98, 64);
				v146 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v98);
				v149 = fla(cx.fp as u64 + 40960, 104);
				v151 = splat(if ((v143 == v143)) { u32::MAX } else { 0 });
				v152 = bic_r(v98, v151);
				v153 = (l64(v110)[first(&v98)] as u64);
				v155 = eq64(v110, splat64(v153 as u64));
				v156 = bic_r(v98, v155);
				v157 = orr_r(v152, v156);
				v158 = any(&v157);
				if v158 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, splat64(v143 as u64), v110, v148);
					v161 = fla(cx.fp as u64 + 108544, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v98, 104);
					break 'b16;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v143, v153, v148);
					v165 = fla(cx.fp as u64 + 108544, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v98, 104);
					break 'b16;
				}
			}
			'b21: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v98, 104);
				v169 = fla(cx.fp as u64 + 82944, 208);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 19968), &v98, 208);
				v171 = fla(cx.fp as u64 + 83128, 208);
				v172 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v98);
				v177 = clt_r(v79, add_r(v174, splat(8u32 as u32)));
				v178 = and_r(v98, v177);
				v179 = any(&v178);
				if v179 {
					'b22: {
						v181 = fla(cx.fp as u64 + 44288, 280);
						v182 = (l64(v110)[first(&v178)] as u64);
						v184 = eq64(v110, splat64(v182 as u64));
						v185 = bic_r(v178, v184);
						v187 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
						v188 = bic_r(v178, v187);
						v189 = orr_r(v185, v188);
						v190 = any(&v189);
						if v190 {
							i6a10327cd2d1e2e0(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v178, v110, splat64(v139 as u64));
							v197 = fla(cx.fp as u64 + 107008, 280);
							cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 107008), &v178, 280);
							break 'b22;
						} else {
							i58e2c3bfe44824bb(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v178, v182, v139);
							v201 = (cx.fp as u64 + 107008);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), [(v201 as u64); 16], &v178, 280);
							break 'b22;
						}
					}
					i04911acd4c5ea76e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v178, splat64(v139 as u64), v140, v181, v79);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v193 = fla(cx.fp as u64 + 53248, 216);
				v194 = any(&v156);
				if v194 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
					v207 = fla(cx.fp as u64 + 98304, 216);
					cpyb((cx.fp as u64 + 53248), (cx.fp as u64 + 98304), &v98, 216);
					break 'b25;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v153);
					v211 = (cx.fp as u64 + 98304);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), [(v211 as u64); 16], &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v214 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
				v215 = fla(cx.fp as u64 + 60160, 216);
				if v194 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
					v218 = fla(cx.fp as u64 + 98304, 216);
					cpyb((cx.fp as u64 + 60160), (cx.fp as u64 + 98304), &v98, 216);
					break 'b28;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v153);
					v222 = (cx.fp as u64 + 98304);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), [(v222 as u64); 16], &v98, 216);
					break 'b28;
				}
			}
			v226 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v227 = add_r(v214, v226);
			cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v98, 64);
			v229 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
			v231 = lda_u32(add64(v229, splat64(4u64 as u64)), v98);
			v234 = clt_r(v79, mul_r(v227, v231));
			v235 = and_r(v98, v234);
			v236 = any(&v235);
			if v236 {
				'b33: {
					v238 = fla(cx.fp as u64 + 67072, 472);
					v239 = (l64(v110)[first(&v235)] as u64);
					v241 = eq64(v110, splat64(v239 as u64));
					v242 = bic_r(v235, v241);
					v244 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v245 = bic_r(v235, v244);
					v246 = orr_r(v242, v245);
					v247 = any(&v246);
					if v247 {
						i13561de56cdddcbe(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v235, v110, splat64(v139 as u64));
						v251 = fla(cx.fp as u64 + 119808, 472);
						cpyb((cx.fp as u64 + 67072), (cx.fp as u64 + 119808), &v235, 472);
						break 'b33;
					} else {
						ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v235, v239, v139);
						v255 = (cx.fp as u64 + 119808);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), [(v255 as u64); 16], &v235, 472);
						break 'b33;
					}
				}
				v258 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v259 = fla(cx.fp as u64 + 37656, 104);
				v260 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v261 = fla(cx.fp as u64 + 37660, 104);
				v262 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v264 = lda_u32(add64(v258, splat64(36u64 as u64)), v235);
				v266 = cne_r(v264, splat(0u32 as u32));
				v267 = bic_r(v235, v266);
				i0a88b6fd7d5024f7(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v235, splat64(v139 as u64), v140, v238, bsl_r(v267, v260, v262), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bb8efee0ce6e675(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v175: R<1>;
	let mut v181: R<2>;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v195: u32;
	let mut v205: R<1>;
	v10 = k;
	v40 = 0u32;
	v52 = (l64(a3)[first(&v10)] as u64);
	v54 = eq64(a3, splat64(v52 as u64));
	v55 = bic_r(v10, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (cx.fp as u64 + 7936);
		v59 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v61 = (cx.fp as u64 + 50688);
		{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
		{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
		v64 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v10, v66);
		v68 = bic_r(v10, v67);
		v69 = any(&v68);
		if v69 {
			'b7: {
				v73 = (words1(v64)[first(&v68)] as u32);
				v74 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v68, a5, a3, v73);
				v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v68);
				v81 = bsl_w(v68, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v64, v76), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v83 = lda_u32(add64(a3, splat64(16u64 as u64)), v68);
				v87 = bsl_w(v68, add64(splat64(a2 as u64), cat_w(mul_r(v64, v83), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v93 = mul64(cat_w(mul_r(v64, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v95 = bsl_w(v68, add64(splat64(a4 as u64), v93), splat64(a4 as u64));
				v97 = bsl_w(v68, add64(splat64(a5 as u64), v93), splat64(a5 as u64));
				v100 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(16u32 as u32)), a28);
				v101 = lda_u32(a3, v68);
				v106 = lda_u32(add64(v95, mul64(cat_w(add_r(splat(0u32 as u32), v101), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v68);
				v107 = cge_r(v100, v106);
				v108 = v107;
				v109 = bic_r(v68, v108);
				v110 = any(&v109);
				if v110 {
					v114 = lda_u32(add64(v97, splat64(360u64 as u64)), v109);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = bic_r(v109, v116);
					v119 = lda_u32(add64(v97, splat64(364u64 as u64)), v117);
					v122 = bsl_r(v109, orr_r(v115, cne_r(v119, splat(0u32 as u32))), v107);
					v125 = v122;
					break 'b7;
				} else {
					v125 = v107;
					break 'b7;
				}
			}
			v126 = v125;
			v127 = and_r(v68, v126);
			v128 = orr_r(v67, v127);
			v129 = bic_r(v68, v128);
			v130 = any(&v129);
			if v130 {
				'b13: {
					v132 = fla(cx.fp as u64 + 26624, 4);
					{ let i = words1(iota(0)); stj_u32(v129, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v134 = fla(cx.fp as u64 + 19968, 200);
					v135 = fla(cx.fp as u64 + 26368, 4);
					v136 = (l64(v81)[first(&v129)] as u64);
					v137 = (l64(v87)[first(&v129)] as u64);
					v138 = i26f75dee965b2049(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v129, splat64(v58 as u64), v136, v137, v100, v134, v135);
					v139 = fla(cx.fp as u64 + 27136, 136);
					zrob((cx.fp as u64 + 27136), &v129, 136);
					zro(at((cx.fp as u64 + 27136), iota(0), 136), &v129, 32);
					{ let i = words1(iota(0)); stj_u32(v129, splat(0u32 as u32), |j| (((cx.fp as u64 + 27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 27168, 136);
					zro(at((cx.fp as u64 + 27168), iota(0), 136), &v129, 32);
					{ let i = words1(iota(0)); stj_u32(v129, splat(0u32 as u32), |j| (((cx.fp as u64 + 27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
					v146 = fla(cx.fp as u64 + 27200, 136);
					zro(at((cx.fp as u64 + 27200), iota(0), 136), &v129, 64);
					{ let i = words1(iota(0)); stj_u64(v129, splat64(0u64 as u64), |j| (((cx.fp as u64 + 27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
					v149 = fla(cx.fp as u64 + 27264, 136);
					{ let i = words1(iota(0)); stj_u8(v129, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
					v151 = fla(cx.fp as u64 + 27268, 136);
					{ let i = words1(iota(0)); stj_u32(v129, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
					v153 = i6789742892b8fb0c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v129, v134, v139, v138, v132);
					v155 = lda_u32(add64(v81, splat64(8u64 as u64)), v129);
					v156 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v129, v58, v155);
					v157 = fla(cx.fp as u64 + 33792, 176);
					cpy(at((cx.fp as u64 + 33792), iota(0), 176), [(v58 as u64); 16], &v129, 176);
					v159 = lda_u64(v87, v129);
					v161 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v129, v157, (lo::<1, 2>(v159)));
					v163 = lda_u32(add64(v81, splat64(52u64 as u64)), v129);
					v164 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v129, v58, v163);
					v166 = lda_u64(add64(v161, splat64(328u64 as u64)), v129);
					v167 = lo::<1, 2>(v166);
					if v130 {
						(v170, v171) = (splat(v40 as u32), 0u32);
						'l12: loop {
							v175 = bsl_r(v129, add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v167, splat(1u32 as u32)))), v170);
							v181 = add64(v156, cat_w(add_r(v175, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v100), splat(v171 as u32)))), R([vdupq_n_u32(0); 1])));
							v183 = ((v171 as u64)).wrapping_mul(4u64);
							v185 = ld_u32(((cx.fp as u64 + 27136).wrapping_add((v183 as u64))) as *const u8, iota(0), 136);
							sta_u32(v181, v129, v185);
							if v130 {
								v195 = v171.wrapping_add(1u32);
								if v130 {
									if ((v195 < 8u32)) {
										(v170, v171) = (v175, v195);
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
				v189 = cne_r(v153, splat(4294967295u32 as u32));
				v190 = and_r(v129, v189);
				v191 = any(&v190);
				if v191 {
					v205 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v167, splat(1u32 as u32))));
					sta_u32(add64(v156, cat_w(add_r(v205, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v100), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v190, splat(4294967295u32 as u32));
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
		ia74de1dcc8fb044f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v52, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `layer_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bef509ecefe9894(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: i64;
	let mut v20: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<1, 2>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = i78833929ffe65c23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `ch_item_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c1f0b1b1f699471(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v57: u32;
	let mut v62: bool;
	let mut v63: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: bool;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39, v40) = (v3, v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v44 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v44 == a3)) {
							v57 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((((v57 & 255u32)) == 255u32)) {
								v62 = if any(&v36) { true } else { v38 };
								v63 = orr_r(v39, v36);
								(v76, v77, v78) = (v63, v37, v62);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v69 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v74 = if any(&v36) { v37.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69)))) } else { v37 };
					(v76, v77, v78) = (v39, v74, v38);
					break 'b10;
				}
				v79 = bic_r(v36, v76);
				v80 = any(&v79);
				if v80 {
					v83 = if any(&v79) { v40.wrapping_add(1u32) } else { v40 };
					if v80 {
						if ((v83 < v33)) {
							(v36, v37, v38, v39, v40) = (v79, v77, v78, v76, v83);
							continue 'l3;
						} else {
							(v47, v48) = (v76, v78);
							break 'b4;
						}
					} else {
						(v47, v48) = (v76, v78);
						break 'b4;
					}
				} else {
					(v47, v48) = (v76, v78);
					break 'b4;
				}
			}
		} else {
			(v47, v48) = (v14, v18);
			break 'b4;
		}
	}
	v49 = bic_r(v3, v47);
	return (if any(&v49) { false } else { v48 });
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c362e682ba76f7e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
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
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c49db7d0d0783a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (cx.fp as u64 + 9984);
				idcf40b6cf3cf8ee9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, a2);
				v38 = (cx.fp as u64 + 35328);
				{ let f = [(v38 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v36 as u64) as *mut u8, 240); }
				v40 = ib09c392eb358cae3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = ie951f75496889693(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = splat(0u32 as u32);
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned((l64(cat_w(v110, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caa12d1a3f24fa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd345cfd9b6de02(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 25088, 104);
		v39 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v40 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v39);
		v41 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
		v43 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(4u64 as u64)), v2);
		v46 = fla(cx.fp as u64 + 28416, 104);
		v48 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v49 = bic_r(v2, v48);
		v50 = (l64(v8)[first(&v2)] as u64);
		v52 = eq64(v8, splat64(v50 as u64));
		v53 = bic_r(v2, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v40 as u64), v8, v45);
			v58 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		} else {
			i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v40, v50, v45);
			v62 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		}
	}
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v67 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
	v71 = cne_r(v69, splat(0u32 as u32));
	v72 = bic_r(v2, v71);
	v73 = fla(cx.fp as u64 + 25188, 104);
	v74 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v75 = fla(cx.fp as u64 + 25176, 104);
	v76 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
	return bsl_r(v72, mul_r(v74, v76), splat(0u32 as u32));
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d2186338e1bce36(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(32u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = i31dec7980899cff0(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i0adc6766d9ac3308(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d25e28ef162e7fb(cx: Cx) {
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
	ifcd83138a55a60e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d4bf3d8fed1ddbc(cx: Cx) {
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
	if542ba3940874c0b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d595062e3e5eea4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = iab15371d32a369ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla(cx.fp as u64 + 7168, 32);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v55 = add64(v52, splat64(v54 as u64));
							v57 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							{ let i = words1(iota(0)); stj_u64(v46, v57, |j| (((cx.fp as u64 + 7168).wrapping_add((v54 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
				v67 = fla(cx.fp as u64 + 7168, 32);
				v68 = fla(cx.fp as u64 + 8192, 12);
				v69 = i5fbaefa2f90135e3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, v66, v67, v68);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
					v89 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v75, a0, v88);
					v90 = fla(cx.fp as u64 + 8196, 12);
					v91 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
					v95 = lda_u32(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 1])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = iaf37db43bc7da322(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d672b0ec0c60407(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ib72fd280115b3614(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		iad0264dad752c299(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `house_adds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d7726dfb21b3101(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v49: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v119: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<1>;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v148: bool;
	let mut v102: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v202: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v196: R<1>;
	let mut v226: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v192: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v245: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(v24, a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v25, v26);
					'l7: loop {
						'b16: {
							v49 = any(&v44);
							if v49 {
								v63 = clt_r(v45, splat(4u32 as u32));
								v64 = and_r(v44, v63);
								v65 = any(&v64);
								if v65 {
									'b26: {
										v68 = v46;
										v69 = and_r(v64, v68);
										v70 = any(&v69);
										if v70 {
											v74 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v24));
											v75 = mul_r(splat(8u32 as u32), v45);
											v76 = add_r(v74, v75);
											v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v76), 1);
											v81 = bsl_w(v69, v79, v47);
											v84 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v75);
											v87 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v84), 1);
											v89 = bsl_w(v69, v87, v48);
											v91 = bsl_r(v69, eq64(v81, v89), v46);
											(v94, v95, v96) = (v91, v81, v89);
											break 'b26;
										} else {
											(v94, v95, v96) = (v46, v47, v48);
											break 'b26;
										}
									}
									v97 = bsl_r(v64, v94, v46);
									v98 = bic_r(v64, v27);
									v99 = any(&v98);
									if v99 {
										v102 = bsl_r(v98, add_r(v45, splat(1u32 as u32)), v45);
										(v44, v45, v46, v47, v48) = (v98, v102, v97, v95, v96);
										continue 'l7;
									} else {
										(v51, v52, v53) = (v97, v95, v96);
										break 'b16;
									}
								} else {
									(v51, v52, v53) = (v46, v47, v48);
									break 'b16;
								}
							} else {
								(v51, v52, v53) = (v46, v47, v48);
								break 'b16;
							}
						}
						v54 = bic_r(v38, v27);
						v55 = v51;
						v56 = and_r(v54, v55);
						v57 = bsl_r(v56, splat(if false { u32::MAX } else { 0 }), v28);
						v58 = orr_r(v27, v56);
						v59 = bic_r(v38, v58);
						v60 = any(&v59);
						if v60 {
							v106 = bsl_r(v59, add_r(v24, splat(1u32 as u32)), v24);
							(v23, v24, v25, v26, v27, v28) = (v59, v106, v52, v53, v58, v57);
							continue 'l1;
						} else {
							(v31, v32) = (v58, v57);
							break 'b6;
						}
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b13: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v113, v114, v115, v116, v117, v118) = (v33, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l12: loop {
					'b25: {
						v119 = any(&v113);
						if v119 {
							v127 = clt_r(v114, a3);
							v128 = and_r(v113, v127);
							v129 = any(&v128);
							if v129 {
								v133 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v134 = mul_r(splat(4u32 as u32), v114);
								v139 = ld_u32((0u64.wrapping_add((v133 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v128, v134), 1);
								v140 = bsl_r(v128, v139, v115);
								v141 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v144, v145, v146, v147) = (v128, splat(0u32 as u32), v141, v116);
								'l27: loop {
									'b38: {
										v148 = any(&v144);
										if v148 {
											v161 = clt_r(v145, splat(4u32 as u32));
											v162 = and_r(v144, v161);
											v163 = any(&v162);
											if v163 {
												'b46: {
													v166 = v146;
													v167 = and_r(v162, v166);
													v168 = any(&v167);
													if v168 {
														v171 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v167, splat64(a2 as u64), v114, v145);
														v173 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v175 = add_r(v173, mul_r(splat(8u32 as u32), v145));
														v178 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v167, v175), 1);
														v180 = bsl_w(v167, v178, v147);
														v182 = bsl_r(v167, eq64(v171, v180), v146);
														(v185, v186) = (v182, v180);
														break 'b46;
													} else {
														(v185, v186) = (v146, v147);
														break 'b46;
													}
												}
												v187 = bsl_r(v162, v185, v146);
												v188 = bic_r(v162, v117);
												v189 = any(&v188);
												if v189 {
													v192 = bsl_r(v188, add_r(v145, splat(1u32 as u32)), v145);
													(v144, v145, v146, v147) = (v188, v192, v187, v186);
													continue 'l27;
												} else {
													(v150, v151) = (v187, v186);
													break 'b38;
												}
											} else {
												(v150, v151) = (v146, v147);
												break 'b38;
											}
										} else {
											(v150, v151) = (v146, v147);
											break 'b38;
										}
									}
									v152 = bic_r(v128, v117);
									v153 = v150;
									v154 = and_r(v152, v153);
									v155 = bsl_r(v154, splat(if false { u32::MAX } else { 0 }), v118);
									v156 = orr_r(v117, v154);
									v157 = bic_r(v128, v156);
									v158 = any(&v157);
									if v158 {
										v196 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
										(v113, v114, v115, v116, v117, v118) = (v157, v196, v140, v151, v156, v155);
										continue 'l12;
									} else {
										(v121, v122) = (v156, v155);
										break 'b25;
									}
								}
							} else {
								(v121, v122) = (v117, v118);
								break 'b25;
							}
						} else {
							(v121, v122) = (v117, v118);
							break 'b25;
						}
					}
					v123 = bic_r(v33, v121);
					v124 = any(&v123);
					if v124 {
						if ((a4 == 4294967295u32)) {
							v202 = bsl_r(v123, splat(if true { u32::MAX } else { 0 }), v122);
							v111 = v202;
							break 'b13;
						} else {
							if v124 {
								v205 = fla(cx.fp as u64 + 6912, 352);
								v207 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v208 = add_r(v207, splat(0u32 as u32));
								v211 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v123, v208), 1);
								v212 = v211;
								v213 = fla(cx.fp as u64 + 18176, 352);
								ifa72dc6c27ae7943(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, a0, a4, 0u32, v212);
								v215 = fla(cx.fp as u64 + 59904, 352);
								cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 59904), &v123, 352);
								cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v123, 352);
								v218 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, v205);
								(v221, v222, v223, v224, v225) = (v123, v218, splat64(v19 as u64), v121, v122);
								'l45: loop {
									'b53: {
										v226 = any(&v221);
										if v226 {
											v234 = cne_r(v222, splat(4294967295u32 as u32));
											v235 = and_r(v221, v234);
											v236 = any(&v235);
											if v236 {
												(v241, v242, v243, v244) = (v235, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v223);
												'l54: loop {
													'b59: {
														v245 = any(&v241);
														if v245 {
															v258 = clt_r(v242, splat(4u32 as u32));
															v259 = and_r(v241, v258);
															v260 = any(&v259);
															if v260 {
																'b64: {
																	v263 = v243;
																	v264 = and_r(v259, v263);
																	v265 = any(&v264);
																	if v265 {
																		v268 = ib7a3d9e88b6ed40a(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v264, a0, a4, v222, v242);
																		v270 = add_r(v207, mul_r(splat(8u32 as u32), v242));
																		v273 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v264, v270), 1);
																		v275 = bsl_w(v264, v273, v244);
																		v277 = bsl_r(v264, eq64(v268, v275), v243);
																		(v280, v281) = (v277, v275);
																		break 'b64;
																	} else {
																		(v280, v281) = (v243, v244);
																		break 'b64;
																	}
																}
																v282 = bsl_r(v259, v280, v243);
																v283 = bic_r(v259, v224);
																v284 = any(&v283);
																if v284 {
																	v287 = bsl_r(v283, add_r(v242, splat(1u32 as u32)), v242);
																	(v241, v242, v243, v244) = (v283, v287, v282, v281);
																	continue 'l54;
																} else {
																	(v247, v248) = (v282, v281);
																	break 'b59;
																}
															} else {
																(v247, v248) = (v243, v244);
																break 'b59;
															}
														} else {
															(v247, v248) = (v243, v244);
															break 'b59;
														}
													}
													v249 = bic_r(v235, v224);
													v250 = v247;
													v251 = and_r(v249, v250);
													v252 = bsl_r(v251, splat(if false { u32::MAX } else { 0 }), v225);
													v253 = orr_r(v224, v251);
													v254 = bic_r(v235, v253);
													v255 = any(&v254);
													if v255 {
														v290 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v254, v205);
														v291 = bsl_r(v254, v290, v222);
														(v221, v222, v223, v224, v225) = (v254, v291, v248, v253, v252);
														continue 'l45;
													} else {
														(v228, v229) = (v253, v252);
														break 'b53;
													}
												}
											} else {
												(v228, v229) = (v224, v225);
												break 'b53;
											}
										} else {
											(v228, v229) = (v224, v225);
											break 'b53;
										}
									}
									v230 = bic_r(v123, v228);
									v231 = bsl_r(v230, splat(if true { u32::MAX } else { 0 }), v229);
									v111 = v231;
									break 'b13;
								}
							} else {
								v111 = v122;
								break 'b13;
							}
						}
					} else {
						v111 = v122;
						break 'b13;
					}
				}
			} else {
				v111 = v32;
				break 'b13;
			}
		}
		return v111;
	}
}

