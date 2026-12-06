//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_clear_items_n`, called.
pub(super) unsafe fn i0c44bbec898c8801(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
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
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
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
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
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
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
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
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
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
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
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
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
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
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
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

/// `ow_hash`, called.
pub(super) unsafe fn i0c60b74218f3c836(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v13: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v15: R<4>;
	let mut v23: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v18 = clt_r(splat(v11 as u32), a3);
				v19 = and_r(v10, v18);
				v20 = any(&v19);
				if v20 {
					v23 = lda_u64(a0, v19);
					v27 = lda_u32(add64(a2, splat64((((v11 as u64)).wrapping_mul(4u64)) as u64)), v19);
					v28 = ib5121188055ae7b1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v19, a0, a1, v27);
					v30 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v19, v23, 0u32, v12, v28);
					v31 = bsl_w(v19, v30, v12);
					if v20 {
						v34 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v19, v34, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `wave_source_scan_inner`, called.
pub(super) unsafe fn i0c784b259b8ed5cf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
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
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v161: u32;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v201: u32;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v197: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: u64;
	let mut v224: bool;
	let mut v233: u64;
	let mut v234: bool;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v269: u64;
	let mut v270: u32;
	let mut v277: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v332: u64;
	let mut v333: R<4>;
	let mut v334: u64;
	let mut v295: u32;
	let mut v301: u64;
	let mut v306: R<2>;
	let mut v308: u32;
	let mut v314: u64;
	let mut v319: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v321: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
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
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = splat(if ((v144 < v136)) { u32::MAX } else { 0 });
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b25: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v168 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v161.wrapping_mul(v144).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v171 = splat(if ((v168.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										if v178 {
											v189 = bsl_r(v174, add_r(v145, splat(((v168 & 268435455u32)) as u32)), v145);
											(v181, v182, v183) = (v189, v146, v147);
											break 'b25;
										} else {
											v193 = bsl_r(v174, add_r(v146, splat(((v168 & 268435455u32)) as u32)), v146);
											v195 = bsl_r(v174, add_r(v147, splat(1u32 as u32)), v147);
											(v181, v182, v183) = (v145, v193, v195);
											break 'b25;
										}
									} else {
										(v181, v182, v183) = (v145, v146, v147);
										break 'b25;
									}
								}
								v184 = bic_r(v156, v124);
								v185 = any(&v184);
								if v185 {
									v197 = v144.wrapping_add(1u32);
									(v143, v144, v145, v146, v147) = (v184, v197, v181, v182, v183);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v182, v181, v183);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b30: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b30;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b30;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v139);
						v223 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v224 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v223);
						if ((!v224)) {
							return ;
						} else {
							if v126 {
								v233 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v234 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v233);
								if ((!v234)) {
									return ;
								} else {
									if v126 {
										v241 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v242 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										i3cdab1a9587760f9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v242, v136, v140, 1u32);
										v245 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v246 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v245);
										v247 = (((v213 as u64)) as *const u32).read_unaligned();
										v248 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v247);
										v250 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v251 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v250);
										(v254, v255, v256, v257) = (v125, 0u32, splat(v217 as u32), splat(v212 as u32));
										'l39: loop {
											'b44: {
												v258 = any(&v254);
												if v258 {
													v264 = splat(if ((v255 < v136)) { u32::MAX } else { 0 });
													v265 = and_r(v254, v264);
													v266 = any(&v265);
													if v266 {
														'b51: {
															v269 = v134.wrapping_add(324u64);
															v270 = (((v269 as u64)) as *const u32).read_unaligned();
															v277 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v270.wrapping_mul(v255).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v280 = splat(if ((v277.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
															v281 = and_r(v265, v280);
															v282 = bic_r(v265, v281);
															v283 = bic_r(v282, v124);
															v284 = any(&v283);
															if v284 {
																v287 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v283, v131, v134, v255, v140);
																if v287 {
																	v295 = (((v269 as u64)) as *const u32).read_unaligned();
																	v301 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v295.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v301 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v256))[last(&v283)] as u32));
																	v306 = bsl_r(v283, add_r(v256, splat(((v277 & 268435455u32)) as u32)), v256);
																	(v290, v291) = (v306, v257);
																	break 'b51;
																} else {
																	v308 = (((v269 as u64)) as *const u32).read_unaligned();
																	v314 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v308.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v314 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v257))[last(&v283)] as u32));
																	v319 = bsl_r(v283, add_r(v257, splat(((v277 & 268435455u32)) as u32)), v257);
																	(v290, v291) = (v256, v319);
																	break 'b51;
																}
															} else {
																(v290, v291) = (v256, v257);
																break 'b51;
															}
														}
														v292 = bic_r(v265, v124);
														v293 = any(&v292);
														if v293 {
															v321 = v255.wrapping_add(1u32);
															(v254, v255, v256, v257) = (v292, v321, v290, v291);
															continue 'l39;
														} else {
															(v260, v261) = (v291, v290);
															break 'b44;
														}
													} else {
														(v260, v261) = (v257, v256);
														break 'b44;
													}
												} else {
													(v260, v261) = (v257, v256);
													break 'b44;
												}
											}
											if v126 {
												(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v260)[last(&v125)] as u32));
												(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v125)] as u32));
												(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v332 = v251.wrapping_add(336u64);
												v333 = cat_w(v152, R([vdupq_n_u32(0); 2]));
												v334 = (((v332 as u64)) as *const u64).read_unaligned();
												(((v332 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v334 as u64), v333))[last(&v125)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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
	}
}

