//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c8e23a0641fea0e(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c98dd9d25fbfdf3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v15: R<1>;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v97: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v164: u32;
	v15 = k;
	v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v46);
	v48 = (((a2 as u64)) as *const u64).read_unaligned();
	v50 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v15, a0, ((v48 as u32)));
	v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v53 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v52);
	v55 = (((v50.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v56 = (v55 as u32);
	v59 = 436u32.wrapping_add(4u32.wrapping_mul(v56.wrapping_add(1u32)));
	v63 = v47.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v56)) as u64)));
	v64 = (((v63 as u64)) as *const u32).read_unaligned();
	v66 = v59.wrapping_add(36u32.wrapping_mul(v64));
	v67 = 2u32.wrapping_mul(a3);
	v73 = (((v47.wrapping_add(((v66.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v73);
	v75 = (((a5 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	i809c62700d66a6be(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v50, v53, v75);
	v78 = (cx.fp as u64).wrapping_add(26624);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (a4 as u64) as *mut u8, 176);
	v81 = a4.wrapping_add(176u64);
	v82 = (((a5 as u64)) as *const u32).read_unaligned();
	v89 = (((v50.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v82).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v81 as u64)) as *mut i64).write_unaligned(((v89 as i64)));
	v92 = a4.wrapping_add(184u64);
	v94 = (((v47.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v92 as u64)) as *mut i64).write_unaligned(((v94 as i64)));
	v97 = a4.wrapping_add(192u64);
	v99 = (((v47.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v97 as u64)) as *mut i64).write_unaligned(((v99 as i64)));
	v102 = a4.wrapping_add(200u64);
	v104 = (((v47.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v102 as u64)) as *mut i64).write_unaligned(((v104 as i64)));
	v107 = a4.wrapping_add(208u64);
	v109 = (((v47.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
	(((v107 as u64)) as *mut i64).write_unaligned(((v109 as i64)));
	v112 = a4.wrapping_add(216u64);
	v114 = (((v47.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
	(((v112 as u64)) as *mut i64).write_unaligned(((v114 as i64)));
	v117 = a4.wrapping_add(224u64);
	v119 = (((v47.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v117 as u64)) as *mut i64).write_unaligned(((v119 as i64)));
	v122 = a4.wrapping_add(232u64);
	v124 = (((v47.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v122 as u64)) as *mut i64).write_unaligned(((v124 as i64)));
	v127 = a4.wrapping_add(240u64);
	v129 = (((v47.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v127 as u64)) as *mut i64).write_unaligned(((v129 as i64)));
	v132 = a4.wrapping_add(248u64);
	v134 = (((v47.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut i64).write_unaligned(((v134 as i64)));
	v137 = a4.wrapping_add(256u64);
	v139 = (((v47.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
	(((v137 as u64)) as *mut i64).write_unaligned(((v139 as i64)));
	v142 = a4.wrapping_add(264u64);
	v144 = (((v47.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
	(((v142 as u64)) as *mut i64).write_unaligned(((v144 as i64)));
	(((a4.wrapping_add(272u64) as u64)) as *mut u64).write_unaligned(v47);
	(((a4.wrapping_add(280u64) as u64)) as *mut u32).write_unaligned(v56);
	(((a4.wrapping_add(284u64) as u64)) as *mut u32).write_unaligned(a3);
	v153 = a4.wrapping_add(288u64);
	v154 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v153 as u64)) as *mut u32).write_unaligned(v154);
	v156 = (((v63 as u64)) as *const u32).read_unaligned();
	v158 = v59.wrapping_add(36u32.wrapping_mul(v156));
	v164 = (((v47.wrapping_add(((v158.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v164;
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cf67e34296fc3f5(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i9637de65be4d4fbd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d1b43e00198776c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = ia2f9f380143717ad(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `blk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d3b0546cbf0df77(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<2>;
	let mut v131: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<2>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<2>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<2>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<2>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<2>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<2>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<2>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<2>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<2>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<2>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<2>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<2>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<2>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v432: R<2>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<2>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<2>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v482: R<2>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<2>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<2>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v532: R<2>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<2>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<2>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<2>;
	let mut v574: u32;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v582: R<2>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<2>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
		v93 = lda_u64(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<1, 2>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<1, 2>(v93)), R([vdupq_n_u32(0); 1])));
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d79113a791c869e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
			v11 = i92f1dde5302559ab(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 15] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, v11);
						v30 = fla((cx.fp as u64).wrapping_add(18432), 80);
						cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, v22, v11);
						v34 = fla((cx.fp as u64).wrapping_add(18432), 80);
						cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i55d8bdc1c4f1d9fc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = idb6aeb8d8f37eb3b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d98a148de643398(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b3: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v14 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words1(v36)[first(&v31) & 15] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `i128_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dc76bc669b365d4(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) {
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
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((cx.fp as u64).wrapping_add(1536), 16);
	{ let i = words1(iota(0)); stj_u64(v5, v21, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, v23, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	return ;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dcc2831859533cc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v133: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v346: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<1>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v373: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v441: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: i64;
	let mut v697: R<2>;
	let mut v699: R<2>;
	let mut v704: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v709: R<1>;
	let mut v710: u32;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v542: bool;
	let mut v719: u32;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v720: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: i64;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: i64;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: i64;
	let mut v612: R<2>;
	let mut v614: R<2>;
	let mut v619: R<1>;
	let mut v736: R<2>;
	let mut v737: i64;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v624: R<1>;
	let mut v625: u32;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v753: u32;
	let mut v634: u32;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v651: R<2>;
	let mut v652: i64;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v668: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v57 = i43564bab807be190(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v58 = v57;
		v59 = and_r(v1, v58);
		v60 = any(&v59);
		if v60 {
			v62 = icf5e18a8cff376ea(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v59, a0, a1, a2, a3);
			(v65, v66) = (v59, v62);
			break 'b3;
		} else {
			(v65, v66) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v67 = bic_r(v1, v65);
		v68 = any(&v67);
		if v68 {
			'b9: {
				v70 = add64(a0, splat64(24u64 as u64));
				v71 = lda_u64(v70, v67);
				v72 = add64(a0, splat64(8u64 as u64));
				v73 = lda_u64(v72, v67);
				v74 = add64(a0, splat64(40u64 as u64));
				v75 = lda_u64(v72, v67);
				v76 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, v73, v74, v75, a2);
				v81 = lda_u32(add64(v71, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v67);
				v84 = cne_r(and_r(v81, splat(65535u32 as u32)), splat(21u32 as u32));
				v85 = and_r(v67, v84);
				v86 = any(&v85);
				if v86 {
					sta_u32(a3, v85, a2);
					v92 = bsl_r(v85, splat(4u32 as u32), v66);
					v93 = orr_r(v65, v85);
					(v96, v97) = (v93, v92);
					break 'b9;
				} else {
					(v96, v97) = (v65, v66);
					break 'b9;
				}
			}
			v98 = bic_r(v67, v96);
			v99 = any(&v98);
			if v99 {
				v101 = lda_u64(v72, v98);
				v102 = lda_u64(v72, v98);
				v103 = i11c7a65a345bdbb8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v98, v101, v74, v102, a2);
				(v106, v107, v108, v109) = (v98, v103, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v110 = any(&v106);
						if v110 {
							v120 = cne_r(v107, splat(4294967295u32 as u32));
							v121 = and_r(v106, v120);
							v122 = any(&v121);
							if v122 {
								v125 = lda_u64(v70, v121);
								v126 = lda_u64(v72, v121);
								v127 = lda_u64(v72, v121);
								v128 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v121, v126, v74, v127, v107);
								v133 = lda_u32(add64(v125, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v128)), R([vdupq_n_u32(0); 1]))), v121);
								v138 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v133, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v139 = and_r(v121, v138);
								v141 = ceq_r(v108, splat(0u32 as u32));
								v142 = bic_r(v139, v141);
								v144 = bsl_r(v139, bsl_r(v142, v109, v107), v109);
								v146 = bsl_r(v139, add_r(v108, splat(1u32 as u32)), v108);
								v147 = bic_r(v121, v96);
								v148 = any(&v147);
								if v148 {
									v151 = lda_u64(v72, v147);
									v152 = lda_u64(v72, v147);
									v153 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v151, v74, v152, v107);
									v154 = lda_u64(v72, v147);
									v155 = lda_u64(v72, v147);
									v156 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v154, v74, v155, a2);
									v158 = clt_r(v153, v156);
									v159 = bic_r(v147, v158);
									v160 = bsl_r(v159, splat(4294967295u32 as u32), v153);
									(v106, v107, v108, v109) = (v147, v160, v146, v144);
									continue 'l12;
								} else {
									(v112, v113) = (v146, v144);
									break 'b17;
								}
							} else {
								(v112, v113) = (v108, v109);
								break 'b17;
							}
						} else {
							(v112, v113) = (v108, v109);
							break 'b17;
						}
					}
					'b22: {
						v115 = cne_r(v112, splat(1u32 as u32));
						v116 = and_r(v98, v115);
						v117 = any(&v116);
						if v117 {
							sta_u32(a3, v116, a2);
							v164 = bsl_r(v116, splat(5u32 as u32), v97);
							v165 = orr_r(v96, v116);
							(v168, v169) = (v165, v164);
							break 'b22;
						} else {
							(v168, v169) = (v96, v97);
							break 'b22;
						}
					}
					v170 = bic_r(v98, v168);
					v171 = any(&v170);
					if v171 {
						'b27: {
							v173 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v170, a0, v113, 29u32);
							v175 = cne_r(v173, splat(4294967295u32 as u32));
							v176 = and_r(v170, v175);
							v177 = any(&v176);
							if v177 {
								sta_u32(a3, v176, v113);
								v181 = bsl_r(v176, splat(6u32 as u32), v169);
								v182 = orr_r(v168, v176);
								(v185, v186) = (v182, v181);
								break 'b27;
							} else {
								(v185, v186) = (v168, v169);
								break 'b27;
							}
						}
						v187 = bic_r(v170, v185);
						v188 = any(&v187);
						if v188 {
							'b32: {
								v190 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v187, a0, a2, 28u32);
								v192 = cne_r(v190, splat(4294967295u32 as u32));
								v193 = and_r(v187, v192);
								v194 = any(&v193);
								if v194 {
									sta_u32(a3, v193, a2);
									v198 = bsl_r(v193, splat(7u32 as u32), v186);
									v199 = orr_r(v185, v193);
									(v202, v203) = (v199, v198);
									break 'b32;
								} else {
									(v202, v203) = (v185, v186);
									break 'b32;
								}
							}
							v204 = bic_r(v187, v202);
							v205 = any(&v204);
							if v205 {
								v207 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v208 = icf71eb1f40564d61(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v204, a0, v113, v207, a3);
								v210 = cne_r(v208, splat(4294967295u32 as u32));
								v211 = and_r(v204, v210);
								v212 = bsl_r(v211, v208, v203);
								v213 = orr_r(v202, v211);
								v214 = bic_r(v204, v213);
								v215 = any(&v214);
								if v215 {
									'b39: {
										v218 = add64(a0, splat64(176u64 as u64));
										v219 = lda_u64(v218, v214);
										v220 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v221 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a1, 0u32, v219, v220, v221, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v223 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a0, v113, 30u32);
										v225 = cne_r(v223, splat(4294967295u32 as u32));
										v226 = and_r(v214, v225);
										v227 = any(&v226);
										if v227 {
											v230 = i3b925d5bdd7ec6c7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a1, a2, splat((-1i64 as i32) as u32), v223, a3);
											v232 = cne_r(v230, splat(4294967295u32 as u32));
											v233 = and_r(v226, v232);
											v234 = bsl_r(v233, v230, v212);
											v235 = orr_r(v213, v233);
											(v238, v239) = (v235, v234);
											break 'b39;
										} else {
											(v238, v239) = (v213, v212);
											break 'b39;
										}
									}
									v240 = bic_r(v214, v238);
									v241 = any(&v240);
									if v241 {
										v243 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v240, a0, a2, 27u32);
										v245 = ceq_r(v243, splat(4294967295u32 as u32));
										v246 = and_r(v240, v245);
										v247 = bsl_r(v246, splat(4294967295u32 as u32), v239);
										v248 = orr_r(v238, v246);
										v249 = bic_r(v240, v248);
										v250 = any(&v249);
										if v250 {
											'b46: {
												v253 = lda_u64(v70, v249);
												v254 = lda_u64(v72, v249);
												v255 = lda_u64(v72, v249);
												v256 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v249, v254, v74, v255, v243);
												v261 = lda_u32(add64(v253, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v256)), R([vdupq_n_u32(0); 1]))), v249);
												v264 = cne_r(and_r(v261, splat(65535u32 as u32)), splat(23u32 as u32));
												v265 = and_r(v249, v264);
												v266 = any(&v265);
												if v266 {
													sta_u32(a3, v265, v243);
													v270 = bsl_r(v265, splat(8u32 as u32), v247);
													v271 = orr_r(v248, v265);
													(v274, v275) = (v271, v270);
													break 'b46;
												} else {
													(v274, v275) = (v248, v247);
													break 'b46;
												}
											}
											v276 = bic_r(v249, v274);
											v277 = any(&v276);
											if v277 {
												v279 = lda_u64(v72, v276);
												v280 = lda_u64(v72, v276);
												v281 = i11c7a65a345bdbb8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v276, v279, v74, v280, v243);
												(v284, v285, v286, v287, v288) = (v276, v281, v274, splat((0i64 as i32) as u32), v275);
												'l49: loop {
													'b54: {
														v289 = any(&v284);
														if v289 {
															v297 = cne_r(v285, splat(4294967295u32 as u32));
															v298 = and_r(v284, v297);
															v299 = any(&v298);
															if v299 {
																'b59: {
																	v302 = i1f80888bc75805c1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v298, a0, v285);
																	v304 = ceq_r(v302, R([vdupq_n_u32(0); 1]));
																	v305 = and_r(v298, v304);
																	v306 = bic_r(v298, v305);
																	v307 = bic_r(v306, v286);
																	v308 = any(&v307);
																	if v308 {
																		'b60: {
																			v311 = lda_u64(v70, v307);
																			v312 = lda_u64(v72, v307);
																			v313 = lda_u64(v72, v307);
																			v314 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v307, v312, v74, v313, v285);
																			v319 = lda_u32(add64(v311, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v314)), R([vdupq_n_u32(0); 1]))), v307);
																			v320 = and_r(v319, splat(65535u32 as u32));
																			v322 = ceq_r(v320, splat(25u32 as u32));
																			v323 = and_r(v307, v322);
																			v324 = bic_r(v307, v322);
																			v325 = any(&v323);
																			if v325 {
																				v335 = lda_u64(add64(a0, splat64(184u64 as u64)), v323);
																				v336 = i34b5791f924073c1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v323, a0, a1, a2, v287, v335, v285, a3);
																				v338 = cne_r(v336, splat(4294967295u32 as u32));
																				v339 = and_r(v323, v338);
																				v340 = bsl_r(v339, v336, v288);
																				v341 = orr_r(v286, v339);
																				(v344, v345) = (v340, v341);
																				break 'b60;
																			} else {
																				(v344, v345) = (v288, v286);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v346 = any(&v324);
																			if v346 {
																				'b70: {
																					v349 = ceq_r(v320, splat(26u32 as u32));
																					v350 = and_r(v324, v349);
																					v351 = bic_r(v324, v349);
																					v352 = any(&v350);
																					if v352 {
																						'b71: {
																							v364 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v350, a0, v285, 33u32);
																							v366 = ceq_r(v364, splat(4294967295u32 as u32));
																							v367 = and_r(v350, v366);
																							v368 = any(&v367);
																							if v368 {
																								sta_u32(a3, v367, v285);
																								v376 = bsl_r(v367, splat(9u32 as u32), v344);
																								v377 = orr_r(v345, v367);
																								(v380, v381) = (v377, v376);
																								break 'b71;
																							} else {
																								(v380, v381) = (v345, v344);
																								break 'b71;
																							}
																						}
																						v382 = bic_r(v350, v305);
																						v383 = bic_r(v382, v380);
																						v384 = any(&v383);
																						if v384 {
																							'b83: {
																								v386 = lda_u64(v70, v383);
																								v387 = lda_u64(v72, v383);
																								v388 = lda_u64(v72, v383);
																								v389 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v383, v387, v74, v388, v364);
																								v394 = lda_u32(add64(v386, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v389)), R([vdupq_n_u32(0); 1]))), v383);
																								v397 = cne_r(and_r(v394, splat(65535u32 as u32)), splat(25u32 as u32));
																								v398 = and_r(v383, v397);
																								v399 = any(&v398);
																								if v399 {
																									sta_u32(a3, v398, v364);
																									v403 = bsl_r(v398, splat(10u32 as u32), v381);
																									v404 = orr_r(v380, v398);
																									(v407, v408) = (v404, v403);
																									break 'b83;
																								} else {
																									(v407, v408) = (v380, v381);
																									break 'b83;
																								}
																							}
																							v409 = bic_r(v383, v305);
																							v410 = bic_r(v409, v407);
																							v411 = any(&v410);
																							if v411 {
																								v414 = lda_u64(add64(a0, splat64(192u64 as u64)), v410);
																								v415 = i34b5791f924073c1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v410, a0, a1, a2, v287, v414, v364, a3);
																								v417 = cne_r(v415, splat(4294967295u32 as u32));
																								v418 = and_r(v410, v417);
																								v419 = bsl_r(v418, v415, v408);
																								v420 = orr_r(v407, v418);
																								(v371, v372) = (v419, v420);
																								break 'b70;
																							} else {
																								(v371, v372) = (v408, v407);
																								break 'b70;
																							}
																						} else {
																							(v371, v372) = (v381, v380);
																							break 'b70;
																						}
																					} else {
																						(v371, v372) = (v344, v345);
																						break 'b70;
																					}
																				}
																				v373 = any(&v351);
																				if v373 {
																					'b82: {
																						v424 = ceq_r(v320, splat(27u32 as u32));
																						v425 = and_r(v351, v424);
																						v426 = bic_r(v351, v424);
																						v427 = any(&v425);
																						if v427 {
																							'b84: {
																								v430 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v425, a0, v285, 35u32);
																								v432 = ceq_r(v430, splat(4294967295u32 as u32));
																								v433 = and_r(v425, v432);
																								v434 = any(&v433);
																								if v434 {
																									sta_u32(a3, v433, v285);
																									v444 = bsl_r(v433, splat(11u32 as u32), v371);
																									v445 = orr_r(v372, v433);
																									(v448, v449) = (v445, v444);
																									break 'b84;
																								} else {
																									(v448, v449) = (v372, v371);
																									break 'b84;
																								}
																							}
																							v450 = bic_r(v425, v305);
																							v451 = bic_r(v450, v448);
																							v452 = any(&v451);
																							if v452 {
																								'b93: {
																									v454 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v451, a0, v285, 36u32);
																									v456 = ceq_r(v454, splat(4294967295u32 as u32));
																									v457 = bic_r(v451, v456);
																									v458 = any(&v457);
																									if v458 {
																										v461 = lda_u64(v70, v457);
																										v462 = lda_u64(v72, v457);
																										v463 = lda_u64(v72, v457);
																										v464 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v457, v462, v74, v463, v454);
																										v469 = lda_u32(add64(v461, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v464)), R([vdupq_n_u32(0); 1]))), v457);
																										v471 = bsl_r(v457, and_r(v469, splat(65535u32 as u32)), splat(0u32 as u32));
																										v474 = v471;
																										break 'b93;
																									} else {
																										v474 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v475 = ceq_r(v474, splat(31u32 as u32));
																									v477 = orr_r(v475, ceq_r(v474, splat(32u32 as u32)));
																									v478 = v477;
																									v479 = and_r(v451, v478);
																									v480 = any(&v479);
																									if v480 {
																										v483 = lda_u64(add64(a0, splat64(16u64 as u64)), v479);
																										v488 = lda_u32(add64(v483, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 1]))), v479);
																										v489 = cat_w(v488, R([vdupq_n_u32(0); 1]));
																										v491 = lda_u64(add64(a0, splat64(216u64 as u64)), v479);
																										v493 = bsl_r(v479, eq64(v489, v491), v477);
																										v496 = v493;
																										break 'b96;
																									} else {
																										v496 = v477;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v497 = v496;
																									v498 = and_r(v451, v497);
																									v499 = any(&v498);
																									if v499 {
																										'b102: {
																											v501 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v498, a0, v285, 34u32);
																											v503 = ceq_r(v501, splat(4294967295u32 as u32));
																											v504 = and_r(v498, v503);
																											v505 = any(&v504);
																											if v505 {
																												sta_u32(a3, v504, v285);
																												v517 = bsl_r(v504, splat(12u32 as u32), v449);
																												v518 = orr_r(v448, v504);
																												(v521, v522) = (v518, v517);
																												break 'b102;
																											} else {
																												(v521, v522) = (v448, v449);
																												break 'b102;
																											}
																										}
																										v523 = bic_r(v498, v305);
																										v524 = bic_r(v523, v521);
																										v525 = any(&v524);
																										if v525 {
																											'b114: {
																												v527 = v475;
																												v528 = and_r(v524, v527);
																												v529 = bic_r(v524, v527);
																												v530 = any(&v528);
																												if v530 {
																													'b117: {
																														v533 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v528, a0, v454, 39u32);
																														v535 = ceq_r(v533, splat(4294967295u32 as u32));
																														v536 = and_r(v528, v535);
																														v537 = any(&v536);
																														if v537 {
																															sta_u32(a3, v536, v454);
																															v545 = bsl_r(v536, splat(16u32 as u32), v522);
																															v546 = orr_r(v521, v536);
																															(v549, v550) = (v546, v545);
																															break 'b117;
																														} else {
																															(v549, v550) = (v521, v522);
																															break 'b117;
																														}
																													}
																													v551 = bic_r(v528, v305);
																													v552 = bic_r(v551, v549);
																													v553 = any(&v552);
																													if v553 {
																														v555 = lda_u64(v218, v552);
																														v556 = sx64(v287);
																														v557 = ((-1i64 as i32) as i64);
																														v559 = lda_u64(add64(a0, splat64(208u64 as u64)), v552);
																														v561 = lda_u64(add64(a0, splat64(16u64 as u64)), v552);
																														v566 = lda_u32(add64(v561, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v533)), R([vdupq_n_u32(0); 1]))), v552);
																														i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a1, 1u32, v555, v220, v556, splat64(v557 as u64), v559, cat_w(v566, R([vdupq_n_u32(0); 1])));
																														v569 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a0, v454, 30u32);
																														v571 = cne_r(v569, splat(4294967295u32 as u32));
																														v572 = and_r(v552, v571);
																														v573 = any(&v572);
																														if v573 {
																															v576 = i3b925d5bdd7ec6c7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v572, a0, a1, a2, v287, v569, a3);
																															v578 = cne_r(v576, splat(4294967295u32 as u32));
																															v579 = and_r(v572, v578);
																															v580 = bsl_r(v579, v576, v550);
																															v581 = orr_r(v549, v579);
																															(v540, v541) = (v580, v581);
																															break 'b114;
																														} else {
																															(v540, v541) = (v550, v549);
																															break 'b114;
																														}
																													} else {
																														(v540, v541) = (v550, v549);
																														break 'b114;
																													}
																												} else {
																													(v540, v541) = (v522, v521);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v542 = any(&v529);
																												if v542 {
																													'b130: {
																														v584 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v529, a0, v454, 35u32);
																														v586 = ceq_r(v584, splat(4294967295u32 as u32));
																														v587 = and_r(v529, v586);
																														v588 = any(&v587);
																														if v588 {
																															sta_u32(a3, v587, v454);
																															v598 = bsl_r(v587, splat(17u32 as u32), v540);
																															v599 = orr_r(v541, v587);
																															(v602, v603) = (v599, v598);
																															break 'b130;
																														} else {
																															(v602, v603) = (v541, v540);
																															break 'b130;
																														}
																													}
																													v604 = bic_r(v529, v305);
																													v605 = bic_r(v604, v602);
																													v606 = any(&v605);
																													if v606 {
																														v608 = lda_u64(v218, v605);
																														v609 = sx64(v287);
																														v610 = ((-1i64 as i32) as i64);
																														v612 = lda_u64(add64(a0, splat64(208u64 as u64)), v605);
																														v614 = lda_u64(add64(a0, splat64(16u64 as u64)), v605);
																														v619 = lda_u32(add64(v614, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v584)), R([vdupq_n_u32(0); 1]))), v605);
																														i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v605, a1, 1u32, v608, v220, v609, splat64(v610 as u64), v612, cat_w(v619, R([vdupq_n_u32(0); 1])));
																														if v606 {
																															(v624, v625, v626, v627) = (v605, 0u32, v603, v602);
																															'l141: loop {
																																'b148: {
																																	if ((v625 == 0u32)) {
																																		v634 = 34u32;
																																		break 'b148;
																																	} else {
																																		v634 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v635 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v624, a0, v454, v634);
																																	v637 = ceq_r(v635, splat(4294967295u32 as u32));
																																	v638 = and_r(v624, v637);
																																	v639 = any(&v638);
																																	if v639 {
																																		sta_u32(a3, v638, v454);
																																		v642 = bsl_r(v638, splat(18u32 as u32), v626);
																																		v643 = orr_r(v627, v638);
																																		(v646, v647) = (v643, v642);
																																		break 'b153;
																																	} else {
																																		(v646, v647) = (v627, v626);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v648 = bic_r(v624, v646);
																																	v649 = any(&v648);
																																	if v649 {
																																		v651 = lda_u64(v218, v648);
																																		v652 = (v625 as i64);
																																		i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a1, 2u32, v651, v220, v609, splat64(v610 as u64), splat64(v652 as u64), cat_w(v635, R([vdupq_n_u32(0); 1])));
																																		v655 = if67406113319e289(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a0, a1, v635, a3);
																																		v657 = cne_r(v655, splat(4294967295u32 as u32));
																																		v658 = and_r(v648, v657);
																																		v659 = bsl_r(v658, v655, v647);
																																		v660 = orr_r(v646, v658);
																																		(v663, v664) = (v660, v659);
																																		break 'b156;
																																	} else {
																																		(v663, v664) = (v646, v647);
																																		break 'b156;
																																	}
																																}
																																v665 = bic_r(v624, v663);
																																v666 = any(&v665);
																																if v666 {
																																	v668 = v625.wrapping_add(1u32);
																																	if v666 {
																																		if ((v668 < 2u32)) {
																																			(v624, v625, v626, v627) = (v665, v668, v664, v663);
																																			continue 'l141;
																																		} else {
																																			(v591, v592) = (v663, v664);
																																			break 'b125;
																																		}
																																	} else {
																																		(v591, v592) = (v663, v664);
																																		break 'b125;
																																	}
																																} else {
																																	(v591, v592) = (v663, v664);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v591, v592) = (v602, v603);
																															break 'b125;
																														}
																													} else {
																														(v591, v592) = (v602, v603);
																														break 'b125;
																													}
																												} else {
																													(v591, v592) = (v541, v540);
																													break 'b125;
																												}
																											}
																											v593 = bic_r(v524, v305);
																											v594 = bic_r(v593, v591);
																											v595 = any(&v594);
																											if v595 {
																												v676 = lda_u64(v218, v594);
																												v677 = sx64(v287);
																												v678 = ((-1i64 as i32) as i64);
																												i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a1, 2u32, v676, v220, v677, splat64(v678 as u64), splat64(v678 as u64), cat_w(v501, R([vdupq_n_u32(0); 1])));
																												v681 = if67406113319e289(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a0, a1, v501, a3);
																												v683 = cne_r(v681, splat(4294967295u32 as u32));
																												v684 = and_r(v594, v683);
																												v685 = bsl_r(v684, v681, v592);
																												v686 = orr_r(v591, v684);
																												v687 = bic_r(v594, v686);
																												v689 = bsl_r(v687, add_r(v287, splat((1i64 as i32) as u32)), v287);
																												v690 = orr_r(v305, v687);
																												(v508, v509, v510, v511) = (v690, v686, v689, v685);
																												break 'b101;
																											} else {
																												(v508, v509, v510, v511) = (v305, v591, v287, v592);
																												break 'b101;
																											}
																										} else {
																											(v508, v509, v510, v511) = (v305, v521, v287, v522);
																											break 'b101;
																										}
																									} else {
																										(v508, v509, v510, v511) = (v305, v448, v287, v449);
																										break 'b101;
																									}
																								}
																								v512 = bic_r(v451, v508);
																								v513 = bic_r(v512, v509);
																								v514 = any(&v513);
																								if v514 {
																									v693 = lda_u64(v218, v513);
																									v694 = sx64(v510);
																									v695 = ((-1i64 as i32) as i64);
																									v697 = lda_u64(add64(a0, splat64(200u64 as u64)), v513);
																									v699 = lda_u64(add64(a0, splat64(16u64 as u64)), v513);
																									v704 = lda_u32(add64(v699, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 1]))), v513);
																									i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v513, a1, 1u32, v693, v220, v694, splat64(v695 as u64), v697, cat_w(v704, R([vdupq_n_u32(0); 1])));
																									if v514 {
																										(v709, v710, v711, v712) = (v513, 0u32, v511, v509);
																										'l111: loop {
																											'b120: {
																												if ((v710 == 0u32)) {
																													v719 = 34u32;
																													break 'b120;
																												} else {
																													v719 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v720 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v709, a0, v285, v719);
																												v722 = ceq_r(v720, splat(4294967295u32 as u32));
																												v723 = and_r(v709, v722);
																												v724 = any(&v723);
																												if v724 {
																													sta_u32(a3, v723, v285);
																													v727 = bsl_r(v723, splat(12u32 as u32), v711);
																													v728 = orr_r(v712, v723);
																													(v731, v732) = (v728, v727);
																													break 'b133;
																												} else {
																													(v731, v732) = (v712, v711);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v733 = bic_r(v709, v731);
																												v734 = any(&v733);
																												if v734 {
																													v736 = lda_u64(v218, v733);
																													v737 = (v710 as i64);
																													i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a1, 2u32, v736, v220, v694, splat64(v695 as u64), splat64(v737 as u64), cat_w(v720, R([vdupq_n_u32(0); 1])));
																													v740 = if67406113319e289(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a0, a1, v720, a3);
																													v742 = cne_r(v740, splat(4294967295u32 as u32));
																													v743 = and_r(v733, v742);
																													v744 = bsl_r(v743, v740, v732);
																													v745 = orr_r(v731, v743);
																													(v748, v749) = (v745, v744);
																													break 'b140;
																												} else {
																													(v748, v749) = (v731, v732);
																													break 'b140;
																												}
																											}
																											v750 = bic_r(v709, v748);
																											v751 = any(&v750);
																											if v751 {
																												v753 = v710.wrapping_add(1u32);
																												if v751 {
																													if ((v753 < 2u32)) {
																														(v709, v710, v711, v712) = (v750, v753, v749, v748);
																														continue 'l111;
																													} else {
																														(v437, v438, v439, v440) = (v508, v749, v748, v510);
																														break 'b82;
																													}
																												} else {
																													(v437, v438, v439, v440) = (v508, v749, v748, v510);
																													break 'b82;
																												}
																											} else {
																												(v437, v438, v439, v440) = (v508, v749, v748, v510);
																												break 'b82;
																											}
																										}
																									} else {
																										(v437, v438, v439, v440) = (v508, v511, v509, v510);
																										break 'b82;
																									}
																								} else {
																									(v437, v438, v439, v440) = (v508, v511, v509, v510);
																									break 'b82;
																								}
																							} else {
																								(v437, v438, v439, v440) = (v305, v449, v448, v287);
																								break 'b82;
																							}
																						} else {
																							(v437, v438, v439, v440) = (v305, v371, v372, v287);
																							break 'b82;
																						}
																					}
																					v441 = any(&v426);
																					if v441 {
																						sta_u32(a3, v426, v285);
																						v762 = bsl_r(v426, splat(13u32 as u32), v438);
																						v763 = orr_r(v439, v426);
																						(v355, v356, v357, v358) = (v437, v763, v440, v762);
																						break 'b67;
																					} else {
																						(v355, v356, v357, v358) = (v437, v439, v440, v438);
																						break 'b67;
																					}
																				} else {
																					(v355, v356, v357, v358) = (v305, v372, v287, v371);
																					break 'b67;
																				}
																			} else {
																				(v355, v356, v357, v358) = (v305, v345, v287, v344);
																				break 'b67;
																			}
																		}
																		v359 = bic_r(v307, v355);
																		v360 = bic_r(v359, v356);
																		v362 = bsl_r(v360, add_r(v357, splat((1i64 as i32) as u32)), v357);
																		(v328, v329, v330) = (v356, v362, v358);
																		break 'b59;
																	} else {
																		(v328, v329, v330) = (v286, v287, v288);
																		break 'b59;
																	}
																}
																v331 = bic_r(v298, v328);
																v332 = any(&v331);
																if v332 {
																	v766 = lda_u64(v72, v331);
																	v767 = lda_u64(v72, v331);
																	v768 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v766, v74, v767, v285);
																	v769 = lda_u64(v72, v331);
																	v770 = lda_u64(v72, v331);
																	v771 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v769, v74, v770, v243);
																	v773 = clt_r(v768, v771);
																	v774 = bic_r(v331, v773);
																	v775 = bsl_r(v774, splat(4294967295u32 as u32), v768);
																	(v284, v285, v286, v287, v288) = (v331, v775, v328, v329, v330);
																	continue 'l49;
																} else {
																	(v291, v292) = (v328, v330);
																	break 'b54;
																}
															} else {
																(v291, v292) = (v286, v288);
																break 'b54;
															}
														} else {
															(v291, v292) = (v286, v288);
															break 'b54;
														}
													}
													v293 = bic_r(v276, v291);
													v294 = bsl_r(v293, splat(4294967295u32 as u32), v292);
													v89 = v294;
													break 'b8;
												}
											} else {
												v89 = v275;
												break 'b8;
											}
										} else {
											v89 = v247;
											break 'b8;
										}
									} else {
										v89 = v239;
										break 'b8;
									}
								} else {
									v89 = v212;
									break 'b8;
								}
							} else {
								v89 = v203;
								break 'b8;
							}
						} else {
							v89 = v186;
							break 'b8;
						}
					} else {
						v89 = v169;
						break 'b8;
					}
				}
			} else {
				v89 = v97;
				break 'b8;
			}
		} else {
			v89 = v66;
			break 'b8;
		}
	}
	return v89;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0df956eb6f37f370(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v16: R<2>;
	let mut v31: u64;
	let mut v36: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v39: u32;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v26 = clt_r(splat(v12 as u32), a4);
				v27 = and_r(v11, v26);
				v28 = any(&v27);
				if v28 {
					v31 = (v12 as u64);
					v36 = bsl_w(v27, orr_r(v13, splat64(v31.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v28 {
						v39 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v27, v39, v36);
						continue 'l1;
					} else {
						v16 = v36;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(37632), 368);
			v18 = fla((cx.fp as u64).wrapping_add(49408), 368);
			v19 = (l64(a0)[first(&v1) & 15] as u64);
			v21 = eq64(a0, splat64(v19 as u64));
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, a0, a1);
				v43 = fla((cx.fp as u64).wrapping_add(91136), 368);
				cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
				break 'b11;
			} else {
				ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, v19, a1);
				v47 = fla((cx.fp as u64).wrapping_add(91136), 368);
				cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
				break 'b11;
			}
		}
		cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v1, 368);
		v51 = fla((cx.fp as u64).wrapping_add(37936), 368);
		{ let i = words1(iota(0)); stj_u32(v1, a4, |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(37808), 368);
		{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(37808)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v55 = fla((cx.fp as u64).wrapping_add(37928), 368);
		{ let i = words1(iota(0)); stj_u32(v1, a3, |j| (((cx.fp as u64).wrapping_add(37928)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v57 = fla((cx.fp as u64).wrapping_add(37912), 368);
		{ let i = words1(iota(0)); stj_u64(v1, v16, |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v59 = fla((cx.fp as u64).wrapping_add(37920), 368);
		{ let i = words1(iota(0)); stj_u64(v1, v16, |j| (((cx.fp as u64).wrapping_add(37920)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v61 = fla((cx.fp as u64).wrapping_add(61440), 368);
		cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v1, 368);
		v63 = fla((cx.fp as u64).wrapping_add(6912), 368);
		cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
		v65 = fla((cx.fp as u64).wrapping_add(18944), 368);
		cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
		return ;
	}
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e4aa1bdc784b0d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: u32;
	let mut v180: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 15] as u64);
				v71 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v62, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v62, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v62, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v62, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v116, 176);
								v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v150 = (l64(v147)[first(&v116) & 15] as u64);
								ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v143, v146, true);
								v152 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v152 as u64); 16], &v116, 216);
								v155 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v156 = bsl_r(v116, v155, v85);
								v157 = v143.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v158);
								v160 = (words1(v156)[first(&v116) & 15] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								idef47040e179673a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 16], &v116, 64);
								v166 = ld_u32(((cx.fp as u64).wrapping_add(43776).wrapping_add(12u64)) as *const u8, iota(0), 64);
								v167 = bsl_r(v116, v166, v86);
								v168 = (((v157 as u64)) as *const u32).read_unaligned();
								v169 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v168);
								v170 = (words1(v167)[first(&v116) & 15] as u32);
								(v173, v174, v175) = (v170, v156, v167);
								break 'b25;
							} else {
								(v173, v174, v175) = (v45, v85, v86);
								break 'b25;
							}
						}
						v177 = (words1(bsl_r(v138, splat(0u32 as u32), splat(v173 as u32)))[first(&v62) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v93, a3, v177);
						if v63 {
							v180 = v84.wrapping_add(1u32);
							if v63 {
								if ((v180 < v48)) {
									(v84, v85, v86) = (v180, v174, v175);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

