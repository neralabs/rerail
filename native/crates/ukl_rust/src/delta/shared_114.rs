//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_clear_items_n`, called.
pub(super) unsafe fn if8131b52555c6f5e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `anti_rows_anti_items`'s chunk of every lane.
pub(super) unsafe fn if82721c97a1aa50f(cx: Cx) {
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
	id546189867d15bd7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_hash_items_n`, called.
pub(super) unsafe fn if85a265ad542d20f(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: u32;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = (cx.fp as u64 + 7424);
			{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v20 as u64) as *mut u8, 32); }
			v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v24 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, splat(v23 as u32));
			v25 = (cx.fp as u64 + 7440);
			v26 = (((v25 as u64)) as *const u64).read_unaligned();
			v30 = lda_u32(add64(add64(v24, splat64(((v26 as u64)) as u64)), splat64(24u64 as u64)), v1);
			v34 = v30;
			break 'b3;
		} else {
			v32 = iac97b1314ae685ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `enc_word`, called.
pub(super) unsafe fn if883fe9edf16ad41(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v23: i64;
	let mut v26: u64;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v133: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v135: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v251: bool;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v253: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v197: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v329: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v210: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v277: R<4>;
	let mut v336: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v299: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v348: bool;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v312: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v778: R<4>;
	let mut v780: R<2>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v785: R<2>;
	let mut v788: R<4>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v795: R<2>;
	let mut v796: R<4>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v350: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v573: R<4>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<4>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v582: R<4>;
	let mut v801: R<4>;
	let mut v802: R<4>;
	let mut v804: R<2>;
	let mut v805: R<4>;
	let mut v807: R<4>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<4>;
	let mut v825: R<4>;
	let mut v826: R<4>;
	let mut v816: R<2>;
	let mut v817: R<4>;
	let mut v818: R<4>;
	let mut v797: R<2>;
	let mut v798: R<4>;
	let mut v393: bool;
	let mut v606: bool;
	let mut v583: R<4>;
	let mut v589: R<4>;
	let mut v591: R<4>;
	let mut v592: R<4>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<4>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v827: bool;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v395: R<4>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v829: R<4>;
	let mut v884: R<4>;
	let mut v885: R<4>;
	let mut v887: R<2>;
	let mut v888: R<4>;
	let mut v890: R<4>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<4>;
	let mut v902: R<4>;
	let mut v903: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v624: R<4>;
	let mut v625: R<4>;
	let mut v627: R<4>;
	let mut v629: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<4>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v645: R<4>;
	let mut v650: R<4>;
	let mut v651: R<4>;
	let mut v653: R<4>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v841: R<4>;
	let mut v845: R<4>;
	let mut v846: R<4>;
	let mut v848: R<4>;
	let mut v850: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<4>;
	let mut v857: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v866: R<4>;
	let mut v871: R<4>;
	let mut v872: R<4>;
	let mut v874: R<4>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v830: R<2>;
	let mut v831: R<4>;
	let mut v832: R<2>;
	let mut v904: bool;
	let mut v427: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v659: R<2>;
	let mut v676: R<2>;
	let mut v678: R<4>;
	let mut v679: R<4>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<4>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v880: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v906: R<4>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v695: bool;
	let mut v916: R<4>;
	let mut v917: R<4>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v907: R<4>;
	let mut v908: R<2>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v557: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v697: R<4>;
	let mut v923: bool;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v716: R<4>;
	let mut v717: R<4>;
	let mut v720: R<4>;
	let mut v722: R<4>;
	let mut v723: R<4>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v731: R<4>;
	let mut v732: R<4>;
	let mut v734: R<4>;
	let mut v737: R<4>;
	let mut v738: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<4>;
	let mut v745: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v754: R<4>;
	let mut v759: R<4>;
	let mut v760: R<4>;
	let mut v762: R<4>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v698: R<4>;
	let mut v699: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: bool;
	let mut v508: bool;
	let mut v768: R<2>;
	let mut v964: R<2>;
	let mut v968: R<4>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v925: R<2>;
	let mut v927: R<4>;
	let mut v928: R<4>;
	let mut v930: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<4>;
	let mut v937: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v946: R<4>;
	let mut v951: R<4>;
	let mut v952: R<4>;
	let mut v954: R<4>;
	let mut v955: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v981: R<2>;
	let mut v517: R<4>;
	let mut v519: R<4>;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v539: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v547: R<4>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v553: R<2>;
	'b5: {
		v7 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v23 = 0i64;
		v26 = 0u64;
		v39 = (l64(a0)[first(&v7)] as u64);
		v41 = eq64(a0, splat64(v39 as u64));
		v42 = bic_r(v7, v41);
		v43 = (l64(a1)[first(&v7)] as u64);
		v45 = eq64(a1, splat64(v43 as u64));
		v46 = bic_r(v7, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v7)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v7, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			'b8: {
				v58 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v62 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v66 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v70 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v74 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v78 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v82 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v86 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v87 = ceq_r(v58, splat(1u32 as u32));
				v88 = ceq_r(v58, splat(3u32 as u32));
				v90 = orr_r(v87, v88);
				v91 = and_r(v7, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ceq_r(v62, splat(0u32 as u32));
					v100 = and_r(v91, v99);
					v101 = bic_r(v91, v100);
					v102 = any(&v101);
					if v102 {
						v112 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v113 = cat_w(v62, R([vdupq_n_u32(0); 2]));
						v115 = lo::<2, 4>(bsl_w(v101, { let w0 = l64(v112); let w1 = l64(v113); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
						v116 = add64(v112, splat64(63u64 as u64));
						v118 = add64(bsl_w(v101, { let w0 = l64(v116); let w1 = l64(v113); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
						v121 = lt64(v118, cat_w(v66, R([vdupq_n_u32(0); 2])));
						v122 = bic_r(v101, v121);
						v124 = bsl_r(v122, v66, (lo::<2, 4>(v118)));
						(v127, v128, v129, v130, v131, v132) = (v101, v115, splat64(v23 as u64), splat64(v26 as u64), splat64(v26 as u64), splat64(0u64 as u64));
						'l9: loop {
							'b18: {
								v133 = any(&v127);
								if v133 {
									v140 = clt_r(v128, v124);
									v141 = and_r(v127, v140);
									v142 = any(&v141);
									if v142 {
										'b27: {
											v145 = i2259af933dade623(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v141, a0, a3, v128);
											v146 = v145;
											v148 = sub64(v146, v78);
											v149 = v88;
											v150 = and_r(v141, v149);
											v151 = any(&v150);
											if v151 {
												v154 = cat_w(v128, R([vdupq_n_u32(0); 2]));
												v157 = mul64(v154, cat_w((lo::<2, 4>(v82)), R([vdupq_n_u32(0); 2])));
												v158 = cat_w(v128, R([vdupq_n_u32(0); 2]));
												v164 = shl64(mul64(v158, sar64(v82, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
												v168 = bsl_w(v150, add64(v164, shr64(v157, (16u64 as u32) % 64)), v129);
												v170 = sub64(v148, v168);
												v173 = bsl_w(v150, sub64(v170, v86), v148);
												(v176, v177) = (v173, v168);
												break 'b27;
											} else {
												(v176, v177) = (v148, v129);
												break 'b27;
											}
										}
										v179 = mul64(cat_w(v128, R([vdupq_n_u32(0); 2])), v113);
										v181 = ge64(v179, add64(v112, splat64(64u64 as u64)));
										v185 = orr_r(v181, ge64(v112, add64(v179, v113)));
										v186 = and_r(v141, v185);
										v187 = bsl_w(v186, splat64(0u64 as u64), v130);
										v188 = bic_r(v141, v186);
										v190 = ge64(v179, v112);
										v191 = and_r(v188, v190);
										v192 = bic_r(v188, v190);
										v197 = bsl_w(v191, shlv64(v176, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v179, v112))), R([vdupq_n_u32(0); 2]))), splat(63))), v131);
										v202 = bsl_w(v192, shrv64(v176, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v112, v179))), R([vdupq_n_u32(0); 2]))), splat(63))), v197);
										v203 = bsl_w(v188, v202, v187);
										v205 = bsl_w(v141, orr_r(v132, v203), v132);
										v206 = bic_r(v141, v100);
										v207 = any(&v206);
										if v207 {
											v210 = bsl_r(v206, add_r(v128, splat(1u32 as u32)), v128);
											(v127, v128, v129, v130, v131, v132) = (v206, v210, v177, v203, v202, v205);
											continue 'l9;
										} else {
											v135 = v205;
											break 'b18;
										}
									} else {
										v135 = v132;
										break 'b18;
									}
								} else {
									v135 = v132;
									break 'b18;
								}
							}
							v136 = bsl_w(v101, v135, splat64(0u64 as u64));
							v137 = orr_r(v100, v101);
							(v105, v106, v107) = (v137, v135, v136);
							break 'b8;
						}
					} else {
						(v105, v106, v107) = (v100, splat64(0u64 as u64), splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v105, v106, v107) = (v15, splat64(0u64 as u64), splat64(v26 as u64));
					break 'b8;
				}
			}
			v108 = bic_r(v7, v105);
			v109 = any(&v108);
			if v109 {
				'b20: {
					v214 = ceq_r(v58, splat(2u32 as u32));
					v215 = and_r(v108, v214);
					v216 = any(&v215);
					if v216 {
						v220 = ceq_r(a4, splat(0u32 as u32));
						v221 = bic_r(v215, v220);
						v222 = bsl_r(v221, v70, v62);
						v224 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v225 = cat_w(v222, R([vdupq_n_u32(0); 2]));
						v227 = lo::<2, 4>(bsl_w(v215, { let w0 = l64(v224); let w1 = l64(v225); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
						v228 = add64(v224, splat64(63u64 as u64));
						v230 = add64(bsl_w(v215, { let w0 = l64(v228); let w1 = l64(v225); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
						v233 = lt64(v230, cat_w(v74, R([vdupq_n_u32(0); 2])));
						v234 = bic_r(v215, v233);
						v236 = bsl_r(v234, v74, (lo::<2, 4>(v230)));
						(v245, v246, v247, v248, v249, v250) = (v215, v227, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), v106);
						'l19: loop {
							'b30: {
								v251 = any(&v245);
								if v251 {
									v259 = clt_r(v246, v236);
									v260 = and_r(v245, v259);
									v261 = any(&v260);
									if v261 {
										'b40: {
											v264 = i6a77644f1b3a3961(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v260, a0, a3, v246);
											v265 = and_r(v260, v220);
											v266 = bic_r(v260, v220);
											v267 = any(&v265);
											if v267 {
												v270 = i2259af933dade623(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v265, a0, a3, v264);
												v271 = v270;
												v274 = bsl_w(v265, sub64(v271, v78), v247);
												v277 = v274;
												break 'b40;
											} else {
												v277 = v247;
												break 'b40;
											}
										}
										v279 = bsl_w(v266, cat_w(v264, R([vdupq_n_u32(0); 2])), v277);
										v281 = mul64(cat_w(v246, R([vdupq_n_u32(0); 2])), v225);
										v283 = ge64(v281, add64(v224, splat64(64u64 as u64)));
										v287 = orr_r(v283, ge64(v224, add64(v281, v225)));
										v288 = and_r(v260, v287);
										v289 = bsl_w(v288, splat64(0u64 as u64), v248);
										v290 = bic_r(v260, v288);
										v292 = ge64(v281, v224);
										v293 = and_r(v290, v292);
										v294 = bic_r(v290, v292);
										v299 = bsl_w(v293, shlv64(v279, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v281, v224))), R([vdupq_n_u32(0); 2]))), splat(63))), v249);
										v304 = bsl_w(v294, shrv64(v279, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v224, v281))), R([vdupq_n_u32(0); 2]))), splat(63))), v299);
										v305 = bsl_w(v290, v304, v289);
										v307 = bsl_w(v260, orr_r(v250, v305), v250);
										v308 = bic_r(v260, v105);
										v309 = any(&v308);
										if v309 {
											v312 = bsl_r(v308, add_r(v246, splat(1u32 as u32)), v246);
											(v245, v246, v247, v248, v249, v250) = (v308, v312, v279, v305, v304, v307);
											continue 'l19;
										} else {
											v253 = v307;
											break 'b30;
										}
									} else {
										v253 = v250;
										break 'b30;
									}
								} else {
									v253 = v250;
									break 'b30;
								}
							}
							v254 = bic_r(v215, v105);
							v255 = bsl_w(v254, v253, v107);
							v256 = orr_r(v105, v254);
							(v239, v240, v241) = (v256, v253, v255);
							break 'b20;
						}
					} else {
						(v239, v240, v241) = (v105, v106, v107);
						break 'b20;
					}
				}
				v242 = bic_r(v108, v239);
				v243 = any(&v242);
				if v243 {
					'b39: {
						v316 = ceq_r(v58, splat(4u32 as u32));
						v317 = and_r(v242, v316);
						v318 = any(&v317);
						if v318 {
							'b42: {
								v322 = lda_u64(add64(a0, splat64(248u64 as u64)), v317);
								v324 = ceq_r(a4, splat(0u32 as u32));
								v325 = and_r(v317, v324);
								v326 = any(&v325);
								if v326 {
									v336 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									(v345, v346, v347) = (v325, v74, splat(0u32 as u32));
									'l41: loop {
										'b55: {
											v348 = any(&v345);
											if v348 {
												v354 = cgt_r(sub_r(v346, v347), splat(1u32 as u32));
												v355 = and_r(v345, v354);
												v356 = any(&v355);
												if v356 {
													v360 = R(core::array::from_fn(|r| vshlq_u32(add_r(v347, v346).0[r], vdupq_n_s32(-1))));
													v362 = lda_u32(add64(a3, splat64(24u64 as u64)), v355);
													v364 = lda_u32(add64(a3, splat64(28u64 as u64)), v355);
													v370 = lda_u64(add64(v322, cat_w(add_r(add_r(v362, mul_r(v360, v364)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v355);
													v372 = ge64(v336, v370);
													v373 = and_r(v355, v372);
													v374 = bic_r(v355, v372);
													v375 = bsl_r(v373, v360, v347);
													v376 = bsl_r(v374, v360, v346);
													v377 = bic_r(v355, v239);
													(v345, v346, v347) = (v377, v376, v375);
													continue 'l41;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										}
										v350 = bic_r(v325, v239);
										(v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v350, v347, v15, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat64(v26 as u64), splat64(v26 as u64), v240);
										'l61: loop {
											'b78: {
												v393 = any(&v380);
												if v393 {
													v400 = clt_r(v381, v74);
													v401 = and_r(v380, v400);
													v402 = any(&v401);
													if v402 {
														'b98: {
															v406 = lda_u32(add64(a3, splat64(24u64 as u64)), v401);
															v408 = lda_u32(add64(a3, splat64(28u64 as u64)), v401);
															v410 = add_r(v406, mul_r(v381, v408));
															v414 = lda_u64(add64(v322, cat_w(add_r(v410, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v401);
															v415 = add64(v336, splat64(64u64 as u64));
															v417 = ge64(v414, v415);
															v418 = and_r(v401, v417);
															v419 = orr_r(v382, v418);
															v420 = bic_r(v401, v419);
															v421 = bic_r(v420, v239);
															v422 = any(&v421);
															if v422 {
																v427 = lda_u64(add64(v322, cat_w(v410, R([vdupq_n_u32(0); 2]))), v421);
																v431 = lda_u64(add64(v322, cat_w(add_r(v410, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v421);
																v432 = v431;
																v433 = v427;
																v434 = sub64(v432, v433);
																v435 = { let w0 = l64(v434); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																v437 = bsl_r(v421, (lo::<2, 4>(v435)), v383);
																v439 = bsl_r(v421, sub_r(splat(64u32 as u32), v437), v384);
																v440 = mul_r(v381, splat(128u32 as u32));
																v441 = sub_r(v66, v440);
																v443 = clt_r(splat(128u32 as u32), v441);
																v444 = and_r(v421, v443);
																v445 = bic_r(v421, v443);
																v447 = bsl_r(v445, v441, bsl_r(v444, splat(128u32 as u32), v385));
																v448 = bsl_r(v421, v447, v386);
																v450 = ceq_r(v439, splat(0u32 as u32));
																v451 = and_r(v421, v450);
																v452 = bic_r(v421, v419);
																v453 = bic_r(v452, v451);
																v454 = bic_r(v453, v239);
																v455 = any(&v454);
																if v455 {
																	'b110: {
																		v470 = ge64(v414, v336);
																		v471 = and_r(v454, v470);
																		v472 = bic_r(v454, v470);
																		v473 = bsl_r(v471, splat(0u32 as u32), v387);
																		v474 = any(&v472);
																		if v474 {
																			v477 = sub64(v336, v414);
																			v478 = cat_w(v439, R([vdupq_n_u32(0); 2]));
																			v481 = bsl_r(v472, (lo::<2, 4>(bsl_w(v472, { let w0 = l64(v477); let w1 = l64(v478); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), v473);
																			v484 = v481;
																			break 'b110;
																		} else {
																			v484 = v473;
																			break 'b110;
																		}
																	}
																	v485 = add64(v336, splat64(63u64 as u64));
																	v486 = sub64(v485, v414);
																	v487 = cat_w(v439, R([vdupq_n_u32(0); 2]));
																	v490 = add_r((lo::<2, 4>(bsl_w(v454, { let w0 = l64(v486); let w1 = l64(v487); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																	v492 = clt_r(v448, v490);
																	v493 = and_r(v454, v492);
																	v494 = bic_r(v454, v492);
																	v496 = bsl_r(v494, v490, bsl_r(v493, v448, v388));
																	v497 = bsl_r(v454, v496, v389);
																	v499 = lt64(v485, v414);
																	v500 = and_r(v454, v499);
																	v501 = bsl_r(v500, splat(0u32 as u32), v497);
																	(v503, v504, v505, v506, v507) = (v454, v484, v390, v391, v392);
																	'l116: loop {
																		v508 = any(&v503);
																		if v508 {
																			v511 = clt_r(v504, v501);
																			v512 = and_r(v503, v511);
																			v513 = any(&v512);
																			if v513 {
																				v517 = i2259af933dade623(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v512, a0, a3, add_r(v440, v504));
																				v519 = sub64(v517, v433);
																				v522 = add64(v414, mul64(cat_w(v504, R([vdupq_n_u32(0); 2])), v487));
																				v523 = ge64(v522, v415);
																				v527 = orr_r(v523, ge64(v336, add64(v522, v487)));
																				v528 = and_r(v512, v527);
																				v529 = bsl_w(v528, splat64(0u64 as u64), v505);
																				v530 = bic_r(v512, v528);
																				v532 = ge64(v522, v336);
																				v533 = and_r(v530, v532);
																				v534 = bic_r(v530, v532);
																				v539 = bsl_w(v533, shlv64(v519, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v522, v336))), R([vdupq_n_u32(0); 2]))), splat(63))), v506);
																				v544 = bsl_w(v534, shrv64(v519, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v336, v522))), R([vdupq_n_u32(0); 2]))), splat(63))), v539);
																				v545 = bsl_w(v530, v544, v529);
																				v547 = bsl_w(v512, orr_r(v507, v545), v507);
																				v548 = bic_r(v512, v239);
																				v549 = any(&v548);
																				if v549 {
																					v553 = bsl_r(v548, add_r(v504, splat(1u32 as u32)), v504);
																					(v503, v504, v505, v506, v507) = (v548, v553, v545, v544, v547);
																					continue 'l116;
																				} else {
																					(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v545, v544, v547);
																					break 'b98;
																				}
																			} else {
																				(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v505, v506, v507);
																				break 'b98;
																			}
																		} else {
																			(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v505, v506, v507);
																			break 'b98;
																		}
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v387, v388, v389, v390, v391, v392);
																	break 'b98;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v383, v384, v385, v386, v387, v388, v389, v390, v391, v392);
																break 'b98;
															}
														}
														if v422 {
															v557 = bsl_r(v421, add_r(v381, splat(1u32 as u32)), v381);
															(v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v421, v557, v419, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467);
															continue 'l61;
														} else {
															v395 = v467;
															break 'b78;
														}
													} else {
														v395 = v392;
														break 'b78;
													}
												} else {
													v395 = v392;
													break 'b78;
												}
											}
											v396 = bsl_w(v350, v395, v241);
											v397 = orr_r(v239, v350);
											(v339, v340, v341) = (v397, v395, v396);
											break 'b42;
										}
									}
								} else {
									(v339, v340, v341) = (v239, v240, v241);
									break 'b42;
								}
							}
							v342 = bic_r(v317, v339);
							v343 = any(&v342);
							if v343 {
								'b63: {
									v561 = cgt_r(v62, splat(0u32 as u32));
									v562 = and_r(v342, v561);
									v563 = any(&v562);
									if v563 {
										v567 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
										v568 = cat_w(v62, R([vdupq_n_u32(0); 2]));
										v570 = lo::<2, 4>(bsl_w(v562, { let w0 = l64(v567); let w1 = l64(v568); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v571 = add64(v567, splat64(63u64 as u64));
										v573 = add64(bsl_w(v562, { let w0 = l64(v571); let w1 = l64(v568); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
										v576 = lt64(v573, cat_w(v74, R([vdupq_n_u32(0); 2])));
										v577 = bic_r(v562, v576);
										v579 = bsl_r(v577, v74, (lo::<2, 4>(v573)));
										(v601, v602, v603, v604, v605) = (v562, v570, splat64(v26 as u64), splat64(v26 as u64), v340);
										'l62: loop {
											v606 = any(&v601);
											if v606 {
												v609 = clt_r(v602, v579);
												v610 = and_r(v601, v609);
												v611 = any(&v610);
												if v611 {
													v615 = mul64(cat_w(v602, R([vdupq_n_u32(0); 2])), v568);
													v617 = lda_u32(add64(a3, splat64(24u64 as u64)), v610);
													v619 = lda_u32(add64(a3, splat64(28u64 as u64)), v610);
													v624 = lda_u64(add64(v322, cat_w(add_r(v617, mul_r(v602, v619)), R([vdupq_n_u32(0); 2]))), v610);
													v625 = v624;
													v627 = sub64(v625, v78);
													v629 = ge64(v615, add64(v567, splat64(64u64 as u64)));
													v633 = orr_r(v629, ge64(v567, add64(v615, v568)));
													v634 = and_r(v610, v633);
													v635 = bsl_w(v634, splat64(0u64 as u64), v603);
													v636 = bic_r(v610, v634);
													v638 = ge64(v615, v567);
													v639 = and_r(v636, v638);
													v640 = bic_r(v636, v638);
													v645 = bsl_w(v639, shlv64(v627, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v615, v567))), R([vdupq_n_u32(0); 2]))), splat(63))), v604);
													v650 = bsl_w(v640, shrv64(v627, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v567, v615))), R([vdupq_n_u32(0); 2]))), splat(63))), v645);
													v651 = bsl_w(v636, v650, v635);
													v653 = bsl_w(v610, orr_r(v605, v651), v605);
													v654 = bic_r(v610, v339);
													v655 = any(&v654);
													if v655 {
														v659 = bsl_r(v654, add_r(v602, splat(1u32 as u32)), v602);
														(v601, v602, v603, v604, v605) = (v654, v659, v651, v650, v653);
														continue 'l62;
													} else {
														v582 = v653;
														break 'b63;
													}
												} else {
													v582 = v605;
													break 'b63;
												}
											} else {
												v582 = v605;
												break 'b63;
											}
										}
									} else {
										v582 = v340;
										break 'b63;
									}
								}
								v583 = cat_w(v74, R([vdupq_n_u32(0); 2]));
								v589 = mul64(add64(shr64(add64(mul64(v583, cat_w(v62, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
								v591 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v592 = add64(v591, splat64(64u64 as u64));
								v594 = ge64(v589, v592);
								v595 = and_r(v342, v594);
								v596 = bsl_w(v595, v582, v341);
								v597 = orr_r(v339, v595);
								v598 = bic_r(v342, v597);
								v599 = any(&v598);
								if v599 {
									'b91: {
										v663 = lt64(v589, v591);
										v664 = and_r(v598, v663);
										v665 = bic_r(v598, v663);
										v666 = any(&v664);
										if v666 {
											v669 = sub64(v591, v589);
											v670 = cat_w(v70, R([vdupq_n_u32(0); 2]));
											v672 = lo::<2, 4>(bsl_w(v664, { let w0 = l64(v669); let w1 = l64(v670); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
											v675 = v672;
											break 'b91;
										} else {
											v675 = splat(v17 as u32);
											break 'b91;
										}
									}
									v676 = bsl_r(v665, splat(0u32 as u32), v675);
									v678 = sub64(add64(v591, splat64(63u64 as u64)), v589);
									v679 = cat_w(v70, R([vdupq_n_u32(0); 2]));
									v682 = add_r((lo::<2, 4>(bsl_w(v598, { let w0 = l64(v678); let w1 = l64(v679); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
									v684 = clt_r(v74, v682);
									v685 = bic_r(v598, v684);
									v686 = bsl_r(v685, v682, v74);
									(v688, v689, v690, v691, v692, v693, v694) = (v598, v676, splat(v17 as u32), splat(v17 as u32), splat64(v26 as u64), splat64(v26 as u64), v582);
									'l99: loop {
										'b113: {
											v695 = any(&v688);
											if v695 {
												v702 = clt_r(v689, v686);
												v703 = and_r(v688, v702);
												v704 = any(&v703);
												if v704 {
													v708 = lda_u32(add64(a3, splat64(24u64 as u64)), v703);
													v710 = lda_u32(add64(a3, splat64(28u64 as u64)), v703);
													v712 = add_r(v708, mul_r(v689, v710));
													v716 = lda_u64(add64(v322, cat_w(add_r(v712, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v703);
													v717 = v716;
													v720 = lda_u64(add64(v322, cat_w(v712, R([vdupq_n_u32(0); 2]))), v703);
													v722 = sub64(v717, v720);
													v723 = { let w0 = l64(v722); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
													v725 = bsl_r(v703, (lo::<2, 4>(v723)), v690);
													v727 = bsl_r(v703, sub_r(splat(64u32 as u32), v725), v691);
													v731 = lda_u64(add64(v322, cat_w(add_r(v712, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v703);
													v732 = shl64(v731, (7u64 as u32) % 64);
													v734 = orr_r(v732, cat_w(v727, R([vdupq_n_u32(0); 2])));
													v737 = add64(v589, mul64(cat_w(v689, R([vdupq_n_u32(0); 2])), v679));
													v738 = ge64(v737, v592);
													v742 = orr_r(v738, ge64(v591, add64(v737, v679)));
													v743 = and_r(v703, v742);
													v744 = bsl_w(v743, splat64(0u64 as u64), v692);
													v745 = bic_r(v703, v743);
													v747 = ge64(v737, v591);
													v748 = and_r(v745, v747);
													v749 = bic_r(v745, v747);
													v754 = bsl_w(v748, shlv64(v734, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v737, v591))), R([vdupq_n_u32(0); 2]))), splat(63))), v693);
													v759 = bsl_w(v749, shrv64(v734, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v591, v737))), R([vdupq_n_u32(0); 2]))), splat(63))), v754);
													v760 = bsl_w(v745, v759, v744);
													v762 = bsl_w(v703, orr_r(v694, v760), v694);
													v763 = bic_r(v703, v597);
													v764 = any(&v763);
													if v764 {
														v768 = bsl_r(v763, add_r(v689, splat(1u32 as u32)), v689);
														(v688, v689, v690, v691, v692, v693, v694) = (v763, v768, v725, v727, v760, v759, v762);
														continue 'l99;
													} else {
														v697 = v762;
														break 'b113;
													}
												} else {
													v697 = v694;
													break 'b113;
												}
											} else {
												v697 = v694;
												break 'b113;
											}
										}
										v698 = bsl_w(v598, v697, v596);
										v699 = orr_r(v597, v598);
										(v329, v330, v331) = (v699, v697, v698);
										break 'b39;
									}
								} else {
									(v329, v330, v331) = (v597, v582, v596);
									break 'b39;
								}
							} else {
								(v329, v330, v331) = (v339, v340, v341);
								break 'b39;
							}
						} else {
							(v329, v330, v331) = (v239, v240, v241);
							break 'b39;
						}
					}
					v332 = bic_r(v242, v329);
					v333 = any(&v332);
					if v333 {
						'b60: {
							v772 = ceq_r(v58, splat(5u32 as u32));
							v773 = and_r(v332, v772);
							v774 = any(&v773);
							if v774 {
								'b65: {
									v778 = lda_u64(add64(a0, splat64(248u64 as u64)), v773);
									v780 = lda_u32(add64(a0, splat64(304u64 as u64)), v773);
									v782 = add64(v778, cat_w(v780, R([vdupq_n_u32(0); 2])));
									v783 = mul_r(splat(8u32 as u32), a5);
									v785 = lda_u32(add64(a0, splat64(312u64 as u64)), v773);
									v788 = add64(v782, cat_w(mul_r(v783, v785), R([vdupq_n_u32(0); 2])));
									v790 = ceq_r(a4, splat(1u32 as u32));
									v791 = and_r(v773, v790);
									v792 = any(&v791);
									if v792 {
										v801 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
										v802 = cat_w(v62, R([vdupq_n_u32(0); 2]));
										v804 = lo::<2, 4>(bsl_w(v791, { let w0 = l64(v801); let w1 = l64(v802); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v805 = add64(v801, splat64(63u64 as u64));
										v807 = add64(bsl_w(v791, { let w0 = l64(v805); let w1 = l64(v802); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
										v810 = lt64(v807, cat_w(v74, R([vdupq_n_u32(0); 2])));
										v811 = bic_r(v791, v810);
										v813 = bsl_r(v811, v74, (lo::<2, 4>(v807)));
										(v822, v823, v824, v825, v826) = (v791, v804, splat64(v26 as u64), splat64(v26 as u64), v330);
										'l64: loop {
											'b85: {
												v827 = any(&v822);
												if v827 {
													v835 = clt_r(v823, v813);
													v836 = and_r(v822, v835);
													v837 = any(&v836);
													if v837 {
														v841 = mul64(cat_w(v823, R([vdupq_n_u32(0); 2])), v802);
														v845 = lda_u64(add64(v788, cat_w(mul_r(splat(8u32 as u32), v823), R([vdupq_n_u32(0); 2]))), v836);
														v846 = v845;
														v848 = sub64(v846, v78);
														v850 = ge64(v841, add64(v801, splat64(64u64 as u64)));
														v854 = orr_r(v850, ge64(v801, add64(v841, v802)));
														v855 = and_r(v836, v854);
														v856 = bsl_w(v855, splat64(0u64 as u64), v824);
														v857 = bic_r(v836, v855);
														v859 = ge64(v841, v801);
														v860 = and_r(v857, v859);
														v861 = bic_r(v857, v859);
														v866 = bsl_w(v860, shlv64(v848, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v841, v801))), R([vdupq_n_u32(0); 2]))), splat(63))), v825);
														v871 = bsl_w(v861, shrv64(v848, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v801, v841))), R([vdupq_n_u32(0); 2]))), splat(63))), v866);
														v872 = bsl_w(v857, v871, v856);
														v874 = bsl_w(v836, orr_r(v826, v872), v826);
														v875 = bic_r(v836, v329);
														v876 = any(&v875);
														if v876 {
															v880 = bsl_r(v875, add_r(v823, splat(1u32 as u32)), v823);
															(v822, v823, v824, v825, v826) = (v875, v880, v872, v871, v874);
															continue 'l64;
														} else {
															v829 = v874;
															break 'b85;
														}
													} else {
														v829 = v826;
														break 'b85;
													}
												} else {
													v829 = v826;
													break 'b85;
												}
											}
											v830 = bic_r(v791, v329);
											v831 = bsl_w(v830, v829, v331);
											v832 = orr_r(v329, v830);
											(v816, v817, v818) = (v832, v829, v831);
											break 'b65;
										}
									} else {
										(v816, v817, v818) = (v329, v330, v331);
										break 'b65;
									}
								}
								v819 = bic_r(v773, v816);
								v820 = any(&v819);
								if v820 {
									v884 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v885 = cat_w(v70, R([vdupq_n_u32(0); 2]));
									v887 = lo::<2, 4>(bsl_w(v819, { let w0 = l64(v884); let w1 = l64(v885); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v888 = add64(v884, splat64(63u64 as u64));
									v890 = add64(bsl_w(v819, { let w0 = l64(v888); let w1 = l64(v885); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v893 = lt64(v890, cat_w(v66, R([vdupq_n_u32(0); 2])));
									v894 = bic_r(v819, v893);
									v896 = bsl_r(v894, v66, (lo::<2, 4>(v890)));
									(v899, v900, v901, v902, v903) = (v819, v887, splat64(v26 as u64), splat64(v26 as u64), v817);
									'l86: loop {
										'b102: {
											v904 = any(&v899);
											if v904 {
												v911 = clt_r(v900, v896);
												v912 = and_r(v899, v911);
												v913 = any(&v912);
												if v913 {
													v916 = i2259af933dade623(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v912, a0, a3, v900);
													v917 = v916;
													(v920, v921, v922) = (v912, splat(0u32 as u32), v74);
													'l109: loop {
														'b121: {
															v923 = any(&v920);
															if v923 {
																v958 = clt_r(v921, v922);
																v959 = and_r(v920, v958);
																v960 = any(&v959);
																if v960 {
																	v964 = R(core::array::from_fn(|r| vshlq_u32(add_r(v921, v922).0[r], vdupq_n_s32(-1))));
																	v968 = lda_u64(add64(v788, cat_w(mul_r(splat(8u32 as u32), v964), R([vdupq_n_u32(0); 2]))), v959);
																	v971 = lt64s(v968, v917);
																	v972 = and_r(v959, v971);
																	v973 = bic_r(v959, v971);
																	v975 = bsl_r(v972, add_r(v964, splat(1u32 as u32)), v921);
																	v976 = bsl_r(v973, v964, v922);
																	v977 = bic_r(v959, v816);
																	(v920, v921, v922) = (v977, v975, v976);
																	continue 'l109;
																} else {
																	break 'b121;
																}
															} else {
																break 'b121;
															}
														}
														v925 = bic_r(v912, v816);
														v927 = mul64(cat_w(v900, R([vdupq_n_u32(0); 2])), v885);
														v928 = cat_w(v921, R([vdupq_n_u32(0); 2]));
														v930 = ge64(v927, add64(v884, splat64(64u64 as u64)));
														v934 = orr_r(v930, ge64(v884, add64(v927, v885)));
														v935 = and_r(v925, v934);
														v936 = bsl_w(v935, splat64(0u64 as u64), v901);
														v937 = bic_r(v925, v935);
														v939 = ge64(v927, v884);
														v940 = and_r(v937, v939);
														v941 = bic_r(v937, v939);
														v946 = bsl_w(v940, shlv64(v928, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v927, v884))), R([vdupq_n_u32(0); 2]))), splat(63))), v902);
														v951 = bsl_w(v941, shrv64(v928, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v884, v927))), R([vdupq_n_u32(0); 2]))), splat(63))), v946);
														v952 = bsl_w(v937, v951, v936);
														v954 = bsl_w(v925, orr_r(v903, v952), v903);
														v955 = any(&v925);
														if v955 {
															v981 = bsl_r(v925, add_r(v900, splat(1u32 as u32)), v900);
															(v899, v900, v901, v902, v903) = (v925, v981, v952, v951, v954);
															continue 'l86;
														} else {
															v906 = v954;
															break 'b102;
														}
													}
												} else {
													v906 = v903;
													break 'b102;
												}
											} else {
												v906 = v903;
												break 'b102;
											}
										}
										v907 = bsl_w(v819, v906, v818);
										v908 = orr_r(v816, v819);
										(v795, v796) = (v908, v907);
										break 'b60;
									}
								} else {
									(v795, v796) = (v816, v818);
									break 'b60;
								}
							} else {
								(v795, v796) = (v329, v331);
								break 'b60;
							}
						}
						v797 = bic_r(v332, v795);
						v798 = bsl_w(v797, splat64(0u64 as u64), v796);
						v96 = v798;
						break 'b5;
					} else {
						v96 = v331;
						break 'b5;
					}
				} else {
					v96 = v241;
					break 'b5;
				}
			} else {
				v96 = v107;
				break 'b5;
			}
		} else {
			v94 = i0ede48bf91e16a4b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v39, v43, a2, v48, a4, a5, a6);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `ch_measure`, called.
pub(super) unsafe fn if8a74237ae225cfd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v16: i64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v160: i64;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	v4 = k;
	v16 = 0i64;
	v25 = (l64(a0)[first(&v4)] as u64);
	v27 = eq64(a0, splat64(v25 as u64));
	v28 = bic_r(v4, v27);
	v29 = (l64(a1)[first(&v4)] as u64);
	v31 = eq64(a1, splat64(v29 as u64));
	v32 = bic_r(v4, v31);
	v33 = orr_r(v28, v32);
	v34 = any(&v33);
	if v34 {
		v37 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
		v39 = add64(a1, cat_w(v37, R([vdupq_n_u32(0); 2])));
		sta_u32(v39, v4, splat(0u32 as u32));
		v43 = add64(a1, cat_w(add_r(v37, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
		sta_u32(v43, v4, splat(0u32 as u32));
		v47 = add64(a1, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		sta_u32(v47, v4, splat(0u32 as u32));
		v51 = add64(a1, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
		sta_u32(v51, v4, splat(0u32 as u32));
		v53 = i3fe1c0f92c2fef7c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
		v55 = ceq_r(v53, splat(4294967295u32 as u32));
		v56 = and_r(v4, v55);
		v57 = bic_r(v4, v56);
		v58 = any(&v57);
		if v58 {
			v62 = add64(a0, splat64(176u64 as u64));
			v63 = lda_u32(v62, v57);
			v64 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v63, a2, splat(0u32 as u32));
			v65 = lda_u32(v62, v57);
			v66 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v65, a2, splat(1u32 as u32));
			v67 = ic9ed8ca3e277c42c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, a1, v64, v66);
			v68 = i157f80a63d8bb962(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v64, v66, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81) = (v57, v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32), splat(0u32 as u32));
			'l5: loop {
				'b10: {
					v82 = any(&v71);
					if v82 {
						v91 = cne_r(v72, splat(4294967295u32 as u32));
						v92 = and_r(v71, v91);
						v93 = any(&v92);
						if v93 {
							'b15: {
								v96 = add64(a0, splat64(180u64 as u64));
								v97 = lda_u32(v96, v92);
								v98 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v92, a0, v97, v72, splat(2u32 as u32));
								v99 = bsl_w(v92, v98, v73);
								v100 = lda_u32(v96, v92);
								v101 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v92, a0, v100, v72, splat(3u32 as u32));
								v102 = bsl_w(v92, v101, v74);
								v103 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v75);
								v104 = ic3743b887eaaf934(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, v64, v66, v99, v102);
								v106 = bsl_r(v92, add_r(v76, splat(1u32 as u32)), v76);
								v108 = bsl_r(v92, add_r(v77, v104), v77);
								v109 = cgt_r(v104, splat(16u32 as u32));
								v112 = and_r(v109, ceq_r(v78, splat(0u32 as u32)));
								v113 = and_r(v92, v112);
								v114 = bsl_r(v113, splat(2u32 as u32), v78);
								v115 = lda_u32(v96, v92);
								v116 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, v115, v72, splat(4u32 as u32));
								v118 = lda_u32(add64(a1, splat64(424u64 as u64)), v92);
								v120 = bsl_w(v92, cat_w(v118, R([vdupq_n_u32(0); 2])), v79);
								v122 = eq64(v116, v120);
								v123 = and_r(v92, v122);
								v124 = bic_r(v92, v123);
								v125 = bic_r(v124, v56);
								v126 = any(&v125);
								if v126 {
									v130 = bsl_r(v125, add_r(v80, splat(1u32 as u32)), v80);
									v131 = lda_u32(v96, v125);
									v132 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a0, v131, v72, splat(5u32 as u32));
									v133 = i71158c144c92c19e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a1, v132, v104);
									v135 = ceq_r(v133, splat(4294967295u32 as u32));
									v136 = and_r(v125, v135);
									v137 = bic_r(v125, v135);
									v139 = bsl_r(v136, add_r(v81, splat(1u32 as u32)), v81);
									v140 = ceq_r(v67, R([vdupq_n_u32(0); 2]));
									v142 = and_r(v140, cne_r(v133, splat(6u32 as u32)));
									v145 = and_r(v142, ceq_r(v114, splat(0u32 as u32)));
									v146 = and_r(v137, v145);
									v147 = bsl_r(v146, splat(3u32 as u32), v114);
									(v150, v151, v152) = (v147, v130, v139);
									break 'b15;
								} else {
									(v150, v151, v152) = (v114, v80, v81);
									break 'b15;
								}
							}
							v153 = bic_r(v92, v56);
							v154 = any(&v153);
							if v154 {
								v156 = i157f80a63d8bb962(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v153, a0, v64, v66, v103, v99, v102);
								v157 = bsl_r(v153, v156, v72);
								(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81) = (v153, v157, v99, v102, v103, v106, v108, v150, v120, v151, v152);
								continue 'l5;
							} else {
								(v84, v85, v86, v87, v88) = (v106, v150, v108, v151, v152);
								break 'b10;
							}
						} else {
							(v84, v85, v86, v87, v88) = (v76, v78, v77, v80, v81);
							break 'b10;
						}
					} else {
						(v84, v85, v86, v87, v88) = (v76, v78, v77, v80, v81);
						break 'b10;
					}
				}
				if v58 {
					'b20: {
						v160 = ((-1i64 as i32) as i64);
						v161 = ic3743b887eaaf934(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v64, v66, splat64(v160 as u64), splat64(v160 as u64));
						v163 = cgt_r(v84, splat(64u32 as u32));
						v164 = and_r(v57, v163);
						v165 = bic_r(v57, v163);
						v166 = bsl_r(v164, splat(1u32 as u32), v85);
						v167 = cgt_r(v161, splat(16u32 as u32));
						v170 = and_r(v167, ceq_r(v166, splat(0u32 as u32)));
						v171 = and_r(v165, v170);
						v172 = bsl_r(v171, splat(2u32 as u32), v166);
						v174 = cne_r(v172, splat(0u32 as u32));
						v175 = and_r(v57, v174);
						v176 = any(&v175);
						if v176 {
							sta_u32(v51, v175, v172);
							v180 = orr_r(v56, v175);
							v183 = v180;
							break 'b20;
						} else {
							v183 = v56;
							break 'b20;
						}
					}
					v184 = bic_r(v57, v183);
					v185 = any(&v184);
					if v185 {
						v187 = v67;
						v188 = bic_r(v184, v187);
						v190 = add_r(v84, bsl_r(v188, splat(1u32 as u32), splat(0u32 as u32)));
						v193 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v190, splat(1u32 as u32))));
						sta_u32(v39, v184, add_r(v193, mul_r(splat(4u32 as u32), add_r(v86, v161))));
						sta_u32(v43, v184, bsl_r(v188, add_r(splat(2u32 as u32), v87), splat(1u32 as u32)));
						sta_u32(v47, v184, orr_r(v190, R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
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
		iaeaa0a43002a513f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v25, v29, a2);
		return ;
	}
}

/// `order_open_items`'s chunk of every lane.
pub(super) unsafe fn if8a7b602267a7097(cx: Cx) {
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
	i64b8f59428677d5d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_clear_inner`, called.
pub(super) unsafe fn if92321e70fc6a03e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	v7 = k;
	v37 = 0u32;
	v48 = (l64(a3)[first(&v7)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v7, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 37376);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v7, v62);
		v64 = bic_r(v7, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words2(v60)[first(&v64)] as u32);
				v70 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(8u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v129 = lda_u32(add64(v83, splat64(60u64 as u64)), v125);
					v133 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v129.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v134 = and_r(v125, v133);
					v135 = bic_r(v125, v133);
					v136 = any(&v134);
					if v136 {
						v140 = lda_u32(add64(v77, splat64(4u64 as u64)), v134);
						v141 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v140);
						v143 = lda_u32(add64(v141, splat64(320u64 as u64)), v134);
						v144 = add_r(splat(320u32 as u32), v143);
						v146 = lda_u32(add64(v141, splat64(616u64 as u64)), v134);
						v148 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v144, v146).0[r], vdupq_n_s32(-2))));
						v151 = v148;
						break 'b12;
					} else {
						v151 = splat(v37 as u32);
						break 'b12;
					}
				}
				v154 = clt_r(v96, bsl_r(v135, splat(0u32 as u32), v151));
				v155 = and_r(v125, v154);
				v156 = any(&v155);
				if v156 {
					v158 = add64(v77, splat64(4u64 as u64));
					v159 = lda_u32(v158, v155);
					v160 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v155, v54, v159);
					v161 = lda_u32(v158, v155);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v155, v54, v161);
					v164 = lda_u32(add64(v162, splat64(616u64 as u64)), v155);
					sta_u32(add64(v160, cat_w(add_r(v164, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v155, splat(0u32 as u32));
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
		ic7958efe48ba2838(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe fn if92e403b176d8a4a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = ia32a162cea939bad(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2769eb2447de6e05(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `po_arity`, called.
pub(super) unsafe fn if9316a91147efd6b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = i61e8436843ebec19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, a2);
	v16 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 2u32);
	v17 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 3u32);
	v18 = i8d154940afeb9bed(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, v16, v17);
	return v18;
}

/// `row_before`, called.
pub(super) unsafe fn if97f20a2bdc12b30(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v25: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = clt_r(v18, splat(v13 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v36 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v30, v18), 1);
					v37 = v36;
					v38 = i981c8ff89e08eace(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, v37);
					v39 = i981c8ff89e08eace(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v30, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v19);
					v45 = orr_r(v20, v42);
					v46 = bic_r(v30, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v46, v51, v44, v45);
						continue 'l1;
					} else {
						(v23, v24) = (v45, v44);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v1, v23);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
	}
}