/// `px_insert`, called.
pub(super) unsafe fn i0caf69501e6a5a9c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v63 = i008d8d012ac38928(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
						v72 = { let a = l64(v70); let xs = words2(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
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

/// `wv_cell`, called.
#[inline(never)]
pub(super) unsafe fn i0cce4107629710c7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: i64;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v203: R<2>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: i64;
	let mut v242: bool;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v288: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v306: R<4>;
	let mut v313: R<2>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v302: R<2>;
	let mut v304: R<4>;
	'b5: {
		v2 = k;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = (l64(a1)[first(&v2) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v2, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v44 = ceq_r(a5, splat(0u32 as u32));
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v45);
			v47 = any(&v46);
			if v47 {
				v54 = ceq_r(a3, splat(6u32 as u32));
				v55 = and_r(v46, v54);
				v56 = add64(a1, splat64(16u64 as u64));
				v57 = lda_u64(v56, v55);
				v58 = ceq_r(a5, splat(1u32 as u32));
				v59 = v58;
				v60 = bic_r(v55, v59);
				v64 = lda_u32(add64(v57, cat_w(bsl_r(v60, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
				v66 = bsl_w(v55, cat_w(v64, R([vdupq_n_u32(0); 2])), a2);
				v67 = orr_r(v45, v55);
				v68 = bic_r(v46, v67);
				v69 = any(&v68);
				if v69 {
					'b10: {
						v72 = cle_r(a3, splat(1u32 as u32));
						v73 = ceq_r(a5, splat(2u32 as u32));
						v75 = and_r(v72, v73);
						v76 = and_r(v68, v75);
						v77 = any(&v76);
						if v77 {
							v81 = lda_u64(add64(a1, splat64(24u64 as u64)), v76);
							v82 = add64(a1, splat64(8u64 as u64));
							v83 = lda_u64(v82, v76);
							v84 = add64(a1, splat64(40u64 as u64));
							v85 = lda_u64(v82, v76);
							v86 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v76, v83, v84, v85, a4);
							v91 = lda_u32(add64(v81, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v86)), R([vdupq_n_u32(0); 2]))), v76);
							v97 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v91, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 2]))), v76);
							v99 = bsl_w(v76, cat_w(v97, R([vdupq_n_u32(0); 2])), v66);
							v100 = orr_r(v67, v76);
							(v103, v104) = (v100, v99);
							break 'b10;
						} else {
							(v103, v104) = (v67, v66);
							break 'b10;
						}
					}
					v105 = bic_r(v68, v103);
					v106 = any(&v105);
					if v106 {
						'b15: {
							v108 = ceq_r(a3, splat(0u32 as u32));
							v109 = ceq_r(a5, splat(3u32 as u32));
							v111 = and_r(v108, v109);
							v112 = and_r(v105, v111);
							v113 = any(&v112);
							if v113 {
								v116 = add64(a1, splat64(8u64 as u64));
								v117 = lda_u64(v116, v112);
								v118 = add64(a1, splat64(40u64 as u64));
								v119 = lda_u64(v116, v112);
								v120 = i0f7db3c83871c0a9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v112, v117, v118, v119, a4);
								v122 = bsl_w(v112, cat_w(v120, R([vdupq_n_u32(0); 2])), v104);
								v123 = orr_r(v103, v112);
								(v126, v127) = (v123, v122);
								break 'b15;
							} else {
								(v126, v127) = (v103, v104);
								break 'b15;
							}
						}
						v128 = bic_r(v105, v126);
						v129 = any(&v128);
						if v129 {
							'b20: {
								v133 = and_r(v108, ceq_r(a5, splat(4u32 as u32)));
								v134 = and_r(v128, v133);
								v135 = any(&v134);
								if v135 {
									v138 = add64(a1, splat64(8u64 as u64));
									v139 = lda_u64(v138, v134);
									v140 = add64(a1, splat64(40u64 as u64));
									v141 = lda_u64(v138, v134);
									v142 = i544144cf62d5d04b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v134, v139, v140, v141, a4);
									v144 = bsl_w(v134, cat_w(v142, R([vdupq_n_u32(0); 2])), v127);
									v145 = orr_r(v126, v134);
									(v148, v149) = (v145, v144);
									break 'b20;
								} else {
									(v148, v149) = (v126, v127);
									break 'b20;
								}
							}
							v150 = bic_r(v128, v148);
							v151 = any(&v150);
							if v151 {
								'b25: {
									v153 = ceq_r(a3, splat(2u32 as u32));
									v154 = ceq_r(a3, splat(3u32 as u32));
									v157 = and_r(orr_r(v153, v154), v58);
									v158 = and_r(v150, v157);
									v159 = any(&v158);
									if v159 {
										v162 = add64(a1, splat64(8u64 as u64));
										v163 = lda_u64(v162, v158);
										v164 = add64(a1, splat64(40u64 as u64));
										v165 = lda_u64(v162, v158);
										v166 = i83ace2ecefbcbc5b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v158, v163, v164, v165, a4);
										v168 = ceq_r(v166, splat(4294967295u32 as u32));
										v169 = bic_r(v158, v168);
										v170 = bsl_r(v169, v166, splat(4294967295u32 as u32));
										v172 = ceq_r(v170, splat(4294967295u32 as u32));
										v173 = bic_r(v158, v172);
										v174 = ((-1i64 as i32) as i64);
										v177 = bsl_w(v158, bsl_w(v173, cat_w(v170, R([vdupq_n_u32(0); 2])), splat64(v174 as u64)), v149);
										v178 = orr_r(v148, v158);
										(v181, v182) = (v178, v177);
										break 'b25;
									} else {
										(v181, v182) = (v148, v149);
										break 'b25;
									}
								}
								v183 = bic_r(v150, v181);
								v184 = any(&v183);
								if v184 {
									'b30: {
										v187 = and_r(v153, v73);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											v193 = lda_u64(add64(a1, splat64(24u64 as u64)), v188);
											v194 = add64(a1, splat64(8u64 as u64));
											v195 = lda_u64(v194, v188);
											v196 = add64(a1, splat64(40u64 as u64));
											v197 = lda_u64(v194, v188);
											v198 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v188, v195, v196, v197, a4);
											v203 = lda_u32(add64(v193, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v198)), R([vdupq_n_u32(0); 2]))), v188);
											v212 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v203, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 2]))), v188);
											v214 = bsl_w(v188, cat_w(v212, R([vdupq_n_u32(0); 2])), v182);
											v215 = orr_r(v181, v188);
											(v218, v219) = (v215, v214);
											break 'b30;
										} else {
											(v218, v219) = (v181, v182);
											break 'b30;
										}
									}
									v220 = bic_r(v183, v218);
									v221 = any(&v220);
									if v221 {
										'b37: {
											v224 = and_r(v154, v109);
											v225 = and_r(v220, v224);
											v226 = any(&v225);
											if v226 {
												'b38: {
													v229 = add64(a1, splat64(8u64 as u64));
													v230 = lda_u64(v229, v225);
													v231 = add64(a1, splat64(40u64 as u64));
													v232 = lda_u64(v229, v225);
													v233 = i83ace2ecefbcbc5b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v225, v230, v231, v232, a4);
													v235 = ceq_r(v233, splat(4294967295u32 as u32));
													v236 = bic_r(v225, v235);
													v237 = bsl_r(v236, v233, splat(4294967295u32 as u32));
													v239 = ceq_r(v237, splat(4294967295u32 as u32));
													v240 = bic_r(v225, v239);
													v241 = ((-1i64 as i32) as i64);
													v242 = any(&v240);
													if v242 {
														v250 = iee115621f49d14c5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v240, a1, v237, a4);
														v251 = bsl_w(v240, v250, splat64(v241 as u64));
														v254 = v251;
														break 'b38;
													} else {
														v254 = splat64(v241 as u64);
														break 'b38;
													}
												}
												v255 = bsl_w(v225, v254, v219);
												v256 = orr_r(v218, v225);
												(v245, v246) = (v256, v255);
												break 'b37;
											} else {
												(v245, v246) = (v218, v219);
												break 'b37;
											}
										}
										v247 = bic_r(v220, v245);
										v248 = any(&v247);
										if v248 {
											'b43: {
												v260 = and_r(ceq_r(a3, splat(4u32 as u32)), v73);
												v261 = and_r(v247, v260);
												v262 = any(&v261);
												if v262 {
													v265 = lda_u64(v56, v261);
													v270 = lda_u32(add64(v265, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v261);
													v272 = bsl_w(v261, cat_w(v270, R([vdupq_n_u32(0); 2])), v246);
													v273 = orr_r(v245, v261);
													(v276, v277) = (v273, v272);
													break 'b43;
												} else {
													(v276, v277) = (v245, v246);
													break 'b43;
												}
											}
											v278 = bic_r(v247, v276);
											v279 = any(&v278);
											if v279 {
												'b50: {
													v283 = and_r(ceq_r(a3, splat(5u32 as u32)), v73);
													v284 = and_r(v278, v283);
													v285 = any(&v284);
													if v285 {
														v288 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words2(iota(0)); stj_u64(v284, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v290 = i44de85c785b2ca6c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v284, a1, a4, v288);
														v291 = v290;
														v292 = and_r(v284, v291);
														v293 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v294 = bsl_w(v292, v293, v277);
														v295 = orr_r(v276, v292);
														v296 = bic_r(v284, v295);
														v297 = any(&v296);
														if v297 {
															v306 = lda_u64(v56, v296);
															v313 = lda_u32(add64(v306, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v296);
															v315 = bsl_w(v296, cat_w(v313, R([vdupq_n_u32(0); 2])), v294);
															v316 = orr_r(v295, v296);
															(v300, v301) = (v316, v315);
															break 'b50;
														} else {
															(v300, v301) = (v295, v294);
															break 'b50;
														}
													} else {
														(v300, v301) = (v276, v277);
														break 'b50;
													}
												}
												v302 = bic_r(v278, v300);
												v304 = bsl_w(v302, cat_w(a4, R([vdupq_n_u32(0); 2])), v301);
												v51 = v304;
												break 'b5;
											} else {
												v51 = v277;
												break 'b5;
											}
										} else {
											v51 = v246;
											break 'b5;
										}
									} else {
										v51 = v219;
										break 'b5;
									}
								} else {
									v51 = v182;
									break 'b5;
								}
							} else {
								v51 = v149;
								break 'b5;
							}
						} else {
							v51 = v127;
							break 'b5;
						}
					} else {
						v51 = v104;
						break 'b5;
					}
				} else {
					v51 = v66;
					break 'b5;
				}
			} else {
				v51 = a2;
				break 'b5;
			}
		} else {
			v49 = i402d8527f8962759(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v32, v36, a2, a3, a4, a5);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `delta_begin_runs`, called.
pub(super) unsafe fn i0cd2b90c09356527(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v25: R<2>;
	let mut v40: u32;
	let mut v42: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u64;
	let mut v60: bool;
	let mut v81: u64;
	let mut v87: u8;
	let mut v92: u64;
	let mut v97: u32;
	let mut v93: bool;
	let mut v98: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: bool;
	let mut v148: bool;
	let mut v151: bool;
	let mut v155: u64;
	let mut v159: u64;
	let mut v169: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v143: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v215: u32;
	let mut v211: u64;
	v25 = k;
	v40 = ibee556e29fe15b8d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, a1);
	v42 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v40);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v52 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v54, v55) = (0u32, v52);
	'l1: loop {
		'b4: {
			v59 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v54)) as u64)));
			v60 = (v54 < v42);
			if v60 {
				v81 = v55;
				break 'b4;
			} else {
				v81 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v59 as u64)) as *mut u64).write_unaligned(v81);
			if v60 {
				'b10: {
					v87 = (((a0.wrapping_add(((376u32.wrapping_add(v54) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v87 as u32)) == 1u32)) {
						v97 = 8u32;
						break 'b10;
					} else {
						v97 = 4u32;
						break 'b10;
					}
				}
				v98 = (v97 as u64);
				v104 = v55.wrapping_add(v98.wrapping_mul(((v40 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v92 = v104;
				break 'b9;
			} else {
				v92 = v55;
				break 'b9;
			}
		}
		'b15: {
			v93 = any(&v25);
			if v93 {
				v106 = v54.wrapping_add(1u32);
				if v93 {
					if ((v106 < 16u32)) {
						(v54, v55) = (v106, v92);
						continue 'l1;
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		}
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v92);
			v64 = (v40 as u64);
			v65 = 4u64.wrapping_mul(v64);
			v69 = v92.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v69);
			v75 = v69.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v76 = 2u64.wrapping_mul(v64);
			if ((16u64 < v76)) {
				v114 = 16u64;
				'l20: loop {
					v115 = v114.wrapping_mul(2u64);
					if v93 {
						if ((v115 < v76)) {
							v114 = v115;
							continue 'l20;
						} else {
							v117 = v115;
							break 'b21;
						}
					} else {
						v117 = v115;
						break 'b21;
					}
				}
			} else {
				v117 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v75);
		v120 = 4u64.wrapping_mul(v117);
		v124 = v75.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v124);
		v130 = v124.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v139, v140) = (0u32, v130);
		'l24: loop {
			'b29: {
				v141 = (v139 < v42);
				if v141 {
					v148 = i9905581bb15b74c9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v139);
					v151 = v148;
					break 'b29;
				} else {
					v151 = v141;
					break 'b29;
				}
			}
			'b32: {
				v155 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v139)) as u64)));
				if v151 {
					v159 = v140;
					break 'b32;
				} else {
					v159 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v155 as u64)) as *mut u64).write_unaligned(v159);
				if v151 {
					v169 = v140.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v172 = v169;
					break 'b35;
				} else {
					v172 = v140;
					break 'b35;
				}
			}
			'b40: {
				if v93 {
					v174 = v139.wrapping_add(1u32);
					if v93 {
						if ((v174 < 16u32)) {
							(v139, v140) = (v174, v172);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v143 = a0.wrapping_add(632u64);
			(((v143 as u64)) as *mut u32).write_unaligned(((v117.wrapping_sub(1u64) as u32)));
			v182 = 0u32;
			'l43: loop {
				'b48: {
					v184 = 776u32.wrapping_add(16u32.wrapping_mul(v182));
					(((a0.wrapping_add(((v184 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v184.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v93 {
						v215 = v182.wrapping_add(1u32);
						if v93 {
							if ((v215 < 16u32)) {
								v182 = v215;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1032u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1036u64) as u64)) as *mut u32).write_unaligned(0u32);
				v211 = a0.wrapping_add(320u64);
				(((v211 as u64)) as *mut u64).write_unaligned(v172.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `phase_encplan`, called.
pub(super) unsafe fn i0cd722ef5ee3a6a4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v251: R<2>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v248: u32;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v212: R<2>;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: bool;
	let mut v308: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: bool;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v312: u32;
	let mut v323: u64;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u64;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v372: u64;
	let mut v375: i64;
	let mut v377: i64;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v233: u32;
	let mut v385: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v738: R<2>;
	let mut v739: u32;
	let mut v740: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v316: u32;
	let mut v388: R<4>;
	let mut v392: bool;
	let mut v445: bool;
	let mut v728: u32;
	let mut v742: u32;
	let mut v743: u32;
	let mut v744: u64;
	let mut v746: u64;
	let mut v747: u32;
	let mut v748: u32;
	let mut v751: u32;
	let mut v752: u64;
	let mut v754: u64;
	let mut v756: u64;
	let mut v758: u64;
	let mut v760: u64;
	let mut v762: u64;
	let mut v764: u64;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: bool;
	let mut v225: u32;
	let mut v317: bool;
	let mut v395: u64;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u32;
	let mut v417: u32;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u64;
	let mut v426: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u32;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v779: R<2>;
	let mut v783: R<2>;
	let mut v781: bool;
	let mut v320: R<2>;
	let mut v455: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v784: R<2>;
	let mut v785: bool;
	let mut v787: u32;
	let mut v789: u32;
	let mut v802: u64;
	let mut v804: bool;
	let mut v456: u64;
	let mut v457: bool;
	let mut v716: u32;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v723: R<2>;
	let mut v843: u32;
	let mut v808: R<2>;
	let mut v459: bool;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v811: u32;
	let mut v813: u32;
	let mut v815: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v818: u32;
	let mut v834: u64;
	let mut v836: bool;
	let mut v840: R<2>;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v579: u32;
	let mut v580: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v604: u64;
	let mut v607: R<4>;
	let mut v608: R<2>;
	let mut v610: u32;
	let mut v611: u32;
	let mut v618: u32;
	let mut v628: u64;
	let mut v631: u64;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: u32;
	let mut v641: u32;
	let mut v648: u32;
	let mut v658: u64;
	let mut v660: R<4>;
	let mut v663: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v666: bool;
	let mut v667: u64;
	let mut v668: u64;
	let mut v500: u64;
	let mut v502: u32;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v674: u32;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v680: u32;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v687: u32;
	let mut v688: R<2>;
	let mut v542: u64;
	let mut v543: u32;
	let mut v535: u64;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v510: u32;
	let mut v511: u64;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<4>;
	let mut v540: R<2>;
	let mut v570: u32;
	let mut v513: u32;
	let mut v514: u32;
	let mut v520: u32;
	let mut v521: u64;
	let mut v529: u64;
	let mut v532: u32;
	let mut v557: u64;
	let mut v550: u64;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u64;
	let mut v555: u64;
	let mut v559: u64;
	let mut v561: u32;
	let mut v564: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (cx.fp as u64).wrapping_add(12800);
						i94baae38fb9203f7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, v51, v76, v86);
						v89 = (cx.fp as u64).wrapping_add(49664);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (cx.fp as u64).wrapping_add(44544);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (cx.fp as u64).wrapping_add(44592);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						if62dce9f0828711c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (cx.fp as u64).wrapping_add(44544);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (cx.fp as u64).wrapping_add(44584);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (cx.fp as u64).wrapping_add(44640);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (cx.fp as u64).wrapping_add(47104);
								i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v9, v52, v188);
								v191 = (cx.fp as u64).wrapping_add(55808);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (cx.fp as u64).wrapping_add(52224);
								core::ptr::copy((v189 as u64) as *const u8, (v193 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(55040);
								i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v193, 4294967295u32, v195);
								v197 = (cx.fp as u64).wrapping_add(62976);
								i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v195);
								v199 = (cx.fp as u64).wrapping_add(79872);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (cx.fp as u64).wrapping_add(65024);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(45056);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(50176);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v205 as u64) as *const u8, (v207 as u64) as *mut u8, 64);
								v209 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a1, v51, v176, v207, 0u32, v154, 0u32, v173, a2);
								if ((!v209)) {
									v218 = orr_r(v174, v9);
									v221 = v218;
									break 'b52;
								} else {
									v221 = v174;
									break 'b52;
								}
							}
							v222 = bic_r(v9, v221);
							v223 = any(&v222);
							if v223 {
								v225 = v173.wrapping_add(1u32);
								if v223 {
									if ((v225 < v62)) {
										(v173, v174) = (v225, v221);
										continue 'l32;
									} else {
										v212 = v221;
										break 'b33;
									}
								} else {
									v212 = v221;
									break 'b33;
								}
							} else {
								v212 = v221;
								break 'b33;
							}
						}
					} else {
						v212 = v155;
						break 'b33;
					}
				}
				v213 = bic_r(v9, v212);
				v214 = any(&v213);
				if v214 {
					v233 = v154.wrapping_add(1u32);
					if v214 {
						if ((v233 < v60)) {
							(v154, v155) = (v233, v212);
							continue 'l17;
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
	} else {
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v241, v242, v243, v244, v245, v246) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v248 = v141.wrapping_add(v242.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v264 = v56.wrapping_add(v242);
								v265 = (cx.fp as u64).wrapping_add(13824);
								v266 = (cx.fp as u64).wrapping_add(44544);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v268 = (cx.fp as u64).wrapping_add(44584);
								v269 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v270 = (cx.fp as u64).wrapping_add(44640);
								v271 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v277 = v269.wrapping_add(v242.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v278 = (cx.fp as u64).wrapping_add(17920);
								i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v277);
								v280 = (cx.fp as u64).wrapping_add(48128);
								if any(&v241) { core::ptr::copy((v280 as u64) as *const u8, (v278 as u64) as *mut u8, 88); }
								v282 = v60.wrapping_add(v264);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v284 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v285 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v295 = (((base_on(&v241, (v52.wrapping_add(((v284.wrapping_add(v282.wrapping_mul(v285).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v296 = (cx.fp as u64).wrapping_add(15872);
								ic5a12c10bf3b120c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v278, v295);
								v298 = (cx.fp as u64).wrapping_add(59904);
								if any(&v241) { core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 64); }
								if any(&v241) { core::ptr::copy((v296 as u64) as *const u8, (v265 as u64) as *mut u8, 64); }
								v302 = (((base_on(&v241, (v296.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v303 = bsl_r(v241, splat(v302 as u32), v243);
								v304 = v248.wrapping_add(8u32);
								v305 = v302;
								v306 = (v305 == 5u32);
								if v306 {
									v312 = 2u32;
									break 'b46;
								} else {
									v312 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v306 {
									v316 = v264;
									break 'b67;
								} else {
									v316 = 0u32;
									break 'b67;
								}
							}
							v317 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a1, v51, v304, v265, v312, v242, v316, 0u32, a2);
							if ((!v317)) {
								v320 = orr_r(v244, v241);
								(v257, v258, v259, v260) = (v320, v303, v245, v246);
								break 'b49;
							} else {
								(v257, v258, v259, v260) = (v244, v303, v245, v246);
								break 'b49;
							}
						} else {
							v308 = any(&v241);
							if v308 {
								'b59: {
									v323 = (cx.fp as u64).wrapping_add(13568);
									v324 = (cx.fp as u64).wrapping_add(44544);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v326 = (cx.fp as u64).wrapping_add(44584);
									v327 = (((v326 as u64)) as *const u32).read_unaligned();
									v328 = (cx.fp as u64).wrapping_add(44640);
									v329 = (((v328 as u64)) as *const u32).read_unaligned();
									v335 = v327.wrapping_add(v242.wrapping_mul(v329).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v336 = (cx.fp as u64).wrapping_add(47104);
									i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v241, v52, v335);
									v338 = (cx.fp as u64).wrapping_add(55808);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v340 = (cx.fp as u64).wrapping_add(52224);
									core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
									v342 = (cx.fp as u64).wrapping_add(55040);
									i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v340, 4294967295u32, v342);
									v344 = (cx.fp as u64).wrapping_add(62976);
									i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v342);
									v346 = (cx.fp as u64).wrapping_add(79872);
									core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v348 = (cx.fp as u64).wrapping_add(65024);
									core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (cx.fp as u64).wrapping_add(45056);
									core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (cx.fp as u64).wrapping_add(50176);
									core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									v354 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v352 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
									core::ptr::copy((v354 as u64) as *const u8, (v323 as u64) as *mut u8, 64);
									v357 = (cx.fp as u64).wrapping_add(17664);
									core::ptr::copy((v323 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
									v359 = (cx.fp as u64).wrapping_add(19712);
									core::ptr::copy((v323 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v362 = (((v326 as u64)) as *const u32).read_unaligned();
									v363 = (((v328 as u64)) as *const u32).read_unaligned();
									v369 = v362.wrapping_add(v242.wrapping_mul(v363).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v370 = (cx.fp as u64).wrapping_add(25600);
									i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v369);
									v372 = (cx.fp as u64).wrapping_add(48128);
									core::ptr::copy((v372 as u64) as *const u8, (v370 as u64) as *mut u8, 88);
									v375 = (((v370.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v377 = (((v370.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v378 = bsl_w(v241, splat64(v375 as u64), v245);
									v379 = bsl_w(v241, splat64(v377 as u64), v246);
									v380 = if5e030ff0364c3df(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v50, v60, v242);
									if ((v64 > 16u32)) {
										v385 = (words2(ge64s(v379, v378))[first(&v241) & 7] != 0);
										if v385 {
											v388 = v379;
											v392 = (words2(ge64(sub64(v388, v378), splat64(262144u64 as u64)))[first(&v241) & 7] != 0);
											if v392 {
												'b91: {
													v395 = (cx.fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v395 as u64) as *mut u8, 0, 12);
													(((v395 as u64)) as *mut u32).write_unaligned(1u32);
													v398 = (cx.fp as u64).wrapping_add(29188);
													(((v398 as u64)) as *mut u32).write_unaligned(3u32);
													v400 = (cx.fp as u64).wrapping_add(29192);
													(((v400 as u64)) as *mut u32).write_unaligned(4u32);
													v402 = (cx.fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v402 as u64) as *mut u8, 0, 12);
													(((v402 as u64)) as *mut u32).write_unaligned(3u32);
													v405 = (cx.fp as u64).wrapping_add(29700);
													(((v405 as u64)) as *mut u32).write_unaligned(4u32);
													v407 = (cx.fp as u64).wrapping_add(29704);
													(((v407 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v410 = (((v326 as u64)) as *const u32).read_unaligned();
													v411 = (((v328 as u64)) as *const u32).read_unaligned();
													v417 = v410.wrapping_add(v242.wrapping_mul(v411).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v418 = (cx.fp as u64).wrapping_add(32512);
													id70099d58a265b5e(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, 0u32, v64, v417);
													v420 = (cx.fp as u64).wrapping_add(67584);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
													v422 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
													v424 = (cx.fp as u64).wrapping_add(47360);
													i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v422, 4294967295u32, v424);
													v426 = (cx.fp as u64).wrapping_add(55296);
													i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v424);
													v428 = (cx.fp as u64).wrapping_add(72192);
													core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
													v430 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
													v432 = (cx.fp as u64).wrapping_add(30464);
													core::ptr::copy((v430 as u64) as *const u8, (v432 as u64) as *mut u8, 64);
													v434 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v432 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
													v436 = (((v434 as u64)) as *const u32).read_unaligned();
													if ((v436 == 0u32)) {
														v455 = 0u64;
														break 'b91;
													} else {
														v448 = (cx.fp as u64).wrapping_add(44592);
														v449 = (((v448 as u64)) as *const u64).read_unaligned();
														v450 = (cx.fp as u64).wrapping_add(44600);
														v451 = (((v450 as u64)) as *const u64).read_unaligned();
														v453 = 8u64.wrapping_mul(v449.wrapping_add(v451));
														v455 = v453;
														break 'b91;
													}
												}
												'b105: {
													v456 = v455.wrapping_add(128u64);
													v457 = (v380 != 0u32);
													if v457 {
														v459 = i306197e10c684c37(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, v64);
														v460 = bsl_r(v241, splat(if v459 { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
														v463 = v460;
														break 'b105;
													} else {
														v463 = splat(if v457 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v308 {
														(v465, v466, v467, v468) = (v241, 0u32, splat64(v456 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v469 = (v466 > 0u32);
																if v469 {
																	v478 = bsl_r(v465, splat(if ((v380 == 0u32)) { u32::MAX } else { 0 }), splat(if v469 { u32::MAX } else { 0 }));
																	v481 = v478;
																	break 'b118;
																} else {
																	v481 = splat(if v469 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v482 = v481;
																v483 = bic_r(v465, v482);
																v484 = (v466 == 1u32);
																if v484 {
																	v487 = bsl_r(v483, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 }), splat(if v484 { u32::MAX } else { 0 }));
																	v490 = v487;
																	break 'b125;
																} else {
																	v490 = splat(if v484 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v493 = orr_r(v481, and_r(v490, v463));
																v494 = and_r(v465, v493);
																v495 = bic_r(v465, v494);
																v496 = bic_r(v495, v244);
																v497 = any(&v496);
																if v497 {
																	'b136: {
																		v500 = ((v466 as u64)).wrapping_mul(4u64);
																		v502 = (((v395.wrapping_add(v500) as u64)) as *const u32).read_unaligned();
																		if v497 {
																			v542 = v402.wrapping_add(v500);
																			v543 = (((v542 as u64)) as *const u32).read_unaligned();
																			if ((v502 < v543)) {
																				(v510, v511) = (v502, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																						v513 = (((v326 as u64)) as *const u32).read_unaligned();
																						v514 = (((v328 as u64)) as *const u32).read_unaligned();
																						v520 = v513.wrapping_add(v242.wrapping_mul(v514).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v510).wrapping_mul(128u32));
																						v521 = (cx.fp as u64).wrapping_add(38400);
																						id70099d58a265b5e(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v496, a0, v242, v510, v64, v520);
																						core::ptr::copy((v420 as u64) as *const u8, (v521 as u64) as *mut u8, 88);
																						core::ptr::copy((v521 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
																						i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v422, 4294967295u32, v424);
																						i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v424);
																						core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
																						core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
																						v529 = (cx.fp as u64).wrapping_add(36352);
																						core::ptr::copy((v430 as u64) as *const u8, (v529 as u64) as *mut u8, 64);
																						core::ptr::copy((v529 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
																						v532 = (((v434 as u64)) as *const u32).read_unaligned();
																						if ((v532 == 0u32)) {
																							v557 = 0u64;
																							break 'b146;
																						} else {
																							v550 = (cx.fp as u64).wrapping_add(44592);
																							v551 = (((v550 as u64)) as *const u64).read_unaligned();
																							v552 = (cx.fp as u64).wrapping_add(44600);
																							v553 = (((v552 as u64)) as *const u64).read_unaligned();
																							v555 = 8u64.wrapping_mul(v551.wrapping_add(v553));
																							v557 = v555;
																							break 'b146;
																						}
																					}
																					v559 = v511.wrapping_add(v557.wrapping_add(128u64));
																					if v497 {
																						v561 = v510.wrapping_add(1u32);
																						if v497 {
																							v564 = (((v542 as u64)) as *const u32).read_unaligned();
																							if ((v561 < v564)) {
																								(v510, v511) = (v561, v559);
																								continue 'l139;
																							} else {
																								v535 = v559;
																								break 'b136;
																							}
																						} else {
																							v535 = v559;
																							break 'b136;
																						}
																					} else {
																						v535 = v559;
																						break 'b136;
																					}
																				}
																			} else {
																				v535 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v535 = 0u64;
																			break 'b136;
																		}
																	}
																	v537 = lt64(splat64(v535 as u64), v467);
																	v538 = and_r(v496, v537);
																	v539 = bsl_w(v538, splat64(v535 as u64), v467);
																	v540 = bsl_r(v538, splat(v466 as u32), v468);
																	(v505, v506) = (v539, v540);
																	break 'b133;
																} else {
																	(v505, v506) = (v467, v468);
																	break 'b133;
																}
															}
															v507 = bic_r(v465, v244);
															v508 = any(&v507);
															if v508 {
																v570 = v466.wrapping_add(1u32);
																if v508 {
																	if ((v570 < 3u32)) {
																		(v465, v466, v467, v468) = (v507, v570, v505, v506);
																		continue 'l112;
																	} else {
																		v471 = v506;
																		break 'b113;
																	}
																} else {
																	v471 = v506;
																	break 'b113;
																}
															} else {
																v471 = v506;
																break 'b113;
															}
														}
													} else {
														v471 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v472 = bic_r(v241, v244);
												v473 = any(&v472);
												if v473 {
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v579 = (((v326 as u64)) as *const u32).read_unaligned();
													v580 = (((v328 as u64)) as *const u32).read_unaligned();
													v590 = (((v52.wrapping_add(((v579.wrapping_add(v242.wrapping_mul(v580).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v591 = (v590 != 0u32);
													v592 = clt_r(v471, splat(3u32 as u32));
													v593 = ceq_r(v471, splat(1u32 as u32));
													v599 = and_r(v592, ceq_r(and_r(and_r(v593, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 })), splat(if v591 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v600 = and_r(v472, v599);
													v601 = any(&v600);
													if v601 {
														'b126: {
															v604 = (cx.fp as u64).wrapping_add(35840);
															v607 = add64(splat64(v395 as u64), mul64(cat_w(v471, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v608 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
															v610 = (((v326 as u64)) as *const u32).read_unaligned();
															v611 = (((v328 as u64)) as *const u32).read_unaligned();
															v618 = (words2(add_r(splat(v610 as u32), mul_r(add_r(splat(v242.wrapping_mul(v611).wrapping_add(0u32).wrapping_mul(6u32) as u32), v608), splat(128u32 as u32))))[first(&v600) & 7] as u32);
															i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v600, v52, v618);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
															i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v340, 4294967295u32, v342);
															i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v342);
															core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
															core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v628 = (cx.fp as u64).wrapping_add(37888);
															core::ptr::copy((v352 as u64) as *const u8, (v628 as u64) as *mut u8, 64);
															core::ptr::copy((v628 as u64) as *const u8, (v604 as u64) as *mut u8, 64);
															v631 = (cx.fp as u64).wrapping_add(39936);
															v632 = v593;
															v633 = bic_r(v600, v632);
															v634 = any(&v633);
															if v634 {
																v637 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v633, v471), 4);
																v638 = add_r(v637, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																v640 = (((v326 as u64)) as *const u32).read_unaligned();
																v641 = (((v328 as u64)) as *const u32).read_unaligned();
																v648 = (words2(add_r(splat(v640 as u32), mul_r(add_r(splat(v242.wrapping_mul(v641).wrapping_add(0u32).wrapping_mul(6u32) as u32), v638), splat(128u32 as u32))))[first(&v633) & 7] as u32);
																i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v633, v52, v648);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
																i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v340, 4294967295u32, v342);
																i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v342);
																core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
																core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
																v658 = (cx.fp as u64).wrapping_add(41984);
																core::ptr::copy((v352 as u64) as *const u8, (v658 as u64) as *mut u8, 64);
																v660 = bsl_w(v633, splat64(v658 as u64), splat64(v604 as u64));
																v663 = v660;
																break 'b126;
															} else {
																v663 = splat64(v604 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v663); core::ptr::copy(f[first(&v600) & 7] as *const u8, (v631 as u64) as *mut u8, 64); }
														v666 = (words2(cne_r(v471, splat(1u32 as u32)))[first(&v600) & 7] != 0);
														v667 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v604, v631, v666);
														v668 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v323, v323, false);
														if ((v667 < v668)) {
															core::ptr::copy((v604 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
															core::ptr::copy((v631 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															v674 = (words2(bsl_r(v633, splat(18u32 as u32), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v675 = bsl_r(v600, splat(v674 as u32), splat(0u32 as u32));
															v677 = ceq_r(v471, splat(0u32 as u32));
															v678 = bic_r(v600, v677);
															v680 = (words2(bsl_r(v678, splat(1u32 as u32), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v681 = bsl_r(v600, splat(v680 as u32), splat(0u32 as u32));
															v682 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															v683 = bsl_r(v600, v682, splat(0u32 as u32));
															v684 = ld_u32(base_on(&v633, 0u64.wrapping_add((v395 as u64))), ix_on(v633, v471), 4);
															v687 = (words2(bsl_r(v633, add_r(v684, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v688 = bsl_r(v600, splat(v687 as u32), splat(0u32 as u32));
															(v440, v441, v442, v443, v444) = (v472, v675, v681, v683, v688);
															break 'b59;
														} else {
															(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v445 = any(&v440);
								if v445 {
									(((a1.wrapping_add(((v248.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v441)[last(&v440)] as u32));
									(((a1.wrapping_add(((v248.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v442)[last(&v440)] as u32));
									v699 = v248.wrapping_add(8u32);
									v700 = (words2(v443)[first(&v440) & 7] as u32);
									v701 = id4e951c240a13688(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v440, a1, v51, v699, v357, 0u32, v242, v700, 0u32, a2);
									v703 = ceq_r(v701, R([vdupq_n_u32(0); 2]));
									v704 = and_r(v440, v703);
									v705 = orr_r(v244, v704);
									v706 = bic_r(v440, v705);
									v707 = any(&v706);
									if v707 {
										'b100: {
											v710 = cne_r(v441, splat(0u32 as u32));
											v711 = v710;
											v712 = and_r(v706, v711);
											v713 = any(&v712);
											if v713 {
												v716 = v248.wrapping_add(72u32);
												v717 = (words2(v444)[first(&v712) & 7] as u32);
												v718 = id4e951c240a13688(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v712, a1, v51, v716, v359, 0u32, v242, v717, 0u32, a2);
												v720 = bsl_r(v712, ceq_r(v718, R([vdupq_n_u32(0); 2])), v710);
												v723 = v720;
												break 'b100;
											} else {
												v723 = v710;
												break 'b100;
											}
										}
										v724 = v723;
										v725 = and_r(v706, v724);
										v726 = orr_r(v705, v725);
										(v257, v258, v259, v260) = (v726, v243, v378, v379);
										break 'b49;
									} else {
										(v257, v258, v259, v260) = (v705, v243, v378, v379);
										break 'b49;
									}
								} else {
									(v257, v258, v259, v260) = (v244, v243, v378, v379);
									break 'b49;
								}
							} else {
								(v257, v258, v259, v260) = (v244, v243, v245, v246);
								break 'b49;
							}
						}
					}
					v261 = bic_r(v241, v257);
					v262 = any(&v261);
					if v262 {
						v728 = v242.wrapping_add(1u32);
						if v262 {
							if ((v728 < v60)) {
								(v241, v242, v243, v244, v245, v246) = (v261, v728, v258, v257, v259, v260);
								continue 'l18;
							} else {
								v251 = v257;
								break 'b19;
							}
						} else {
							v251 = v257;
							break 'b19;
						}
					} else {
						v251 = v257;
						break 'b19;
					}
				}
			} else {
				v251 = v18;
				break 'b19;
			}
		}
		v252 = bic_r(v9, v251);
		v253 = any(&v252);
		if v253 {
			if v253 {
				if v74 {
					(v738, v739, v740) = (v252, 0u32, v251);
					'l62: loop {
						'b86: {
							v742 = v151.wrapping_add(v739.wrapping_mul(200u32));
							v743 = v742.wrapping_add(8u32);
							v744 = (cx.fp as u64).wrapping_add(44544);
							if any(&v738) { core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104); }
							v746 = (cx.fp as u64).wrapping_add(44592);
							v747 = (((base_on(&v738, (v746 as u64)) as u64)) as *const u32).read_unaligned();
							v748 = 2u32.wrapping_mul(v739);
							v751 = v747.wrapping_add(v748.wrapping_add(0u32).wrapping_mul(128u32));
							v752 = (cx.fp as u64).wrapping_add(47104);
							i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v751);
							v754 = (cx.fp as u64).wrapping_add(55808);
							if any(&v738) { core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88); }
							v756 = (cx.fp as u64).wrapping_add(52224);
							if any(&v738) { core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88); }
							v758 = (cx.fp as u64).wrapping_add(55040);
							i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
							v760 = (cx.fp as u64).wrapping_add(62976);
							i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
							v762 = (cx.fp as u64).wrapping_add(79872);
							if any(&v738) { core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64); }
							v764 = (cx.fp as u64).wrapping_add(65024);
							if any(&v738) { core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64); }
							v766 = (cx.fp as u64).wrapping_add(45056);
							if any(&v738) { core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64); }
							v768 = (cx.fp as u64).wrapping_add(50176);
							if any(&v738) { core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64); }
							v770 = (cx.fp as u64).wrapping_add(13568);
							if any(&v738) { core::ptr::copy((v768 as u64) as *const u8, (v770 as u64) as *mut u8, 64); }
							v772 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v743, v770, 1u32, v739, 0u32, 0u32, a2);
							if ((!v772)) {
								v779 = orr_r(v740, v738);
								v783 = v779;
								break 'b86;
							} else {
								v781 = any(&v738);
								if v781 {
									v787 = v742.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
									v789 = (((v746 as u64)) as *const u32).read_unaligned();
									i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v789.wrapping_add(v748.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
									core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
									i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
									i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
									core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
									core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
									core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
									core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
									v802 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v768 as u64) as *const u8, (v802 as u64) as *mut u8, 64);
									v804 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v787, v802, 1u32, v739, 1u32, 0u32, a2);
									if ((!v804)) {
										v808 = orr_r(v740, v738);
										v783 = v808;
										break 'b86;
									} else {
										if v781 {
											v811 = v742.wrapping_add(136u32);
											v813 = v60.wrapping_add(v66).wrapping_add(v739);
											core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
											v815 = (cx.fp as u64).wrapping_add(44584);
											v816 = (((v815 as u64)) as *const u32).read_unaligned();
											v817 = (cx.fp as u64).wrapping_add(44640);
											v818 = (((v817 as u64)) as *const u32).read_unaligned();
											i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v816.wrapping_add(v813.wrapping_mul(v818).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
											core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
											i0d5b71d2d165b493(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
											i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
											core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
											core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
											core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
											core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
											v834 = (cx.fp as u64).wrapping_add(17664);
											core::ptr::copy((v768 as u64) as *const u8, (v834 as u64) as *mut u8, 64);
											v836 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v811, v834, 0u32, v813, 0u32, 0u32, a2);
											if ((!v836)) {
												v840 = orr_r(v740, v738);
												v783 = v840;
												break 'b86;
											} else {
												v783 = v740;
												break 'b86;
											}
										} else {
											v783 = v740;
											break 'b86;
										}
									}
								} else {
									v783 = v740;
									break 'b86;
								}
							}
						}
						v784 = bic_r(v738, v783);
						v785 = any(&v784);
						if v785 {
							v843 = v739.wrapping_add(1u32);
							if v785 {
								if ((v843 < v56)) {
									(v738, v739, v740) = (v784, v843, v783);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_unicode`, called.
pub(super) unsafe fn i0cf13401798a294c(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i830553ed028b0e50(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i590363a5beddabe4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = i830553ed028b0e50(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i590363a5beddabe4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					} else {
						break 'b27;
					}
				} else {
					break 'b27;
				}
			}
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `consolidate_stats_items_inner`, called.
pub(super) unsafe fn i0cf5af5a6bdeb74c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i0ba5b4f153ea8a3c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_sizes`, called.
pub(super) unsafe fn i0d5b71d2d165b493(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v9: R<2>;
	let mut v28: u32;
	let mut v29: i64;
	let mut v31: i64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: i64;
	let mut v37: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: bool;
	let mut v50: bool;
	let mut v48: bool;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: i64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: i64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v90: i64;
	let mut v91: u64;
	let mut v96: u64;
	let mut v99: u64;
	let mut v101: i64;
	let mut v102: i64;
	let mut v104: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v153: u64;
	let mut v154: bool;
	let mut v156: u64;
	let mut v166: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v164: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v180: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v178: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v192: u64;
	let mut v193: u64;
	let mut v198: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: u64;
	'b3: {
		v9 = k;
		v28 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0 as u64)) as *const i64).read_unaligned();
		v31 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v32 = a0.wrapping_add(40u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v37 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v41 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v42 = (cx.fp as u64).wrapping_add(3328);
		core::ptr::copy((a0 as u64) as *const u8, (v42 as u64) as *mut u8, 88);
		v44 = (cx.fp as u64).wrapping_add(3416);
		v45 = (v28 == 0u32);
		if v45 {
			v50 = v45;
			break 'b3;
		} else {
			v48 = (v29 == v31);
			v50 = v48;
			break 'b3;
		}
	}
	'b6: {
		(((v44 as u64)) as *mut u8).write_unaligned((v50 as u8));
		v52 = v42.wrapping_add(96u64);
		if v45 {
			v56 = (0i64 as i64);
			break 'b6;
		} else {
			v56 = v29;
			break 'b6;
		}
	}
	v57 = (cx.fp as u64).wrapping_add(11264);
	i2d157e796636d34a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v9, v28, v56);
	v59 = (cx.fp as u64).wrapping_add(18432);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 64);
	v62 = ((((v44 as u64)) as *const u8).read_unaligned() != 0);
	if v62 {
		core::ptr::copy((v42 as u64) as *const u8, (a2 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v66 = a0.wrapping_add(56u64);
			v67 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v66 as u64) as *const u8, (v67 as u64) as *mut u8, 16);
			v69 = (cx.fp as u64).wrapping_add(16384);
			core::ptr::copy((v32 as u64) as *const u8, (v69 as u64) as *mut u8, 16);
			v71 = (((v67 as u64)) as *const u64).read_unaligned();
			v72 = (((v69 as u64)) as *const u64).read_unaligned();
			v73 = v71.wrapping_sub(v72);
			v74 = (cx.fp as u64).wrapping_add(15880);
			v75 = (((v74 as u64)) as *const i64).read_unaligned();
			v76 = (v75 as u64);
			v77 = (cx.fp as u64).wrapping_add(16392);
			v78 = (((v77 as u64)) as *const i64).read_unaligned();
			v80 = v76.wrapping_sub(((v78 as u64)));
			v81 = (((v67 as u64)) as *const u64).read_unaligned();
			v82 = (((v69 as u64)) as *const u64).read_unaligned();
			if ((v81 < v82)) {
				v87 = 1u32;
				break 'b11;
			} else {
				v87 = 0u32;
				break 'b11;
			}
		}
		'b16: {
			v90 = (v80.wrapping_sub(((v87 as u64))) as i64);
			v91 = (cx.fp as u64).wrapping_add(17408);
			(((v91.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v73);
			(((v91.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v90);
			v96 = (cx.fp as u64).wrapping_add(14080);
			core::ptr::copy((v91 as u64) as *const u8, (v96 as u64) as *mut u8, 16);
			v99 = (((v96.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v101 = (((v96.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v102 = (v33 as i64);
			v104 = (v102.wrapping_shr((63i64 as i64) as u32) == v35);
			v105 = (cx.fp as u64).wrapping_add(3560);
			v106 = (!0u64);
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (cx.fp as u64).wrapping_add(3504);
			(((v108 as u64)) as *mut u32).write_unaligned(64u32);
			v110 = (cx.fp as u64).wrapping_add(3512);
			(((v110 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			if ((v101 == (0i64 as i64))) {
				if v104 {
					v116 = (v99.leading_zeros() as u64);
					(((v108 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v116 as u32))));
					v120 = (v28 as u64);
					v121 = (((v108 as u64)) as *const u32).read_unaligned();
					(((v105 as u64)) as *mut u64).write_unaligned(v120.wrapping_mul(((v121 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
					(((v110 as u64)) as *mut i64).write_unaligned(v102);
					break 'b16;
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b19: {
			v131 = (cx.fp as u64).wrapping_add(3488);
			v132 = (v31 as u64);
			v133 = (v29 as u64);
			v135 = (v132.wrapping_sub(v133).leading_zeros() as u64);
			(((v131 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v135 as u32))));
			v139 = (cx.fp as u64).wrapping_add(3520);
			v140 = (v28 as u64);
			v141 = (((v131 as u64)) as *const u32).read_unaligned();
			(((v139 as u64)) as *mut u64).write_unaligned(v140.wrapping_mul(((v141 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v148 = (cx.fp as u64).wrapping_add(3492);
			v149 = (v140.leading_zeros() as u64);
			(((v148 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v149 as u32))));
			v153 = (cx.fp as u64).wrapping_add(3528);
			v154 = (v37 > a1);
			if v154 {
				v156 = v106.checked_div(4u64).unwrap_or(0);
				v166 = v156;
				break 'b19;
			} else {
				v158 = (v37 as u64);
				v159 = (((v131 as u64)) as *const u32).read_unaligned();
				v164 = v158.wrapping_mul(((v159 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v166 = v164;
				break 'b19;
			}
		}
		'b22: {
			(((v153 as u64)) as *mut u64).write_unaligned(v166);
			v168 = (cx.fp as u64).wrapping_add(3536);
			if v154 {
				v170 = v106.checked_div(4u64).unwrap_or(0);
				v180 = v170;
				break 'b22;
			} else {
				v172 = (v37 as u64);
				v173 = (((v148 as u64)) as *const u32).read_unaligned();
				v178 = v172.wrapping_mul(((v173 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v180 = v178;
				break 'b22;
			}
		}
		'b25: {
			(((v168 as u64)) as *mut u64).write_unaligned(v180);
			v184 = v28.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v185 = (cx.fp as u64).wrapping_add(3496);
			v188 = ((((v39 as u64)).wrapping_sub(v133)).leading_zeros() as u64);
			(((v185 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v188 as u32))));
			v192 = (cx.fp as u64).wrapping_add(3500);
			v193 = (v41.leading_zeros() as u64);
			(((v192 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v193 as u32)))));
			v198 = (cx.fp as u64).wrapping_add(3544);
			(((v198 as u64)) as *mut u64).write_unaligned(v41.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v202 = (cx.fp as u64).wrapping_add(3552);
			v203 = (v184 as u64);
			v204 = (((v185 as u64)) as *const u32).read_unaligned();
			v209 = v203.wrapping_mul(((v204 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v210 = (((v192 as u64)) as *const u32).read_unaligned();
			(((v202 as u64)) as *mut u64).write_unaligned(v209.wrapping_add(v203.wrapping_mul(((v210 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v218 = (((v139 as u64)) as *const u64).read_unaligned();
			v219 = (((v153 as u64)) as *const u64).read_unaligned();
			v220 = (((v168 as u64)) as *const u64).read_unaligned();
			if ((v219.wrapping_add(v220) < v218)) {
				v224 = (((v153 as u64)) as *const u64).read_unaligned();
				v225 = (((v168 as u64)) as *const u64).read_unaligned();
				v226 = v224.wrapping_add(v225);
				v229 = v226;
				break 'b25;
			} else {
				v229 = v218;
				break 'b25;
			}
		}
		'b28: {
			v230 = (((v105 as u64)) as *const u64).read_unaligned();
			if ((v230 < v229)) {
				v233 = (((v105 as u64)) as *const u64).read_unaligned();
				v236 = v233;
				break 'b28;
			} else {
				v236 = v229;
				break 'b28;
			}
		}
		'b31: {
			v237 = (((v198 as u64)) as *const u64).read_unaligned();
			v238 = (((v202 as u64)) as *const u64).read_unaligned();
			if ((v237.wrapping_add(v238) < v236)) {
				v242 = (((v198 as u64)) as *const u64).read_unaligned();
				v243 = (((v202 as u64)) as *const u64).read_unaligned();
				v244 = v242.wrapping_add(v243);
				v247 = v244;
				break 'b31;
			} else {
				v247 = v236;
				break 'b31;
			}
		}
		v248 = (cx.fp as u64).wrapping_add(3568);
		(((v248 as u64)) as *mut u64).write_unaligned(v247);
		core::ptr::copy((v42 as u64) as *const u8, (a2 as u64) as *mut u8, 248);
		return ;
	}
}

/// `scan_marked`, called.
pub(super) unsafe fn i0d7c037d2865e04b(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `wave_join_count`'s chunk of every lane.
pub(super) unsafe fn i0d875ff67042e016(cx: Cx) {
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
	iba5809b6806541a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