/// `fx_checked_here`, called.
pub(super) unsafe fn if994d831c0d33372(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	'b5: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(8u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v31 = add64(a0, splat64(44u64 as u64));
				v32 = lda_u32(v31, v0);
				v33 = ceq_r(v32, splat(4u32 as u32));
				v34 = v33;
				v35 = and_r(v0, v34);
				v37 = lda_u32(add64(a0, splat64(36u64 as u64)), v35);
				v40 = and_r(v33, ceq_r(v37, splat(1u32 as u32)));
				v41 = and_r(v0, v40);
				v42 = any(&v41);
				if v42 {
					v48 = ceq_r(v30, splat(1u32 as u32));
					v49 = v48;
					v50 = and_r(v41, v49);
					v51 = lda_u64(v22, v50);
					v57 = lda_u32(add64(v51, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v59 = lda_u32(add64(a0, splat64(40u64 as u64)), v50);
					v61 = and_r(v48, ceq_r(v57, v59));
					(v64, v65) = (v41, v61);
					break 'b6;
				} else {
					(v64, v65) = (v3, splat(if v13 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v66 = bic_r(v0, v64);
			v67 = lda_u32(v31, v66);
			v69 = ceq_r(v67, splat(4u32 as u32));
			v70 = and_r(v66, v69);
			v72 = bsl_r(v70, ceq_r(v30, splat(3u32 as u32)), v65);
			v73 = orr_r(v64, v70);
			v74 = bic_r(v66, v73);
			v76 = bsl_r(v74, ceq_r(v30, splat(0u32 as u32)), v72);
			v46 = v76;
			break 'b5;
		} else {
			v44 = iddecc2e009ed8001(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `po_added`, called.
pub(super) unsafe fn if9acb157a3c7ef0b(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v12 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v15 = i9cd165166c577d67(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v10, 65536u64);
		v16 = v15.wrapping_add(v12);
		v18 = splat(if ((v16 < v15)) { u32::MAX } else { 0 });
		v19 = bic_r(v2, v18);
		v20 = if any(&v19) { v16 } else { 18446744073709551615u64 };
		v21 = ge64(splat64(4294967295u64 as u64), a2);
		v24 = and_r(v21, splat(if ((v20 <= 4294967295u64)) { u32::MAX } else { 0 }));
		v25 = and_r(v2, v24);
		v27 = shr64(mul64(a2, splat64(v20 as u64)), (16u64 as u32) % 64);
		v28 = bic_r(v2, v25);
		v29 = any(&v28);
		if v29 {
			v32 = ge64(a2, splat64(v20 as u64));
			v33 = bic_r(v28, v32);
			v34 = bsl_w(v33, splat64(v20 as u64), a2);
			v35 = bsl_w(v33, a2, splat64(v20 as u64));
			v37 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, shr64(v34, (16u64 as u32) % 64), v35);
			v38 = bsl_w(v28, v37, v27);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v27;
			break 'b3;
		}
	}
	v42 = add64(a1, v41);
	v44 = lt64(v42, a1);
	v45 = bic_r(v2, v44);
	v46 = bsl_w(v45, v42, splat64(18446744073709551615u64 as u64));
	v47 = i9cd165166c577d67(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v14, 65536u64);
	v48 = add64(v46, splat64(v47 as u64));
	v50 = lt64(v48, v46);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

/// `k0_args`, called.
pub(super) unsafe fn if9d09f0ed6ad1514(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: i64;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v17 = (l64(a0)[first(&v0)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0)] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 2]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i9a34927847da9064(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, splat64(v74 as u64), v77, cat_w(v44, R([vdupq_n_u32(0); 2])));
									v80 = id59180ebc713624f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = id5a4516a1e58d4f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `consolidate_encplan`'s chunk of every lane.
pub(super) unsafe fn ifa5100a98157ed2a(cx: Cx) {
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
	ia9d8186ae45d483d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `room_of_room_of`'s chunk of every lane.
pub(super) unsafe fn ifa5d2217d7f4b8e5(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v48: i64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v134: R<2>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v135: bool;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v151: u32;
	let mut v145: i32;
	let mut v147: R<2>;
	let mut v169: R<4>;
	let mut v171: u64;
	let mut v174: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v198: R<2>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v188: u64;
	let mut v189: u32;
	let mut v211: u32;
	let mut v208: R<2>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: u32;
	let mut v221: u32;
	let mut v228: u32;
	let mut v223: u32;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v275: u32;
	let mut v241: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v243: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v244: u32;
	let mut v262: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v48 = 0i64;
		v51 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v55 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v59 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v55 >= v59)) {
				return;
			} else {
				v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v69 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v64 >= v69)) {
					return;
				} else {
					v73 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v78 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v73 >= v78)) {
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
	v83 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v84 = iota(cx.lid0);
	v85 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v86 = (cx.fp as u64 + 16896);
	v87 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v9, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v89 = (cx.fp as u64 + 50176);
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v13, v11, v83);
	if ((v92 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v96 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v13, v11, v92);
			v100 = v10.wrapping_add((((v92.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v106 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = v12.wrapping_add(v106);
			v108 = v13.wrapping_add(v106);
			v109 = v83.wrapping_sub(v96);
			v111 = ceq_r(v84, splat(0u32 as u32));
			v112 = any(&v111);
			if v112 {
				'b17: {
					v114 = v40.wrapping_add(0u64);
					v119 = (((v107.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v109 >= v119);
					if v120 {
						v134 = splat(if v120 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v131 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v132 = (v131 != 0u32);
							if v132 {
								v143 = splat(if v132 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v139 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v141 = bsl_r(v111, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
								v143 = v141;
								break 'b24;
							}
						}
						v145 = (words2(and_r(v143, splat(1)))[first(&v111)] as i32);
						v147 = bsl_r(v111, splat(if ((v145 != 0)) { u32::MAX } else { 0 }), splat(if v120 { u32::MAX } else { 0 }));
						v134 = v147;
						break 'b17;
					}
				}
				'b26: {
					v135 = (words2(v134)[first(&v111)] != 0);
					if v135 {
						v151 = 1u32;
						break 'b26;
					} else {
						v151 = 0u32;
						break 'b26;
					}
				}
				(((v114 as u64)) as *mut u32).write_unaligned(v151);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v125 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v126 = (v125 != 0u32);
		if v126 {
			return;
		} else {
			v156 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v156);
			v159 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v159);
			v162 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v162);
			v165 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v165);
			v168 = 0u32;
			'l25: loop {
				v169 = fla(cx.fp as u64 + 30208, 36);
				v171 = ((v168 as u64)).wrapping_mul(4u64);
				{ let i = words2(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 30208).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v174 = v168.wrapping_add(1u32);
				if ((v174 < 9u32)) {
					v168 = v174;
					continue 'l25;
				} else {
					v179 = (((v160.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v180 = (v179 as u32);
					(v182, v183, v184) = (v8, v84, splat64(v48 as u64));
					'l29: loop {
						'b34: {
							v185 = any(&v182);
							if v185 {
								v192 = clt_r(v183, splat(v180 as u32));
								v193 = and_r(v182, v192);
								v194 = any(&v193);
								if v194 {
									v198 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v183));
									v201 = ld_u64((0u64.wrapping_add((v160 as u64))) as *const u8, ix_on(v193, v198), 1);
									v202 = bsl_w(v193, v201, v184);
									i4bbffffb7848817f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v193, v157, (lo::<2, 4>(v202)), v169);
									if v194 {
										v208 = bsl_r(v193, add_r(v183, splat(v85 as u32)), v183);
										(v182, v183, v184) = (v193, v208, v202);
										continue 'l29;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							} else {
								break 'b34;
							}
						}
						v188 = (((v163.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v189 = (v188 as u32);
						v211 = 0u32;
						'l37: loop {
							'b40: {
								v213 = ((v211 as u64)).wrapping_mul(4u64);
								v215 = ld_u32(((cx.fp as u64 + 30208).wrapping_add((v213 as u64))) as *const u8, iota(0), 36);
								v216 = and_r(v84, splat(7));
								v217 = R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-3))));
								v218 = v85.checked_div(8u32).unwrap_or(0);
								if ((v218 <= 1u32)) {
									v221 = { let v = words2(v215); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v228 = v221;
									break 'b40;
								} else {
									'b45: {
										v223 = { let v = words2(v215); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v225 = ceq_r(v216, splat(0u32 as u32));
										v226 = any(&v225);
										if v226 {
											{ let i = words2(v217); stj_u32(v225, splat(v223 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b45;
										} else {
											break 'b45;
										}
									}
									(v238, v239, v240) = (v8, v216, splat(0u32 as u32));
									'l47: loop {
										'b54: {
											v241 = any(&v238);
											if v241 {
												v248 = clt_r(v239, splat(v218 as u32));
												v249 = and_r(v238, v248);
												v250 = any(&v249);
												if v250 {
													v256 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v249, v239), 4);
													v258 = bsl_r(v249, add_r(v240, v256), v240);
													if v250 {
														v262 = bsl_r(v249, add_r(v239, splat(8u32 as u32)), v239);
														(v238, v239, v240) = (v249, v262, v258);
														continue 'l47;
													} else {
														v243 = v258;
														break 'b54;
													}
												} else {
													v243 = v240;
													break 'b54;
												}
											} else {
												v243 = v240;
												break 'b54;
											}
										}
										v244 = { let v = words2(v243); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v228 = v244;
										break 'b40;
									}
								}
							}
							'b46: {
								if v112 {
									v268 = v166.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v211)) as u64)));
									v269 = (v228 as u64);
									(((v268 as u64)) as *mut u64).write_unaligned(v269.wrapping_add(((v189 as u64))));
									break 'b46;
								} else {
									break 'b46;
								}
							}
							v275 = v211.wrapping_add(1u32);
							if ((v275 < 9u32)) {
								v211 = v275;
								continue 'l37;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `layer_part_rows`, called.
pub(super) unsafe fn ifa8d50ce9a08b23c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	v1 = k;
	v13 = fla(cx.fp as u64 + 2816, 8);
	zro(at((cx.fp as u64 + 2816), iota(0), 8), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let i = words2(iota(0)); stj_u32(v1, v16, |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 2820, 8);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 2]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla(cx.fp as u64 + 3584, 8);
	cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = idb3abdeec941cbcd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v34, a0, a1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
				{ let i = words2(iota(0)); stj_u32(v40, v44, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = i45efb9cffd04edce(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v56, 0u32, v37, splat(4u32 as u32), 0u64);
			{ let i = words2(iota(0)); stj_u32(v51, add_r(v54, (lo::<2, 4>(v57))), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v62 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
			v63 = lda_u64(v55, v51);
			v64 = i45efb9cffd04edce(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v63, 0u32, v37, splat(2u32 as u32), 0u64);
			{ let i = words2(iota(0)); stj_u32(v51, add_r(v62, (lo::<2, 4>(v64))), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

